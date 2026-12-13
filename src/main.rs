//! Sift CLI. Thin argument/IO layer over the `sift` core library:
//! all parsing, aggregation, redaction and export logic lives in the
//! library so it can be tested and reused without the binary.
//!
//! Exit codes: 0 success, 1 runtime error, 2 usage error, 3 no inputs.

use clap::{Parser, Subcommand, ValueEnum};
use sift::event::{Severity, SourceFormat};
use sift::export::{BundleOptions, RedactOptions, create_bundle, redact_paths, verify_bundle};
use sift::pipeline::{
    CorrelateOptions, PipelineOptions, QueryOptions, ScanOptions, correlate_inputs,
    discover_inputs, parse_timestamp_str, query_inputs, scan_inputs,
};
use sift::redaction::Redactor;
use sift::{Filter, SiftError, output};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(
    name = "sift",
    version,
    about = "Sift — high-performance log analysis and incident intelligence",
    long_about = "Sift scans, filters, correlates, redacts and bundles log files locally. \
                  Everything is streamed with bounded memory; source files are never modified \
                  and no data leaves the machine."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
enum InputFormatArg {
    Auto,
    Jsonl,
    Logfmt,
    Plain,
}

impl InputFormatArg {
    fn to_source(self) -> Option<SourceFormat> {
        match self {
            InputFormatArg::Auto => None,
            InputFormatArg::Jsonl => Some(SourceFormat::Jsonl),
            InputFormatArg::Logfmt => Some(SourceFormat::Logfmt),
            InputFormatArg::Plain => Some(SourceFormat::Plain),
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
enum OutputFormatArg {
    Human,
    Json,
    Jsonl,
    Csv,
}

/// Arguments shared by commands that read log inputs.
#[derive(clap::Args, Debug, Clone)]
struct CommonArgs {
    /// Input files/directories (`-` = stdin). Directories are walked recursively.
    #[arg(required = true, value_name = "PATH")]
    paths: Vec<String>,
    /// Force record format (default: auto-detect per record).
    #[arg(long = "input-format", value_enum, default_value_t = InputFormatArg::Auto)]
    input_format: InputFormatArg,
    /// Worker threads for multi-file scans (0 = available cores).
    #[arg(short = 'j', long = "jobs", default_value_t = 0)]
    jobs: usize,
    /// Buffered reader size in bytes.
    #[arg(long = "buffer-size", default_value_t = 64 * 1024)]
    buffer_size: usize,
    /// Maximum record size in bytes; longer records are counted malformed.
    #[arg(long = "max-record-bytes", default_value_t = 1024 * 1024)]
    max_record_bytes: usize,
    /// Distinct-key cardinality cap (top errors, trace/request ids, buckets).
    #[arg(long = "max-cardinality", default_value_t = 50_000)]
    max_cardinality: usize,
    /// Multiline framing: indented lines continue the previous record.
    #[arg(long = "multiline")]
    multiline: bool,
    /// Follow symlinks during directory walks (default: skip + report).
    #[arg(long = "follow-symlinks")]
    follow_symlinks: bool,
    /// Grace period in ms after Ctrl-C/SIGINT/SIGTERM: in-flight files
    /// may finish within it; a second signal aborts immediately.
    /// Exit code on cancellation is 130 and no partial output is published.
    #[arg(long = "shutdown-timeout-ms", default_value_t = 5000)]
    shutdown_timeout_ms: u64,
}

impl CommonArgs {
    fn pipeline(&self) -> PipelineOptions {
        PipelineOptions {
            shutdown: sift::shutdown::global(),
            shutdown_timeout_ms: self.shutdown_timeout_ms,
            buffer_size: self.buffer_size,
            max_record_bytes: self.max_record_bytes,
            multiline: self.multiline,
            input_format: self.input_format.to_source(),
            follow_symlinks: self.follow_symlinks,
        }
    }
    fn discover(&self) -> Result<Vec<sift::pipeline::InputSource>, SiftError> {
        let (inputs, skipped) = discover_inputs(&self.paths, self.follow_symlinks)?;
        if skipped > 0 {
            eprintln!(
                "note: skipped {skipped} symlinked entr{} during discovery",
                if skipped == 1 { "y" } else { "ies" }
            );
        }
        Ok(inputs)
    }
}

/// Filter arguments shared by `query`/`correlate` style operations.
#[derive(clap::Args, Debug, Clone)]
struct FilterArgs {
    /// Minimum severity (inclusive), e.g. error.
    #[arg(long = "level", value_name = "LEVEL")]
    level: Option<String>,
    /// Exact severity.
    #[arg(long = "level-exact", value_name = "LEVEL")]
    level_exact: Option<String>,
    /// Service name (repeatable).
    #[arg(long = "service", value_name = "NAME")]
    service: Vec<String>,
    /// Host name (repeatable).
    #[arg(long = "host", value_name = "NAME")]
    host: Vec<String>,
    /// Earliest timestamp (inclusive).
    #[arg(long = "since", value_name = "TS")]
    since: Option<String>,
    /// Latest timestamp (inclusive).
    #[arg(long = "until", value_name = "TS")]
    until: Option<String>,
    /// Exact error type.
    #[arg(long = "error-type", value_name = "TYPE")]
    error_type: Option<String>,
    /// Substring match on the message.
    #[arg(long = "text", value_name = "TEXT")]
    text: Option<String>,
    /// Case-insensitive --text match.
    #[arg(long = "ignore-case")]
    ignore_case: bool,
    /// Apply redaction to output events.
    #[arg(long = "redact")]
    redact: bool,
    /// Redaction policy YAML (with --redact; defaults to built-ins).
    #[arg(long = "policy", value_name = "PATH")]
    policy: Option<PathBuf>,
}

impl FilterArgs {
    fn build(
        &self,
        trace_id: Option<String>,
        span_id: Option<String>,
        request_id: Option<String>,
    ) -> Result<Filter, SiftError> {
        let parse_ts =
            |opt: &Option<String>, flag: &str| -> Result<Option<jiff::Timestamp>, SiftError> {
                match opt {
                    None => Ok(None),
                    Some(s) => parse_timestamp_str(s).map(Some).ok_or_else(|| {
                        SiftError::InvalidArgument(format!("cannot parse {flag} timestamp: {s:?}"))
                    }),
                }
            };
        Ok(Filter {
            min_level: self.level.as_ref().map(|s| Severity::parse(s)).filter(|_| {
                // --level with an unrecognized value is a usage error, not a silent no-op.
                true
            }),
            exact_level: self.level_exact.as_ref().map(|s| Severity::parse(s)),
            services: self.service.iter().cloned().collect(),
            hosts: self.host.iter().cloned().collect(),
            since: parse_ts(&self.since, "--since")?,
            until: parse_ts(&self.until, "--until")?,
            trace_id,
            span_id,
            request_id,
            error_type: self.error_type.clone(),
            text: self.text.clone(),
            ignore_case: self.ignore_case,
        })
    }
    fn validate_levels(&self) -> Result<(), SiftError> {
        for (val, flag) in [
            (&self.level, "--level"),
            (&self.level_exact, "--level-exact"),
        ] {
            if let Some(v) = val {
                if Severity::parse(v) == Severity::Unknown {
                    return Err(SiftError::InvalidArgument(format!(
                        "{flag} value {v:?} is not a known severity"
                    )));
                }
            }
        }
        Ok(())
    }
    fn redactor(&self) -> Result<Option<Arc<Redactor>>, SiftError> {
        if !self.redact {
            if self.policy.is_some() {
                return Err(SiftError::InvalidArgument(
                    "--policy requires --redact".to_string(),
                ));
            }
            return Ok(None);
        }
        let r = match &self.policy {
            Some(p) => Redactor::from_yaml_file(p)?,
            None => Redactor::builtin()?,
        };
        Ok(Some(Arc::new(r)))
    }
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Summarize one or more log inputs.
    Scan {
        #[command(flatten)]
        common: CommonArgs,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
        /// Top recurring errors to report.
        #[arg(long = "top-k", default_value_t = 20)]
        top_k: usize,
        /// Incident bucket width in seconds.
        #[arg(long = "window-secs", default_value_t = 300)]
        window_secs: i64,
        /// Minimum errors per bucket for a candidate incident window.
        #[arg(long = "incident-threshold", default_value_t = 5)]
        incident_threshold: u64,
    },
    /// Filter events across inputs.
    Query {
        #[command(flatten)]
        common: CommonArgs,
        #[command(flatten)]
        filter: FilterArgs,
        /// Exact trace id.
        #[arg(long = "trace-id", value_name = "ID")]
        trace_id: Option<String>,
        /// Exact span id.
        #[arg(long = "span-id", value_name = "ID")]
        span_id: Option<String>,
        /// Exact request id.
        #[arg(long = "request-id", value_name = "ID")]
        request_id: Option<String>,
        /// Maximum matched events returned (scan continues for counts).
        #[arg(long = "limit", default_value_t = 10_000)]
        limit: usize,
        /// Context events around each match.
        #[arg(long = "context", default_value_t = 0)]
        context: usize,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
    },
    /// Find events sharing a trace, request or span id.
    Correlate {
        #[command(flatten)]
        common: CommonArgs,
        /// Trace id to find.
        #[arg(long = "trace-id", value_name = "ID")]
        trace_id: Option<String>,
        /// Request id to find.
        #[arg(long = "request-id", value_name = "ID")]
        request_id: Option<String>,
        /// Span id to find.
        #[arg(long = "span-id", value_name = "ID")]
        span_id: Option<String>,
        /// Maximum matched events returned.
        #[arg(long = "limit", default_value_t = 10_000)]
        limit: usize,
        /// Context events around each match.
        #[arg(long = "context", default_value_t = 2)]
        context: usize,
        /// Apply redaction to output events.
        #[arg(long = "redact")]
        redact: bool,
        /// Redaction policy YAML (with --redact).
        #[arg(long = "policy", value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
    },
    /// Show only candidate incident windows.
    Incidents {
        #[command(flatten)]
        common: CommonArgs,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
        /// Incident bucket width in seconds.
        #[arg(long = "window-secs", default_value_t = 300)]
        window_secs: i64,
        /// Minimum errors per bucket.
        #[arg(long = "incident-threshold", default_value_t = 5)]
        incident_threshold: u64,
    },
    /// Write redacted copies of log files (sources untouched).
    Redact {
        #[command(flatten)]
        common: CommonArgs,
        /// Output directory (required).
        #[arg(long = "output", required = true, value_name = "DIR")]
        output: PathBuf,
        /// Redaction policy YAML (default: built-ins).
        #[arg(long = "policy", value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Replace existing output files.
        #[arg(long = "force")]
        force: bool,
    },
    /// Export a sanitized incident bundle (summary, events, checksums).
    Bundle {
        #[command(flatten)]
        common: CommonArgs,
        /// Output bundle directory (required).
        #[arg(long = "output", required = true, value_name = "DIR")]
        output: PathBuf,
        /// Redaction policy YAML (default: built-ins).
        #[arg(long = "policy", value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Replace an existing bundle directory.
        #[arg(long = "force")]
        force: bool,
        /// Maximum error events exported.
        #[arg(long = "event-limit", default_value_t = 1000)]
        event_limit: usize,
        /// Incident bucket width in seconds.
        #[arg(long = "window-secs", default_value_t = 300)]
        window_secs: i64,
        /// Minimum errors per bucket.
        #[arg(long = "incident-threshold", default_value_t = 5)]
        incident_threshold: u64,
        /// Top recurring errors in the summary.
        #[arg(long = "top-k", default_value_t = 20)]
        top_k: usize,
    },
    /// Verify an incident bundle against its manifest checksums.
    VerifyBundle {
        /// Bundle directory.
        #[arg(value_name = "DIR")]
        dir: PathBuf,
    },
    /// Print environment and self-check information.
    Doctor,
    /// Print the Sift version (also `sift --version`).
    Version,
    /// Generate shell completions to stdout (bash, zsh, fish, powershell, elvish).
    Completions {
        /// Target shell.
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

fn scan_opts(common: &CommonArgs, top_k: usize, window_secs: i64, threshold: u64) -> ScanOptions {
    ScanOptions {
        pipeline: common.pipeline(),
        jobs: common.jobs,
        max_cardinality: common.max_cardinality,
        top_k,
        window_secs,
        incident_threshold: threshold,
    }
}

fn load_redactor(policy: &Option<PathBuf>) -> Result<Arc<Redactor>, SiftError> {
    let r = match policy {
        Some(p) => Redactor::from_yaml_file(p)?,
        None => Redactor::builtin()?,
    };
    Ok(Arc::new(r))
}

fn run(cli: Cli) -> Result<(), SiftError> {
    match cli.command {
        Command::Version => {
            println!("sift {}", env!("CARGO_PKG_VERSION"));
        }
        Command::Completions { shell } => {
            use clap::CommandFactory;
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "sift", &mut std::io::stdout());
        }
        Command::Doctor => {
            let cores = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(0);
            println!("sift {}", env!("CARGO_PKG_VERSION"));
            println!(
                "  os/arch      : {} / {}",
                std::env::consts::OS,
                std::env::consts::ARCH
            );
            println!("  cpu cores    : {cores}");
            println!("  toolchain    : stable Rust >= 1.85 (edition 2024)");
            println!("  formats      : jsonl, logfmt, plain text; gzip by magic bytes");
            println!("  exit codes   : 0 ok, 1 error, 2 usage, 3 no inputs, 130 cancelled");
            println!("  colors       : never emitted (NO_COLOR-safe)");
            println!("  unsafe code  : none (forbid(unsafe_code) in the core library)");
        }
        Command::VerifyBundle { dir } => match verify_bundle(&dir) {
            Ok(problems) if problems.is_empty() => {
                println!("bundle OK: {}", dir.display());
            }
            Ok(problems) => {
                for p in &problems {
                    eprintln!("bundle problem: {p}");
                }
                return Err(SiftError::InvalidArgument(format!(
                    "bundle verification failed with {} problem(s)",
                    problems.len()
                )));
            }
            Err(msg) => {
                return Err(SiftError::InvalidArgument(msg));
            }
        },
        Command::Scan {
            common,
            format,
            top_k,
            window_secs,
            incident_threshold,
        } => {
            let inputs = common.discover()?;
            let report = scan_inputs(
                &inputs,
                &scan_opts(&common, top_k, window_secs, incident_threshold),
            )?;
            print!(
                "{}",
                match format {
                    OutputFormatArg::Human => output::scan_human(&report),
                    OutputFormatArg::Json | OutputFormatArg::Jsonl => output::scan_json(&report),
                    OutputFormatArg::Csv => output::scan_csv(&report),
                }
            );
        }
        Command::Incidents {
            common,
            format,
            window_secs,
            incident_threshold,
        } => {
            let inputs = common.discover()?;
            let report = scan_inputs(
                &inputs,
                &scan_opts(&common, 20, window_secs, incident_threshold),
            )?;
            match format {
                OutputFormatArg::Human => {
                    if report.incidents.is_empty() {
                        println!(
                            "no candidate incident windows ({}s buckets, >= {} errors each)",
                            window_secs, incident_threshold
                        );
                    } else {
                        for w in &report.incidents {
                            let svcs: Vec<String> =
                                w.services.iter().map(|(k, v)| format!("{k}={v}")).collect();
                            println!(
                                "{} .. {} errors={} {}",
                                w.start.strftime("%Y-%m-%dT%H:%M:%SZ"),
                                w.end.strftime("%Y-%m-%dT%H:%M:%SZ"),
                                w.error_count,
                                svcs.join(" ")
                            );
                            for e in w.top_errors.iter().take(5) {
                                println!("    {:>5}  {}", e.count, e.message);
                            }
                        }
                        println!(
                            "note: statistical grouping of error bursts, not proof of a single root cause."
                        );
                    }
                }
                OutputFormatArg::Json | OutputFormatArg::Jsonl => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "window_secs": window_secs,
                            "threshold": incident_threshold,
                            "incidents": report.incidents,
                        }))
                        .unwrap_or_default()
                    );
                }
                OutputFormatArg::Csv => {
                    println!("start,end,error_count,services");
                    for w in &report.incidents {
                        let svcs: Vec<String> =
                            w.services.iter().map(|(k, v)| format!("{k}={v}")).collect();
                        println!(
                            "{},{},{},{}",
                            w.start.strftime("%Y-%m-%dT%H:%M:%SZ"),
                            w.end.strftime("%Y-%m-%dT%H:%M:%SZ"),
                            w.error_count,
                            svcs.join(";")
                        );
                    }
                }
            }
        }
        Command::Query {
            common,
            filter,
            trace_id,
            span_id,
            request_id,
            limit,
            context,
            format,
        } => {
            filter.validate_levels()?;
            let built = filter.build(trace_id, span_id, request_id)?;
            let redactor = filter.redactor()?;
            let inputs = common.discover()?;
            let report = query_inputs(
                &inputs,
                &QueryOptions {
                    pipeline: common.pipeline(),
                    filter: built,
                    limit,
                    context,
                    redactor,
                },
            )?;
            print!(
                "{}",
                match format {
                    OutputFormatArg::Human => output::query_human(&report),
                    OutputFormatArg::Json => output::query_json(&report),
                    OutputFormatArg::Jsonl => output::query_jsonl(&report),
                    OutputFormatArg::Csv => output::query_csv(&report),
                }
            );
        }
        Command::Correlate {
            common,
            trace_id,
            request_id,
            span_id,
            limit,
            context,
            redact,
            policy,
            format,
        } => {
            if trace_id.is_none() && request_id.is_none() && span_id.is_none() {
                return Err(SiftError::InvalidArgument(
                    "correlate requires one of --trace-id, --request-id or --span-id".to_string(),
                ));
            }
            let redactor = if redact {
                Some(load_redactor(&policy)?)
            } else if policy.is_some() {
                return Err(SiftError::InvalidArgument(
                    "--policy requires --redact".to_string(),
                ));
            } else {
                None
            };
            let inputs = common.discover()?;
            let report = correlate_inputs(
                &inputs,
                &CorrelateOptions {
                    pipeline: common.pipeline(),
                    trace_id,
                    request_id,
                    span_id,
                    limit,
                    context,
                    redactor,
                },
            )?;
            print!(
                "{}",
                match format {
                    OutputFormatArg::Human => output::query_human(&report),
                    OutputFormatArg::Json => output::query_json(&report),
                    OutputFormatArg::Jsonl => output::query_jsonl(&report),
                    OutputFormatArg::Csv => output::query_csv(&report),
                }
            );
        }
        Command::Redact {
            common,
            output: out_dir,
            policy,
            force,
        } => {
            let redactor = load_redactor(&policy)?;
            let report = redact_paths(
                &common.paths,
                &RedactOptions {
                    pipeline: common.pipeline(),
                    jobs: common.jobs,
                    force,
                    output: out_dir.clone(),
                },
                &redactor,
            )?;
            for f in &report.files {
                println!(
                    "{}  records={} malformed={} invalid-utf8={} over-long={} redactions={}",
                    f.output, f.records, f.malformed, f.invalid_utf8, f.too_long, f.replacements
                );
            }
            println!(
                "wrote {} file(s) to {} ({} redactions{})",
                report.files.len(),
                out_dir.display(),
                report.replacements,
                if report.skipped_symlinks > 0 {
                    format!(", {} symlinks skipped", report.skipped_symlinks)
                } else {
                    String::new()
                }
            );
        }
        Command::Bundle {
            common,
            output: out_dir,
            policy,
            force,
            event_limit,
            window_secs,
            incident_threshold,
            top_k,
        } => {
            let redactor = load_redactor(&policy)?;
            let inputs = common.discover()?;
            let report = create_bundle(
                &common.paths,
                &inputs,
                &BundleOptions {
                    scan: scan_opts(&common, top_k, window_secs, incident_threshold),
                    output: out_dir.clone(),
                    force,
                    event_limit,
                },
                &redactor,
            )?;
            println!("bundle written to {}", report.output.display());
            println!("  files: {}", report.files.join(", "));
            println!(
                "  error events exported: {} (redactions: {})",
                report.events_included, report.replacements
            );
            println!("  candidate incident windows: {}", report.incidents);
            println!(
                "  verify with: sift verify-bundle {}",
                report.output.display()
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    // Tracing diagnostics go to stderr and stay off unless RUST_LOG is set.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("error")),
        )
        .with_writer(std::io::stderr)
        .try_init();

    // Graceful shutdown: first Ctrl-C/SIGINT/SIGTERM starts the grace
    // period (in-flight work may finish; no new files scheduled);
    // a second signal aborts immediately. Exit code 130, nothing
    // partially published. Failure to install handlers is non-fatal.
    if let Err(e) = sift::shutdown::install_global() {
        eprintln!("sift: warning: {e}");
    }

    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::from(0),
        Err(e) => {
            let code = e.exit_code();
            eprintln!("sift: {e}");
            ExitCode::from(code)
        }
    }
}
