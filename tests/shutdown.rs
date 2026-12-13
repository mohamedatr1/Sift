//! Graceful-shutdown tests: cooperative cancellation semantics at the
//! library level (deterministic), plus real subprocess signal tests
//! (Unix SIGINT via `kill`, Windows targeted Ctrl-C event).

use sift::SiftError;
use sift::export::{BundleOptions, RedactOptions, create_bundle, redact_paths};
use sift::pipeline::{PipelineOptions, ScanOptions, discover_inputs, scan_inputs};
use sift::shutdown::Shutdown;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn write_big_jsonl(path: &Path, n: usize) {
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for i in 0..n {
        writeln!(
            w,
            "{{\"level\":\"info\",\"message\":\"event number {i}\",\"service\":\"svc\"}}"
        )
        .unwrap();
    }
    w.flush().unwrap();
}

fn opts_with_shutdown(handle: &Arc<Shutdown>, timeout_ms: u64) -> ScanOptions {
    ScanOptions {
        pipeline: PipelineOptions {
            shutdown: Some(Arc::clone(handle)),
            shutdown_timeout_ms: timeout_ms,
            ..Default::default()
        },
        jobs: 1,
        ..Default::default()
    }
}

#[test]
fn preset_flag_stops_scheduling_immediately() {
    let dir = tempfile::tempdir().unwrap();
    write_big_jsonl(&dir.path().join("a.jsonl"), 2000);
    write_big_jsonl(&dir.path().join("b.jsonl"), 2000);
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    handle.request();
    let start = Instant::now();
    let r = scan_inputs(&inputs, &opts_with_shutdown(&handle, 5000));
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn grace_period_lets_inflight_file_finish() {
    // Signal arrives mid-scan but with a generous grace timeout: the
    // in-flight file completes, result is Ok and complete.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 400_000);
    let (inputs, _) = discover_inputs(&[file.display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    let opts = opts_with_shutdown(&handle, 600_000);
    let worker = std::thread::spawn(move || scan_inputs(&inputs, &opts));
    // Wait well past worker startup + first-file scheduling check so
    // the request lands while the file is genuinely in flight.
    std::thread::sleep(Duration::from_millis(250));
    h2.request();
    let report = worker
        .join()
        .unwrap()
        .expect("scan must complete within grace");
    assert_eq!(report.parsed_records, 400_000);
}

#[test]
fn grace_expiry_aborts_promptly() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 400_000);
    let (inputs, _) = discover_inputs(&[file.display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    let opts = opts_with_shutdown(&handle, 50);
    let start = Instant::now();
    let worker = std::thread::spawn(move || scan_inputs(&inputs, &opts));
    std::thread::sleep(Duration::from_millis(20));
    h2.request();
    let r = worker.join().unwrap();
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(
        start.elapsed() < Duration::from_secs(30),
        "abort after grace expiry took {:?}",
        start.elapsed()
    );
}

#[test]
fn second_request_forces_immediate_abort() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 400_000);
    let (inputs, _) = discover_inputs(&[file.display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    // Huge grace: only the force (second request) can stop this fast.
    let opts = opts_with_shutdown(&handle, 600_000);
    let start = Instant::now();
    let worker = std::thread::spawn(move || scan_inputs(&inputs, &opts));
    std::thread::sleep(Duration::from_millis(20));
    h2.request();
    std::thread::sleep(Duration::from_millis(20));
    h2.request(); // second signal -> forced
    let r = worker.join().unwrap();
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(
        start.elapsed() < Duration::from_secs(30),
        "forced abort took {:?}",
        start.elapsed()
    );
}

#[test]
fn redact_cancel_removes_temp_and_preserves_existing_output() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("big.jsonl");
    write_big_jsonl(&src, 300_000);
    let out_root = tempfile::tempdir().unwrap();
    let outdir = out_root.path().join("out");
    std::fs::create_dir_all(&outdir).unwrap();
    // Pre-existing valid output that must survive a cancelled rewrite.
    std::fs::write(outdir.join("big.jsonl"), "SENTINEL-ORIGINAL\n").unwrap();

    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    let pipeline = PipelineOptions {
        shutdown: Some(Arc::clone(&handle)),
        shutdown_timeout_ms: 600_000,
        ..Default::default()
    };
    let outdir2 = outdir.clone();
    let src_path = src.display().to_string();
    let worker = std::thread::spawn(move || {
        redact_paths(
            &[src_path],
            &RedactOptions {
                pipeline,
                jobs: 1,
                force: true,
                output: outdir2,
            },
            &sift::Redactor::builtin().unwrap(),
        )
    });
    std::thread::sleep(Duration::from_millis(30));
    h2.request();
    h2.request(); // force
    let r = worker.join().unwrap();
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    // Existing output intact, no temp debris anywhere under outdir.
    assert_eq!(
        std::fs::read_to_string(outdir.join("big.jsonl")).unwrap(),
        "SENTINEL-ORIGINAL\n"
    );
    fn walk(p: &Path, acc: &mut Vec<String>) {
        for e in std::fs::read_dir(p).unwrap() {
            let e = e.unwrap();
            let path = e.path();
            if path.is_dir() {
                walk(&path, acc);
            } else if path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .contains("sift-tmp")
            {
                acc.push(path.display().to_string());
            }
        }
    }
    let mut debris = Vec::new();
    walk(&outdir, &mut debris);
    assert!(debris.is_empty(), "temp files leaked: {debris:?}");
}

#[test]
fn bundle_preset_shutdown_publishes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    write_big_jsonl(&dir.path().join("a.jsonl"), 100);
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    handle.request();
    let outdir = tempfile::tempdir().unwrap();
    let target = outdir.path().join("bundle");
    let r = create_bundle(
        &[dir.path().display().to_string()],
        &inputs,
        &BundleOptions {
            scan: ScanOptions {
                pipeline: PipelineOptions {
                    shutdown: Some(handle),
                    ..Default::default()
                },
                ..Default::default()
            },
            output: target.clone(),
            force: false,
            event_limit: 10,
        },
        &Arc::new(sift::Redactor::builtin().unwrap()),
    );
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(!target.exists(), "cancelled bundle must not be published");
}

/// Spawn the real binary scanning a large file, send it SIGINT, and
/// require: exit code 130, nothing on stdout (results are only
/// printed on completion), and an "interrupted" diagnostic.
#[cfg(unix)]
fn run_signal_subprocess_test() {
    use std::process::{Command, Stdio};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 2_000_000);

    let mut child = Command::new(env!("CARGO_BIN_EXE_sift"))
        .args([
            "scan",
            "--shutdown-timeout-ms",
            "50",
            "--format",
            "json",
            file.to_str().unwrap(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sift");

    std::thread::sleep(Duration::from_millis(300));
    assert!(
        child.try_wait().unwrap().is_none(),
        "child finished before the signal could be sent (dataset too small for this machine)"
    );
    send_shutdown_signal(&mut child);
    let out = child.wait_with_output().expect("wait for sift");
    assert_eq!(
        out.status.code(),
        Some(130),
        "expected cancellation exit 130, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty(),
        "partial stdout must not be published on cancellation, got {} bytes",
        out.stdout.len()
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("interrupted"), "stderr was: {stderr}");
}

#[cfg(unix)]
fn send_shutdown_signal(child: &mut std::process::Child) {
    let pid = child.id().to_string();
    let status = std::process::Command::new("kill")
        .args(["-INT", &pid])
        .status()
        .expect("run kill");
    assert!(status.success(), "kill -INT failed");
}

#[cfg(unix)]
#[test]
fn subprocess_sigint_exits_130_without_partial_stdout() {
    run_signal_subprocess_test();
}

/// Windows subprocess Ctrl-C test.
///
/// `#[ignore]`d by default: delivering a synthetic CTRL_C_EVENT
/// requires a real interactive console for the child process group.
/// In non-interactive harnesses (CI services, agent shells without a
/// console) GenerateConsoleCtrlEvent succeeds but no handler runs —
/// verified empirically (even an isolated ctrlc program does not
/// fire there, including with an AllocConsole attempt in the test),
/// while the identical flag mechanics are covered by
/// the library-level tests above (which run on Windows CI) and the
/// Unix subprocess test exercises the full signal→exit-130 path.
/// Run manually in an interactive console:
///   cargo test --test shutdown subprocess_ctrl_c -- --ignored --nocapture
/// (or run a long `sift scan` in a terminal and press Ctrl-C:
/// expect exit 130 and no partial stdout.)
#[cfg(windows)]
#[test]
#[ignore = "requires an interactive Windows console; see test docs"]
fn subprocess_ctrl_c_exits_130_without_partial_stdout() {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    // Windows signaling needs the child in its own process group so the
    // targeted CTRL_C_EVENT reaches only the child, not this test
    // process. CREATE_NEW_PROCESS_GROUP = 0x0000_0200.
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    // Ensure this test process has a console so SIGINT-style events
    // can be generated for the child group. Returns 0 if a console
    // already exists (fine) or on failure in console-less harnesses.
    // SAFETY: AllocConsole has no arguments and no memory effects.
    let _ = unsafe { windows_sys::Win32::System::Console::AllocConsole() };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 2_000_000);
    let mut child = Command::new(env!("CARGO_BIN_EXE_sift"))
        .args([
            "scan",
            "--shutdown-timeout-ms",
            "50",
            "--format",
            "json",
            file.to_str().unwrap(),
        ])
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sift");
    // Wait long enough for the child to install its signal handler
    // (process startup), while the 2M-line debug scan is still running.
    std::thread::sleep(Duration::from_millis(1500));
    assert!(
        child.try_wait().unwrap().is_none(),
        "child finished before the signal could be sent (dataset too small for this machine)"
    );
    // SAFETY: GenerateConsoleCtrlEvent with a specific process-group id
    // delivers CTRL_C_EVENT only to that group (not to this process).
    // All arguments are plain integers; no memory is accessed.
    let ok = unsafe {
        windows_sys::Win32::System::Console::GenerateConsoleCtrlEvent(
            windows_sys::Win32::System::Console::CTRL_C_EVENT,
            child.id(),
        )
    };
    assert!(ok != 0, "GenerateConsoleCtrlEvent failed");
    let out = child.wait_with_output().expect("wait for sift");
    assert_eq!(
        out.status.code(),
        Some(130),
        "expected cancellation exit 130, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty(),
        "partial stdout published on cancellation"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("interrupted"), "stderr was: {stderr}");
}
