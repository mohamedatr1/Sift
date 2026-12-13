//! Safe exports: the `redact` command's file rewriting and the
//! incident-bundle writer.
//!
//! Safety properties: sources are opened read-only; outputs are written
//! to temporary files in the destination directory and renamed into
//! place; overwrites require `--force`; output/input overlap and output
//! name collisions are rejected before anything is written.

use crate::aggregate::FileStats;
use crate::error::{Result, SiftError};
use crate::event::{LogEvent, Severity, SourceFormat};
use crate::filter::Filter;
use crate::pipeline::{
    InputSource, PipelineOptions, QueryOptions, RecordReader, ScanOptions, discover_inputs,
    open_reader, query_inputs, scan_inputs,
};
use crate::redaction::Redactor;
use rayon::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Lexically normalize an absolute path.
pub(crate) fn absolute_norm(p: &Path) -> PathBuf {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

fn ensure_no_overlap(input_args: &[String], output: &Path) -> Result<()> {
    let out_abs = absolute_norm(output);
    for raw in input_args {
        if raw == "-" {
            continue;
        }
        let a = absolute_norm(Path::new(raw));
        if a.is_dir() && (out_abs.starts_with(&a) || a.starts_with(&out_abs)) {
            return Err(SiftError::PathOverlap(format!(
                "output {} overlaps input directory {}",
                out_abs.display(),
                a.display()
            )));
        }
        if !a.is_dir() && out_abs == a {
            return Err(SiftError::PathOverlap(
                "output path is an input file".to_string(),
            ));
        }
    }
    Ok(())
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_sibling(target: &Path) -> PathBuf {
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("out")
        .to_string();
    let parent = target
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    parent.join(format!(".{name}.sift-tmp-{}-{n}", std::process::id()))
}

/// Rename a completed temp file into place. Callers preflight existence
/// (error unless `--force`), so removing an existing target here is the
/// authorized replacement.
fn publish_temp(tmp: &Path, target: &Path) -> Result<()> {
    if target.exists() {
        std::fs::remove_file(target).map_err(|e| SiftError::Io {
            path: Some(target.to_path_buf()),
            source: e,
        })?;
    }
    std::fs::rename(tmp, target).map_err(|e| {
        let _ = std::fs::remove_file(tmp);
        SiftError::Io {
            path: Some(target.to_path_buf()),
            source: e,
        }
    })
}

fn sha256_hex(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path).map_err(|e| SiftError::Io {
        path: Some(path.to_path_buf()),
        source: e,
    })?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        use std::io::Read;
        let n = f.read(&mut buf).map_err(SiftError::from)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Per-file redaction statistics.
#[derive(Debug, Clone, Serialize)]
pub struct FileRedactStats {
    /// Output path relative to the output directory (forward slashes).
    pub output: String,
    /// Logical records processed.
    pub records: u64,
    /// Structurally malformed records (still copied through, redacted as text).
    pub malformed: u64,
    /// Invalid-UTF-8 records (redacted lossily — flagged here).
    pub invalid_utf8: u64,
    /// Over-long records (truncated at the limit, redacted).
    pub too_long: u64,
    /// Replacements applied in this file.
    pub replacements: usize,
}

/// Result of a `redact` run.
#[derive(Debug)]
pub struct RedactReport {
    /// Per-file statistics.
    pub files: Vec<FileRedactStats>,
    /// Total replacements.
    pub replacements: usize,
    /// Symlinks skipped during discovery.
    pub skipped_symlinks: u64,
}

/// Options for [`redact_paths`].
#[derive(Debug, Clone)]
pub struct RedactOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Worker threads (0 = cores).
    pub jobs: usize,
    /// Replace existing outputs.
    pub force: bool,
    /// Output directory.
    pub output: PathBuf,
}

fn transform_record(
    text: &str,
    forced: Option<SourceFormat>,
    redactor: &Redactor,
) -> (String, usize, bool) {
    // Returns (output, replacements, malformed).
    let fmt = forced.unwrap_or_else(|| crate::parsers::detect_format(text));
    match fmt {
        SourceFormat::Jsonl => {
            if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(text) {
                let c = redactor.redact_json(&mut v);
                (serde_json::to_string(&v).unwrap_or_default(), c, false)
            } else {
                let (out, c) = redactor.redact_text(text);
                (out, c, true)
            }
        }
        SourceFormat::Logfmt => match crate::parsers::logfmt::parse_pairs(text) {
            Ok(map) => {
                let mut count = 0usize;
                let mut parts: Vec<String> = Vec::with_capacity(map.len());
                for (k, v) in &map {
                    let (nv, c, _) = redactor.redact_field(k, v);
                    count += c;
                    parts.push(format!("{k}={}", crate::parsers::logfmt::format_value(&nv)));
                }
                (parts.join(" "), count, false)
            }
            Err(_) => {
                let (out, c) = redactor.redact_text(text);
                (out, c, true)
            }
        },
        SourceFormat::Plain => {
            let (out, c) = redactor.redact_text(text);
            (out, c, false)
        }
    }
}

fn redact_one(
    src: &InputSource,
    target: &Path,
    opts: &RedactOptions,
    redactor: &Redactor,
) -> Result<FileRedactStats> {
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| SiftError::Io {
                path: Some(parent.to_path_buf()),
                source: e,
            })?;
        }
    }
    let tmp = temp_sibling(target);
    let result = (|| -> Result<FileRedactStats> {
        let reader = open_reader(src, &opts.pipeline)?;
        let mut rr = RecordReader::new(
            reader,
            opts.pipeline.buffer_size,
            opts.pipeline.max_record_bytes,
            opts.pipeline.multiline,
        );
        let f = std::fs::File::create(&tmp).map_err(|e| SiftError::Io {
            path: Some(tmp.clone()),
            source: e,
        })?;
        let mut w = std::io::BufWriter::new(f);
        let mut st = FileRedactStats {
            output: String::new(),
            records: 0,
            malformed: 0,
            invalid_utf8: 0,
            too_long: 0,
            replacements: 0,
        };
        while let Some(rec) = rr.next_logical()? {
            st.records += 1;
            // Cooperative cancellation: aborting here returns Err via
            // the closure, and redact_one's error path removes the
            // temp file — previously published files stay intact.
            if st.records % 1024 == 0 {
                opts.pipeline.check_shutdown()?;
            }
            if rec.too_long {
                st.too_long += 1;
                let (out, c) = redactor.redact_text(&rec.text);
                st.replacements += c;
                writeln!(w, "{out}")?;
            } else if rec.invalid_utf8 {
                st.invalid_utf8 += 1;
                let (out, c) = redactor.redact_text(&rec.text);
                st.replacements += c;
                writeln!(w, "{out}")?;
            } else if rec.text.trim().is_empty() {
                writeln!(w)?;
            } else {
                let (out, c, malformed) =
                    transform_record(&rec.text, opts.pipeline.input_format, redactor);
                if malformed {
                    st.malformed += 1;
                }
                st.replacements += c;
                writeln!(w, "{out}")?;
            }
        }
        w.flush()?;
        let f = w.into_inner().map_err(|e| SiftError::Io {
            path: None,
            source: e.into_error(),
        })?;
        f.sync_all()?;
        Ok(st)
    })();
    match result {
        Ok(st) => {
            publish_temp(&tmp, target)?;
            Ok(st)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// Redact discovered inputs into `opts.output`.
///
/// Layout: a single directory argument is mirrored relative to that
/// directory; otherwise outputs are flat basenames (collisions are an
/// error). Sources are never modified.
pub fn redact_paths(
    path_args: &[String],
    opts: &RedactOptions,
    redactor: &Redactor,
) -> Result<RedactReport> {
    ensure_no_overlap(path_args, &opts.output)?;
    let (inputs, skipped) = discover_inputs(path_args, opts.pipeline.follow_symlinks)?;
    let out_abs = absolute_norm(&opts.output);

    let single_dir_root: Option<PathBuf> = if path_args.len() == 1 && path_args[0] != "-" {
        let p = PathBuf::from(&path_args[0]);
        if p.is_dir() {
            Some(absolute_norm(&p))
        } else {
            None
        }
    } else {
        None
    };

    let mut plan: Vec<(InputSource, PathBuf)> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    for input in &inputs {
        let rel: PathBuf = if let Some(root) = &single_dir_root {
            match &input.path {
                Some(p) => {
                    let ap = absolute_norm(p);
                    ap.strip_prefix(root)
                        .map(|r| r.to_path_buf())
                        .unwrap_or_else(|_| PathBuf::from(&input.name))
                }
                None => PathBuf::from("stdin.log"),
            }
        } else {
            match &input.path {
                Some(p) => PathBuf::from(
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("input")
                        .to_string(),
                ),
                None => PathBuf::from("stdin.log"),
            }
        };
        let key = rel.to_string_lossy().to_lowercase();
        if !names.insert(key) {
            return Err(SiftError::OutputCollision(rel.display().to_string()));
        }
        plan.push((input.clone(), rel));
    }

    // Preflight: overwrite refusal + target/source equality.
    for (input, rel) in &plan {
        let target = out_abs.join(rel);
        if let Some(src) = &input.path {
            if absolute_norm(src) == target {
                return Err(SiftError::PathOverlap(
                    "output target is a source file".to_string(),
                ));
            }
        }
        if target.exists() && !opts.force {
            return Err(SiftError::OutputExists(target));
        }
    }

    let jobs = if opts.jobs == 0 {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    } else {
        opts.jobs
    };

    let run = |item: &(InputSource, PathBuf)| -> Result<FileRedactStats> {
        // Stop scheduling new files after a shutdown request.
        if opts.pipeline.shutdown_requested() {
            return Err(SiftError::Cancelled);
        }
        let target = out_abs.join(&item.1);
        let mut st = redact_one(&item.0, &target, opts, redactor)?;
        st.output = item.1.to_string_lossy().replace('\\', "/");
        Ok(st)
    };

    let results: Vec<Result<FileRedactStats>> = if jobs > 1 && plan.len() > 1 {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(jobs)
            .build()
            .map_err(|e| SiftError::Io {
                path: None,
                source: std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string()),
            })?;
        pool.install(|| plan.par_iter().map(run).collect())
    } else {
        plan.iter().map(run).collect()
    };
    let mut files = Vec::new();
    let mut total_repl = 0usize;
    for r in results {
        let st = r?;
        total_repl += st.replacements;
        files.push(st);
    }
    files.sort_by(|a, b| a.output.cmp(&b.output));
    Ok(RedactReport {
        files,
        replacements: total_repl,
        skipped_symlinks: skipped,
    })
}

/// Options for [`create_bundle`].
#[derive(Debug, Clone)]
pub struct BundleOptions {
    /// Scan options.
    pub scan: ScanOptions,
    /// Output directory.
    pub output: PathBuf,
    /// Replace an existing bundle directory.
    pub force: bool,
    /// Maximum error events exported (redacted) into the bundle.
    pub event_limit: usize,
}

/// Result of bundle creation.
#[derive(Debug)]
pub struct BundleReport {
    /// Bundle directory written.
    pub output: PathBuf,
    /// Files in the bundle.
    pub files: Vec<String>,
    /// Error events included.
    pub events_included: usize,
    /// Incident windows found.
    pub incidents: usize,
    /// Redactions applied to exported events.
    pub replacements: usize,
}

#[derive(Serialize)]
struct ManifestFile {
    path: String,
    sha256: String,
    bytes: u64,
}

fn write_staged(staging: &Path, name: &str, content: &str) -> Result<()> {
    let p = staging.join(name);
    std::fs::write(&p, content).map_err(|e| SiftError::Io {
        path: Some(p),
        source: e,
    })
}

/// Create an incident bundle directory (layout in FORMAT_SPEC.md). The
/// bundle is staged in a sibling temp directory and renamed into place
/// only when complete. `redactor` is shared with the query path.
pub fn create_bundle(
    path_args: &[String],
    inputs: &[InputSource],
    opts: &BundleOptions,
    redactor: &Arc<Redactor>,
) -> Result<BundleReport> {
    if inputs.iter().any(|i| i.path.is_none()) {
        return Err(SiftError::InvalidArgument(
            "bundle requires file/directory inputs (stdin is not supported)".to_string(),
        ));
    }
    ensure_no_overlap(path_args, &opts.output)?;
    let out_abs = absolute_norm(&opts.output);
    if out_abs.exists() && !opts.force {
        return Err(SiftError::OutputExists(out_abs.clone()));
    }

    let report = scan_inputs(inputs, &opts.scan)?;
    let filter = Filter {
        min_level: Some(Severity::Error),
        ..Default::default()
    };
    let q = query_inputs(
        inputs,
        &QueryOptions {
            pipeline: opts.scan.pipeline.clone(),
            filter,
            limit: opts.event_limit,
            context: 0,
            redactor: Some(Arc::clone(redactor)),
        },
    )?;

    let parent = out_abs
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&parent).map_err(|e| SiftError::Io {
        path: Some(parent.clone()),
        source: e,
    })?;
    let base = out_abs
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("bundle")
        .to_string();
    let staging = parent.join(format!(".{base}.sift-tmp-{}", std::process::id()));
    let cleanup = |staging: &Path| {
        let _ = std::fs::remove_dir_all(staging);
    };
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| SiftError::Io {
            path: Some(staging.clone()),
            source: e,
        })?;
    }
    std::fs::create_dir_all(&staging).map_err(|e| SiftError::Io {
        path: Some(staging.clone()),
        source: e,
    })?;

    let staged = (|| -> Result<()> {
        write_staged(
            &staging,
            "summary.json",
            &format!("{}\n", crate::output::scan_json(&report)),
        )?;
        let mut events = String::new();
        for ev in &q.events {
            events.push_str(&serde_json::to_string(ev).unwrap_or_default());
            events.push('\n');
        }
        write_staged(&staging, "events.jsonl", &events)?;
        let incidents_doc = serde_json::json!({
            "window_secs": report.incident_window_secs,
            "threshold": report.incident_threshold,
            "note": "Candidate windows are statistical groupings of error bursts, not proof of a single root cause.",
            "incidents": report.incidents,
        });
        write_staged(
            &staging,
            "incidents.json",
            &format!(
                "{}\n",
                serde_json::to_string_pretty(&incidents_doc).unwrap()
            ),
        )?;
        let diag_doc = serde_json::json!({
            "diagnostics": report.diagnostics,
            "files": report.files,
            "cardinality_overflow": report.cardinality_overflow,
            "distinct_trace_ids": report.distinct_trace_ids,
            "distinct_request_ids": report.distinct_request_ids,
            "max_cardinality": opts.scan.max_cardinality,
        });
        write_staged(
            &staging,
            "diagnostics.json",
            &format!("{}\n", serde_json::to_string_pretty(&diag_doc).unwrap()),
        )?;
        let red_doc = serde_json::json!({
            "replacements": q.replacements,
            "scope": "exported events in events.jsonl",
            "detectors": {
                "authorization_header": redactor.detectors().authorization_header,
                "bearer_tokens": redactor.detectors().bearer_tokens,
                "key_assignments": redactor.detectors().key_assignments,
                "secret_query_params": redactor.detectors().secret_query_params,
                "known_key_formats": redactor.detectors().known_key_formats,
                "email_addresses": redactor.detectors().email_addresses,
            },
            "custom_pattern_rules": redactor.pattern_count(),
        });
        write_staged(
            &staging,
            "redaction.json",
            &format!("{}\n", serde_json::to_string_pretty(&red_doc).unwrap()),
        )?;
        write_staged(
            &staging,
            "report.html",
            &crate::output::bundle_html(&report),
        )?;
        Ok(())
    })();
    if let Err(e) = staged {
        cleanup(&staging);
        return Err(e);
    }

    let content_names = [
        "diagnostics.json",
        "events.jsonl",
        "incidents.json",
        "redaction.json",
        "report.html",
        "summary.json",
    ];
    let mut checksum_lines = String::new();
    let mut manifest_files: Vec<ManifestFile> = Vec::new();
    for name in content_names {
        let p = staging.join(name);
        let h = match sha256_hex(&p) {
            Ok(h) => h,
            Err(e) => {
                cleanup(&staging);
                return Err(e);
            }
        };
        let bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        checksum_lines.push_str(&format!("{h}  {name}\n"));
        manifest_files.push(ManifestFile {
            path: name.to_string(),
            sha256: h,
            bytes,
        });
    }
    if let Err(e) = write_staged(&staging, "checksums.sha256", &checksum_lines) {
        cleanup(&staging);
        return Err(e);
    }
    let ck_path = staging.join("checksums.sha256");
    let ck_hash = match sha256_hex(&ck_path) {
        Ok(h) => h,
        Err(e) => {
            cleanup(&staging);
            return Err(e);
        }
    };
    let ck_bytes = std::fs::metadata(&ck_path).map(|m| m.len()).unwrap_or(0);
    manifest_files.push(ManifestFile {
        path: "checksums.sha256".to_string(),
        sha256: ck_hash,
        bytes: ck_bytes,
    });
    manifest_files.sort_by(|a, b| a.path.cmp(&b.path));

    let input_meta: Vec<serde_json::Value> = report
        .files
        .iter()
        .map(|f: &FileStats| {
            let size = inputs
                .iter()
                .find(|i| i.name == f.name)
                .and_then(|i| i.path.as_ref())
                .and_then(|p| std::fs::metadata(p).ok())
                .map(|m| m.len())
                .unwrap_or(0);
            serde_json::json!({
                "name": f.name,
                "size_bytes": size,
                "total_records": f.total_records,
                "parsed_records": f.parsed_records,
                "malformed_records": f.malformed_records,
            })
        })
        .collect();
    let manifest = serde_json::json!({
        "format_version": 1,
        "tool": "sift",
        "tool_version": env!("CARGO_PKG_VERSION"),
        "generated_from_latest_event": report.time_max.map(|t| t.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()),
        "note": "Content files are byte-reproducible for identical inputs and options. This manifest's own hash is not self-referential; verify with `sift verify-bundle`.",
        "inputs": input_meta,
        "files": manifest_files,
        "limits": {
            "event_limit": opts.event_limit,
            "max_cardinality": opts.scan.max_cardinality,
            "window_secs": opts.scan.window_secs,
            "incident_threshold": opts.scan.incident_threshold,
        },
        "events_included": q.events.len(),
        "redactions_applied": q.replacements,
    });
    if let Err(e) = write_staged(
        &staging,
        "manifest.json",
        &format!("{}\n", serde_json::to_string_pretty(&manifest).unwrap()),
    ) {
        cleanup(&staging);
        return Err(e);
    }

    // Cancellation gate: never publish after a shutdown request —
    // remove the staged bundle and leave any existing output intact.
    if opts.scan.pipeline.shutdown_requested() {
        cleanup(&staging);
        return Err(SiftError::Cancelled);
    }

    // Publish (with rollback when replacing via --force).
    let mut backup: Option<PathBuf> = None;
    if out_abs.exists() {
        let b = parent.join(format!(".{base}.sift-old-{}", std::process::id()));
        if let Err(e) = std::fs::rename(&out_abs, &b) {
            cleanup(&staging);
            return Err(SiftError::Io {
                path: Some(out_abs.clone()),
                source: e,
            });
        }
        backup = Some(b);
    }
    match std::fs::rename(&staging, &out_abs) {
        Ok(()) => {
            if let Some(b) = &backup {
                let _ = std::fs::remove_dir_all(b);
            }
        }
        Err(e) => {
            if let Some(b) = &backup {
                let _ = std::fs::rename(b, &out_abs);
            }
            cleanup(&staging);
            return Err(SiftError::Io {
                path: Some(out_abs.clone()),
                source: e,
            });
        }
    }

    Ok(BundleReport {
        output: out_abs,
        files: vec![
            "checksums.sha256".into(),
            "diagnostics.json".into(),
            "events.jsonl".into(),
            "incidents.json".into(),
            "manifest.json".into(),
            "redaction.json".into(),
            "report.html".into(),
            "summary.json".into(),
        ],
        events_included: q.events.len(),
        incidents: report.incidents.len(),
        replacements: q.replacements,
    })
}

/// Parse and structurally validate a bundle manifest from text.
/// Pure function (no filesystem access) — this is the fuzz boundary
/// for untrusted manifest input.
pub fn parse_manifest(text: &str) -> std::result::Result<serde_json::Value, String> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("invalid manifest.json: {e}"))?;
    if v.get("format_version").and_then(|x| x.as_u64()) != Some(1) {
        return Err("unsupported bundle format_version".to_string());
    }
    if v.get("files").and_then(|f| f.as_array()).is_none() {
        return Err("manifest missing files array".to_string());
    }
    Ok(v)
}

/// Verify a bundle directory against its manifest hashes. Returns a list
/// of problems (empty = valid).
pub fn verify_bundle(dir: &Path) -> std::result::Result<Vec<String>, String> {
    let manifest_path = dir.join("manifest.json");
    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("cannot read manifest.json: {e}"))?;
    let v = parse_manifest(&text)?;
    if v.get("format_version").and_then(|x| x.as_u64()) != Some(1) {
        return Err("unsupported bundle format_version".to_string());
    }
    let mut problems = Vec::new();
    let files = v
        .get("files")
        .and_then(|f| f.as_array())
        .ok_or_else(|| "manifest missing files array".to_string())?;
    let mut seen: HashSet<String> = HashSet::new();
    for f in files {
        let name = f
            .get("path")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let expect = f
            .get("sha256")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if name.is_empty() || name.contains('/') || name.contains('\\') || name == ".." {
            problems.push(format!("unsafe file entry in manifest: {name}"));
            continue;
        }
        seen.insert(name.clone());
        let p = dir.join(&name);
        match sha256_hex(&p) {
            Ok(h) if h == expect => {}
            Ok(h) => problems.push(format!(
                "checksum mismatch: {name} (manifest {expect}, actual {h})"
            )),
            Err(e) => problems.push(format!("missing/unreadable bundle file {name}: {e}")),
        }
    }
    let ck = dir.join("checksums.sha256");
    if let Ok(text) = std::fs::read_to_string(&ck) {
        for line in text.lines() {
            let mut parts = line.splitn(2, "  ");
            let hash = parts.next().unwrap_or("");
            let name = parts.next().unwrap_or("");
            if !seen.contains(name) {
                problems.push(format!("checksums.sha256 lists unknown file: {name}"));
            } else if let Some(entry) = files
                .iter()
                .find(|f| f.get("path").and_then(|x| x.as_str()) == Some(name))
            {
                if entry.get("sha256").and_then(|x| x.as_str()) != Some(hash) {
                    problems.push(format!("checksums.sha256 disagrees with manifest: {name}"));
                }
            }
        }
    }
    // Exported events must carry no leftover raw event struct markers for
    // context (bundle events are error-only, context=0 by construction).
    Ok(problems)
}

/// Render exported events for debugging in tests (ensures LogEvent import
/// is meaningful in this module's public surface).
pub fn events_to_jsonl(events: &[LogEvent]) -> String {
    events
        .iter()
        .map(|e| serde_json::to_string(e).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}
