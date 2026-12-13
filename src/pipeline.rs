//! Streaming pipeline: input discovery, bounded buffered reading,
//! decompression, record framing, parsing dispatch, scan / query /
//! correlate execution, and the parallel (per-file) scan path.
//!
//! Memory is bounded by: buffer capacity, the maximum record size, the
//! aggregator cardinality caps, the query result limit and the context
//! ring — never by input size.

use crate::aggregate::{Aggregator, FileStats, ScanReport};
use crate::error::{Result, SiftError};
use crate::event::{LogEvent, SourceFormat};
use crate::filter::Filter;
use crate::parsers;
use crate::redaction::Redactor;
use rayon::prelude::*;
use std::collections::VecDeque;
use std::io::{BufRead, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Parse a CLI/API timestamp argument.
pub fn parse_timestamp_str(s: &str) -> Option<jiff::Timestamp> {
    crate::timestamp::parse_timestamp(s)
}

/// A discovered input source. `path == None` means standard input.
#[derive(Debug, Clone)]
pub struct InputSource {
    /// Basename used in reports (no directory leakage).
    pub name: String,
    /// Filesystem path, or `None` for stdin.
    pub path: Option<PathBuf>,
}

const LOG_EXTENSIONS: &[&str] = &["log", "txt", "jsonl", "ndjson", "logfmt"];

fn has_log_extension(p: &Path) -> bool {
    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let lower = name.to_lowercase();
    let stem = lower.strip_suffix(".gz").unwrap_or(&lower);
    match stem.rsplit_once('.') {
        Some((_, ext)) => LOG_EXTENSIONS.contains(&ext),
        None => false,
    }
}

/// Discover input files from user-supplied paths (`-` = stdin, a directory
/// is walked recursively in deterministic sorted order).
/// Returns the inputs plus the number of symlinks skipped (hidden files
/// and symlinked entries are skipped unless `follow_symlinks`).
pub fn discover_inputs(paths: &[String], follow_symlinks: bool) -> Result<(Vec<InputSource>, u64)> {
    let mut out: Vec<InputSource> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut skipped_symlinks: u64 = 0;
    let mut push = |input: InputSource, seen: &mut std::collections::HashSet<String>| {
        let key = match &input.path {
            Some(p) => p.display().to_string(),
            None => "<stdin>".to_string(),
        };
        if seen.insert(key) {
            out.push(input);
        }
    };

    for raw in paths {
        if raw == "-" {
            push(
                InputSource {
                    name: "stdin".to_string(),
                    path: None,
                },
                &mut seen,
            );
            continue;
        }
        let p = PathBuf::from(raw);
        let md = std::fs::metadata(&p).map_err(|e| SiftError::Io {
            path: Some(p.clone()),
            source: e,
        })?;
        if md.is_file() {
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("input")
                .to_string();
            push(
                InputSource {
                    name,
                    path: Some(p),
                },
                &mut seen,
            );
        } else if md.is_dir() {
            let mut stack = vec![p];
            let mut found: Vec<PathBuf> = Vec::new();
            while let Some(dir) = stack.pop() {
                let mut entries: Vec<PathBuf> = Vec::new();
                let rd = std::fs::read_dir(&dir).map_err(|e| SiftError::Io {
                    path: Some(dir.clone()),
                    source: e,
                })?;
                for entry in rd {
                    let entry = entry.map_err(SiftError::from)?;
                    entries.push(entry.path());
                }
                entries.sort();
                // Process in reverse so `pop` yields sorted order is not
                // required (final sort below); correctness only needs the
                // complete set.
                for entry in entries {
                    let fname = entry
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();
                    if fname.starts_with('.') {
                        continue; // hidden files/dirs skipped in walks
                    }
                    let smd = std::fs::symlink_metadata(&entry).map_err(|e| SiftError::Io {
                        path: Some(entry.clone()),
                        source: e,
                    })?;
                    if smd.file_type().is_symlink() && !follow_symlinks {
                        skipped_symlinks += 1;
                        continue;
                    }
                    if smd.is_dir() {
                        stack.push(entry);
                    } else if smd.is_file() && has_log_extension(&entry) {
                        found.push(entry);
                    }
                }
            }
            found.sort();
            for f in found {
                let name = f
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("input")
                    .to_string();
                push(
                    InputSource {
                        name,
                        path: Some(f),
                    },
                    &mut seen,
                );
            }
        } else {
            return Err(SiftError::InvalidArgument(format!(
                "path is neither file nor directory: {}",
                p.display()
            )));
        }
    }
    if out.is_empty() {
        return Err(SiftError::NoInputs(format!(
            "searched: {}",
            paths.join(", ")
        )));
    }
    Ok((out, skipped_symlinks))
}

/// Tunables shared by all pipeline operations.
#[derive(Debug, Clone)]
pub struct PipelineOptions {
    /// Cooperative cancellation handle. When set (and triggered via
    /// [`crate::shutdown::Shutdown::request`] or OS signals installed
    /// by the CLI), no new input files are scheduled, in-flight files
    /// continue until `shutdown_timeout_ms` after the first request
    /// (or a second request forces immediate abort), and the operation
    /// returns [`crate::SiftError::Cancelled`] without publishing
    /// partial results. `None` (default) disables cancellation.
    pub shutdown: Option<std::sync::Arc<crate::shutdown::Shutdown>>,
    /// Grace period after the first shutdown request, in
    /// milliseconds, before in-flight work is aborted.
    pub shutdown_timeout_ms: u64,
    /// Buffered reader capacity in bytes (clamped to >= 1024).
    pub buffer_size: usize,
    /// Maximum logical record size in bytes. Longer records are counted
    /// as malformed (`too_long`) and skipped, consuming the rest of the
    /// line without accumulating it.
    pub max_record_bytes: usize,
    /// Multiline framing: lines starting with space/tab continue the
    /// previous record (stack traces etc.).
    pub multiline: bool,
    /// Force a record format instead of per-record auto-detection.
    pub input_format: Option<SourceFormat>,
    /// Follow symlinks during directory walks.
    pub follow_symlinks: bool,
}

impl Default for PipelineOptions {
    fn default() -> Self {
        PipelineOptions {
            shutdown: None,
            shutdown_timeout_ms: 5000,
            buffer_size: 64 * 1024,
            max_record_bytes: 1024 * 1024,
            multiline: false,
            input_format: None,
            follow_symlinks: false,
        }
    }
}

impl PipelineOptions {
    fn validated(&self) -> PipelineOptions {
        PipelineOptions {
            shutdown: self.shutdown.clone(),
            shutdown_timeout_ms: self.shutdown_timeout_ms,
            buffer_size: self.buffer_size.max(1024),
            max_record_bytes: self.max_record_bytes.max(64),
            multiline: self.multiline,
            input_format: self.input_format,
            follow_symlinks: self.follow_symlinks,
        }
    }

    /// True once a shutdown has been requested (scheduling must stop).
    pub(crate) fn shutdown_requested(&self) -> bool {
        self.shutdown.as_ref().is_some_and(|s| s.is_requested())
    }

    /// Err(Cancelled) when the grace period has expired (or a second
    /// signal forced immediate abort); Ok(()) otherwise.
    pub(crate) fn check_shutdown(&self) -> Result<()> {
        match &self.shutdown {
            Some(s) if s.expired(std::time::Duration::from_millis(self.shutdown_timeout_ms)) => {
                Err(SiftError::Cancelled)
            }
            _ => Ok(()),
        }
    }
}

/// One physical line (or the accumulated prefix of an over-long line).
#[derive(Debug)]
pub struct PhysicalLine {
    /// Line text without the trailing LF/CRLF.
    pub text: String,
    /// True when the line was not valid UTF-8 (text is lossy-converted and
    /// the record is reported as malformed `invalid_utf8`).
    pub invalid_utf8: bool,
    /// True when the line exceeded `max_record_bytes`.
    pub too_long: bool,
    /// 1-based physical line number.
    pub line_no: u64,
}

/// Logical record: one or more physical lines under multiline framing.
#[derive(Debug)]
pub struct LogicalRecord {
    /// Record text (internal newlines preserved under multiline framing).
    pub text: String,
    /// 1-based line number of the first physical line.
    pub line_no: u64,
    /// True when any constituent line was invalid UTF-8.
    pub invalid_utf8: bool,
    /// True when the record exceeded the size limit.
    pub too_long: bool,
}

/// Bounded streaming record reader over any `Read` source.
pub struct RecordReader<R: Read> {
    inner: std::io::BufReader<R>,
    max_record_bytes: usize,
    multiline: bool,
    line_no: u64,
    bytes_read: u64,
    peeked: Option<PhysicalLine>,
    eof: bool,
}

impl<R: Read> RecordReader<R> {
    /// Wrap a reader.
    pub fn new(reader: R, buffer_size: usize, max_record_bytes: usize, multiline: bool) -> Self {
        RecordReader {
            inner: std::io::BufReader::with_capacity(buffer_size.max(1024), reader),
            max_record_bytes: max_record_bytes.max(64),
            multiline,
            line_no: 0,
            bytes_read: 0,
            peeked: None,
            eof: false,
        }
    }

    /// Bytes consumed so far (post-decompression).
    pub fn bytes_read(&self) -> u64 {
        self.bytes_read
    }

    fn read_physical(&mut self) -> Result<Option<PhysicalLine>> {
        if self.eof {
            return Ok(None);
        }
        let mut accum: Vec<u8> = Vec::new();
        let mut total_len: usize = 0;
        let mut too_long = false;
        let mut saw_any = false;
        loop {
            let chunk = self.inner.fill_buf().map_err(SiftError::from)?;
            if chunk.is_empty() {
                self.eof = true;
                break;
            }
            saw_any = true;
            let (take, nl) = match memchr::memchr(b'\n', chunk) {
                Some(pos) => (pos + 1, true),
                None => (chunk.len(), false),
            };
            self.bytes_read += take as u64;
            let slice = &chunk[..take];
            let content = if nl { &slice[..take - 1] } else { slice };
            total_len += content.len();
            if total_len <= self.max_record_bytes {
                accum.extend_from_slice(content);
            }
            if total_len > self.max_record_bytes {
                too_long = true;
            }
            // Consume before next fill_buf (borrow ends above).
            let consumed = take;
            self.inner.consume(consumed);
            if nl {
                break;
            }
        }
        if !saw_any {
            return Ok(None);
        }
        self.line_no += 1;
        if accum.last() == Some(&b'\r') {
            accum.pop();
        }
        let (text, invalid) = match String::from_utf8(accum) {
            Ok(s) => (s, false),
            Err(e) => (String::from_utf8_lossy(e.as_bytes()).into_owned(), true),
        };
        Ok(Some(PhysicalLine {
            text,
            invalid_utf8: invalid,
            too_long,
            line_no: self.line_no,
        }))
    }

    /// Read the next logical record, applying multiline framing if enabled.
    pub fn next_logical(&mut self) -> Result<Option<LogicalRecord>> {
        let first = match self.peeked.take() {
            Some(p) => Some(p),
            None => self.read_physical()?,
        };
        let Some(first) = first else {
            return Ok(None);
        };
        let first_empty = first.text.trim().is_empty();
        let mut text = first.text;
        let mut invalid = first.invalid_utf8;
        let mut too_long = first.too_long;
        if self.multiline && !first_empty {
            loop {
                let next = self.read_physical()?;
                let Some(next) = next else { break };
                let continuation = next.text.starts_with(' ') || next.text.starts_with('\t');
                if continuation {
                    invalid |= next.invalid_utf8;
                    too_long |= next.too_long;
                    if text.len() + 1 + next.text.len() > self.max_record_bytes {
                        too_long = true;
                    } else if !too_long {
                        text.push('\n');
                        text.push_str(&next.text);
                    }
                } else {
                    self.peeked = Some(next);
                    break;
                }
            }
        }
        Ok(Some(LogicalRecord {
            text,
            line_no: first.line_no,
            invalid_utf8: invalid,
            too_long,
        }))
    }
}

/// Open an input as a buffered reader, transparently handling gzip by
/// magic bytes. Errors name the file basename only.
pub(crate) fn open_reader(
    input: &InputSource,
    opts: &PipelineOptions,
) -> Result<std::io::BufReader<Box<dyn Read + Send>>> {
    let raw: Box<dyn Read + Send> = match &input.path {
        Some(p) => Box::new(std::fs::File::open(p).map_err(|e| SiftError::Io {
            path: Some(p.clone()),
            source: e,
        })?),
        None => Box::new(std::io::stdin()),
    };
    let mut buffered = std::io::BufReader::with_capacity(opts.buffer_size, raw);
    let magic: Vec<u8> = {
        use std::io::BufRead;
        match buffered.fill_buf() {
            Ok(b) => b.iter().take(2).copied().collect(),
            Err(e) => {
                return Err(SiftError::Io {
                    path: input.path.clone(),
                    source: e,
                });
            }
        }
    };
    if magic.len() == 2 && magic[0] == 0x1f && magic[1] == 0x8b {
        let gz = flate2::read::GzDecoder::new(buffered);
        Ok(std::io::BufReader::with_capacity(
            opts.buffer_size,
            Box::new(gz) as Box<dyn Read + Send>,
        ))
    } else {
        Ok(buffered)
    }
}

/// Outcome passed to per-record handlers.
// Boxing `LogEvent` would add a heap allocation to every record on the
// hot streaming path; the enum is created and consumed immediately, so
// the unboxed variant is the deliberate choice.
#[allow(clippy::large_enum_variant)]
pub enum RecordOutcome {
    /// A parsed event.
    Event(LogEvent),
    /// A malformed record. `kind` is "parse", "invalid_utf8" or "too_long".
    Malformed {
        /// 1-based line number.
        line_no: u64,
        /// Failure kind.
        kind: &'static str,
        /// Fixed-vocabulary reason (no record content).
        reason: String,
    },
    /// A blank line.
    Empty {
        /// 1-based line number.
        line_no: u64,
    },
}

/// Iterate one input's records (streaming), invoking `handler` per record.
/// Corrupt gzip / read errors abort with [`SiftError::CorruptInput`] or Io.
pub(crate) fn for_each_record<F: FnMut(RecordOutcome)>(
    input: &InputSource,
    opts: &PipelineOptions,
    handler: &mut F,
) -> Result<FileStats> {
    let reader = open_reader(input, opts).map_err(|e| match e {
        SiftError::Io { source, .. } => SiftError::CorruptInput {
            file: input.name.clone(),
            reason: source.to_string(),
        },
        other => other,
    })?;
    let mut rr = RecordReader::new(
        reader,
        opts.buffer_size,
        opts.max_record_bytes,
        opts.multiline,
    );
    let mut stats = FileStats {
        name: input.name.clone(),
        ..Default::default()
    };
    let mut since_check: u32 = 0;
    loop {
        // Cooperative cancellation: checked every 1024 records so the
        // grace semantics are (a) finish the current batch, (b) abort
        // promptly once the grace timeout expires or a second signal
        // forces immediate stop. Err(Cancelled) discards partial
        // results at the driver level — nothing is published.
        since_check += 1;
        if since_check >= 1024 {
            since_check = 0;
            opts.check_shutdown()?;
        }
        let rec = rr.next_logical().map_err(|e| match e {
            // flate2 surfaces corrupt streams as InvalidInput io errors.
            SiftError::Io { source, .. } => SiftError::CorruptInput {
                file: input.name.clone(),
                reason: format!("read error: {source}"),
            },
            other => other,
        })?;
        let Some(rec) = rec else { break };
        stats.total_records += 1;
        if rec.too_long {
            handler(RecordOutcome::Malformed {
                line_no: rec.line_no,
                kind: "too_long",
                reason: "record exceeds maximum size".to_string(),
            });
            continue;
        }
        if rec.invalid_utf8 {
            handler(RecordOutcome::Malformed {
                line_no: rec.line_no,
                kind: "invalid_utf8",
                reason: "invalid UTF-8".to_string(),
            });
            continue;
        }
        if rec.text.trim().is_empty() {
            handler(RecordOutcome::Empty {
                line_no: rec.line_no,
            });
            continue;
        }
        let parse_result = match opts.input_format {
            Some(fmt) => parsers::parse_record(&rec.text, fmt, &input.name, rec.line_no),
            None => parsers::parse_auto(&rec.text, &input.name, rec.line_no),
        };
        match parse_result {
            Ok(ev) => {
                stats.parsed_records += 1;
                handler(RecordOutcome::Event(ev));
            }
            Err(e) => {
                stats.malformed_records += 1;
                handler(RecordOutcome::Malformed {
                    line_no: rec.line_no,
                    kind: "parse",
                    reason: e.to_string(),
                });
            }
        }
    }
    stats.bytes = rr.bytes_read();
    Ok(stats)
}

/// Options for [`scan_inputs`].
#[derive(Debug, Clone)]
pub struct ScanOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Worker threads when scanning multiple files (0 = available cores).
    pub jobs: usize,
    /// Distinct-key cardinality cap.
    pub max_cardinality: usize,
    /// Maximum top-error entries returned.
    pub top_k: usize,
    /// Incident bucket width in seconds.
    pub window_secs: i64,
    /// Minimum errors per bucket for an incident window.
    pub incident_threshold: u64,
}

impl Default for ScanOptions {
    fn default() -> Self {
        ScanOptions {
            pipeline: PipelineOptions::default(),
            jobs: 0,
            max_cardinality: 50_000,
            top_k: 20,
            window_secs: 300,
            incident_threshold: 5,
        }
    }
}

fn scan_one(
    input: &InputSource,
    opts: &ScanOptions,
    popts: &PipelineOptions,
) -> Result<Aggregator> {
    let mut agg = Aggregator::new(
        opts.max_cardinality,
        opts.window_secs,
        opts.incident_threshold,
    );
    let mut handler = |outcome: RecordOutcome| match outcome {
        RecordOutcome::Event(ev) => agg.add_event(&ev),
        RecordOutcome::Malformed {
            line_no,
            kind,
            reason,
        } => agg.add_malformed(kind, &input.name, line_no, &reason),
        RecordOutcome::Empty { .. } => agg.add_empty(),
    };
    let stats = for_each_record(input, popts, &mut handler)?;
    agg.add_file(stats);
    Ok(agg)
}

/// Scan all inputs and produce an aggregate report.
///
/// With `jobs > 1` and multiple file inputs, files are processed in
/// parallel (one streaming worker per file, bounded by the thread pool —
/// there is no work queue to grow) and partial aggregates are merged in
/// input order, so results are identical to the sequential scan.
pub fn scan_inputs(inputs: &[InputSource], opts: &ScanOptions) -> Result<ScanReport> {
    let popts = opts.pipeline.validated();
    let jobs = if opts.jobs == 0 {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    } else {
        opts.jobs
    };
    let has_stdin = inputs.iter().any(|i| i.path.is_none());
    if jobs > 1 && inputs.len() > 1 && !has_stdin {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(jobs)
            .build()
            .map_err(|e| SiftError::Io {
                path: None,
                source: std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string()),
            })?;
        let partials: Vec<Result<Aggregator>> = pool.install(|| {
            inputs
                .par_iter()
                .map(|input| {
                    // Stop scheduling new files after a shutdown
                    // request; in-flight files finish or expire via
                    // the in-reader checks. Skipped files contribute
                    // an empty aggregate and the driver below converts
                    // "requested" into Err(Cancelled) — partial scans
                    // are never reported as complete.
                    if popts.shutdown_requested() {
                        return Ok(Aggregator::new(
                            opts.max_cardinality,
                            opts.window_secs,
                            opts.incident_threshold,
                        ));
                    }
                    scan_one(input, opts, &popts)
                })
                .collect()
        });
        if popts.shutdown_requested() {
            return Err(SiftError::Cancelled);
        }
        let mut acc = Aggregator::new(
            opts.max_cardinality,
            opts.window_secs,
            opts.incident_threshold,
        );
        for p in partials {
            acc.merge(p?);
        }
        Ok(acc.finalize(opts.top_k))
    } else {
        let mut acc = Aggregator::new(
            opts.max_cardinality,
            opts.window_secs,
            opts.incident_threshold,
        );
        for input in inputs {
            if popts.shutdown_requested() {
                return Err(SiftError::Cancelled);
            }
            acc.merge(scan_one(input, opts, &popts)?);
        }
        Ok(acc.finalize(opts.top_k))
    }
}

/// Options for [`query_inputs`].
#[derive(Debug, Clone)]
pub struct QueryOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Composable filter.
    pub filter: Filter,
    /// Maximum matched events retained (matching continues to be counted).
    pub limit: usize,
    /// Surrounding context events emitted around each match.
    pub context: usize,
    /// Optional redactor applied to every emitted event.
    pub redactor: Option<Arc<Redactor>>,
}

/// Result of a filtered streaming query.
#[derive(Debug)]
pub struct QueryReport {
    /// Retained events in scan order (file order, then line order).
    pub events: Vec<LogEvent>,
    /// Total matching events seen (may exceed retained count).
    pub matched_total: u64,
    /// True when retention hit the limit.
    pub truncated: bool,
    /// Total logical records seen.
    pub total_records: u64,
    /// Parsed records seen.
    pub parsed_records: u64,
    /// Malformed records seen.
    pub malformed_records: u64,
    /// Invalid-UTF8 records seen.
    pub invalid_utf8_records: u64,
    /// Over-long records seen.
    pub too_long_records: u64,
    /// Per-file statistics.
    pub files: Vec<FileStats>,
    /// Redaction replacements applied to emitted events.
    pub replacements: usize,
}

/// Stream inputs through the filter, retaining at most `limit` matched
/// events (plus bounded context). The full input is still scanned for
/// counts unless `limit` retention truncates only storage, not scanning.
pub fn query_inputs(inputs: &[InputSource], opts: &QueryOptions) -> Result<QueryReport> {
    let popts = opts.pipeline.validated();
    let mut report = QueryReport {
        events: Vec::new(),
        matched_total: 0,
        truncated: false,
        total_records: 0,
        parsed_records: 0,
        malformed_records: 0,
        invalid_utf8_records: 0,
        too_long_records: 0,
        files: Vec::new(),
        replacements: 0,
    };
    let total_cap = opts
        .limit
        .saturating_mul(opts.context.saturating_add(1).max(1));

    for input in inputs {
        if popts.shutdown_requested() {
            return Err(SiftError::Cancelled);
        }
        let mut ring: VecDeque<LogEvent> = VecDeque::with_capacity(opts.context);
        let mut trailing: usize = 0;
        let file_stats: FileStats;
        {
            let mut handler = |outcome: RecordOutcome| match outcome {
                RecordOutcome::Event(ev) => {
                    if opts.filter.matches(&ev) {
                        report.matched_total += 1;
                        // Emit buffered context.
                        for mut ctx in ring.drain(..) {
                            ctx.is_context = true;
                            if report.events.len() < total_cap {
                                if let Some(r) = &opts.redactor {
                                    report.replacements += r.redact_event(&mut ctx);
                                }
                                report.events.push(ctx);
                            }
                        }
                        trailing = opts.context;
                        if report.events.len() < total_cap {
                            let mut ev = ev;
                            if let Some(r) = &opts.redactor {
                                report.replacements += r.redact_event(&mut ev);
                            }
                            report.events.push(ev);
                        } else {
                            report.truncated = true;
                        }
                    } else if trailing > 0 {
                        trailing -= 1;
                        if report.events.len() < total_cap {
                            let mut ctx = ev;
                            ctx.is_context = true;
                            if let Some(r) = &opts.redactor {
                                report.replacements += r.redact_event(&mut ctx);
                            }
                            report.events.push(ctx);
                        }
                    } else if opts.context > 0 {
                        ring.push_back(ev);
                        while ring.len() > opts.context {
                            ring.pop_front();
                        }
                    }
                }
                // Malformed tallies come from FileStats below (single
                // source of truth — counting here too would double-count).
                RecordOutcome::Malformed { .. } => {}
                RecordOutcome::Empty { .. } => {}
            };
            let stats = for_each_record(input, &popts, &mut handler)?;
            file_stats = stats;
        }
        report.total_records += file_stats.total_records;
        report.parsed_records += file_stats.parsed_records;
        report.malformed_records += file_stats.malformed_records;
        report.invalid_utf8_records += file_stats.invalid_utf8_records;
        report.too_long_records += file_stats.too_long_records;
        report.files.push(file_stats);
    }
    if report.matched_total as usize > opts.limit {
        report.truncated = true;
    }
    Ok(report)
}

/// Options for [`correlate_inputs`].
#[derive(Debug, Clone)]
pub struct CorrelateOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Trace id to find (one of the three ids is required).
    pub trace_id: Option<String>,
    /// Request id to find.
    pub request_id: Option<String>,
    /// Span id to find.
    pub span_id: Option<String>,
    /// Maximum matched events retained.
    pub limit: usize,
    /// Surrounding context events per match.
    pub context: usize,
    /// Optional redactor applied to emitted events.
    pub redactor: Option<Arc<Redactor>>,
}

/// Find all events sharing the requested correlation identifier(s),
/// sorted by (timestamp, source, line). Retention is bounded by `limit`
/// (plus context); the scan itself streams.
pub fn correlate_inputs(inputs: &[InputSource], opts: &CorrelateOptions) -> Result<QueryReport> {
    if opts.trace_id.is_none() && opts.request_id.is_none() && opts.span_id.is_none() {
        return Err(SiftError::InvalidArgument(
            "correlate requires one of --trace-id, --request-id or --span-id".to_string(),
        ));
    }
    let filter = Filter {
        trace_id: opts.trace_id.clone(),
        request_id: opts.request_id.clone(),
        span_id: opts.span_id.clone(),
        ..Filter::default()
    };
    let mut report = query_inputs(
        inputs,
        &QueryOptions {
            pipeline: opts.pipeline.clone(),
            filter,
            limit: opts.limit,
            context: opts.context,
            redactor: opts.redactor.clone(),
        },
    )?;
    report.events.sort_by(|a, b| {
        let ta = a.timestamp.unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        let tb = b.timestamp.unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        ta.cmp(&tb)
            .then_with(|| a.source.cmp(&b.source))
            .then_with(|| a.line_no.cmp(&b.line_no))
    });
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;
    use std::io::Write;

    fn write_file(dir: &Path, name: &str, content: &str) -> PathBuf {
        let p = dir.join(name);
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        p
    }

    #[test]
    fn scan_counts_mixed_formats() {
        let dir = tempfile::tempdir().unwrap();
        write_file(
            dir.path(),
            "a.jsonl",
            "{\"level\":\"error\",\"message\":\"boom\",\"service\":\"pay\"}\n{\"level\":\"info\",\"message\":\"ok\"}\n{bad json\n",
        );
        write_file(
            dir.path(),
            "b.log",
            "level=warn msg=slow service=pay\nplain line here\n",
        );
        let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
        assert_eq!(inputs.len(), 2);
        let report = scan_inputs(&inputs, &ScanOptions::default()).unwrap();
        assert_eq!(report.total_records, 5);
        assert_eq!(report.parsed_records, 4);
        assert_eq!(report.malformed_records, 1);
        assert_eq!(report.top_errors.len(), 1);
    }

    #[test]
    fn query_filter_and_context() {
        let dir = tempfile::tempdir().unwrap();
        let content = (0..10)
            .map(|i| {
                if i == 5 {
                    "{\"level\":\"error\",\"message\":\"target\",\"trace_id\":\"t1\"}".to_string()
                } else {
                    format!("{{\"level\":\"info\",\"message\":\"line{i}\"}}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        write_file(dir.path(), "a.jsonl", &format!("{content}\n"));
        let p = dir.path().join("a.jsonl");
        let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
        let filter = Filter {
            trace_id: Some("t1".to_string()),
            ..Default::default()
        };
        let _ = Severity::Error;
        let report = query_inputs(
            &inputs,
            &QueryOptions {
                pipeline: PipelineOptions::default(),
                filter,
                limit: 100,
                context: 2,
                redactor: None,
            },
        )
        .unwrap();
        assert_eq!(report.matched_total, 1);
        assert_eq!(report.events.len(), 5); // 2 before + match + 2 after
        assert!(report.events[2].message == "target");
        assert!(report.events[0].is_context);
    }

    #[test]
    fn parallel_equals_sequential() {
        let dir = tempfile::tempdir().unwrap();
        for f in 0..4 {
            let mut s = String::new();
            for i in 0..200 {
                s.push_str(&format!(
                    "{{\"level\":\"error\",\"message\":\"boom {i}\",\"service\":\"svc{f}\",\"trace_id\":\"t{}\"}}\n",
                    i % 7
                ));
            }
            write_file(dir.path(), &format!("f{f}.jsonl"), &s);
        }
        let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
        let seq = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let par = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 4,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(seq.total_records, par.total_records);
        assert_eq!(seq.severity_distribution, par.severity_distribution);
        assert_eq!(seq.service_distribution, par.service_distribution);
        assert_eq!(
            seq.top_errors
                .iter()
                .map(|e| (e.message.clone(), e.count))
                .collect::<Vec<_>>(),
            par.top_errors
                .iter()
                .map(|e| (e.message.clone(), e.count))
                .collect::<Vec<_>>()
        );
        assert_eq!(seq.distinct_trace_ids, par.distinct_trace_ids);
    }

    #[test]
    fn gzip_input() {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.log.gz");
        let mut enc = GzEncoder::new(std::fs::File::create(&p).unwrap(), Compression::fast());
        enc.write_all(b"{\"level\":\"error\",\"message\":\"zipped\"}\n")
            .unwrap();
        enc.finish().unwrap();
        let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
        let report = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 1,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(report.parsed_records, 1);
        assert_eq!(report.top_errors[0].message, "zipped");
    }

    #[test]
    fn corrupt_gzip_is_controlled_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("bad.log.gz");
        std::fs::write(&p, b"\x1f\x8b garbage garbage garbage").unwrap();
        let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
        let r = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 1,
                ..Default::default()
            },
        );
        assert!(
            matches!(r, Err(SiftError::CorruptInput { .. })),
            "got {r:?}"
        );
    }

    #[test]
    fn invalid_utf8_counted_not_fatal() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.log");
        let mut data = b"good line\n".to_vec();
        data.extend_from_slice(&[0xff, 0xfe, b'\n']);
        data.extend_from_slice(b"INFO ok\n");
        std::fs::write(&p, data).unwrap();
        let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
        let report = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 1,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(report.invalid_utf8_records, 1);
        assert_eq!(report.parsed_records, 2);
    }
}
