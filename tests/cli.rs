//! End-to-end CLI tests driving the real `sift` binary.

use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn sift() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sift"))
}

fn write(dir: &Path, name: &str, content: &str) -> PathBuf {
    let p = dir.join(name);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(&p, content).unwrap();
    p
}

fn hash(p: &Path) -> String {
    let data = std::fs::read(p).unwrap();
    Sha256::digest(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn run_with_stdin(args: &[&str], stdin_data: &str) -> (bool, String, String) {
    let mut child = sift()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_data.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn sample_logs(dir: &Path) {
    write(
        dir,
        "app.jsonl",
        "{\"timestamp\":\"2026-01-15T10:00:01Z\",\"level\":\"info\",\"message\":\"started\",\"service\":\"api\",\"trace_id\":\"t-1\"}\n\
{\"timestamp\":\"2026-01-15T10:00:02Z\",\"level\":\"error\",\"message\":\"payment failed: password=hunter2-test\",\"service\":\"payments\",\"trace_id\":\"t-1\",\"request_id\":\"r-9\"}\n\
{\"timestamp\":\"2026-01-15T10:00:03Z\",\"level\":\"error\",\"message\":\"payment failed: password=hunter2-test\",\"service\":\"payments\",\"trace_id\":\"t-2\",\"request_id\":\"r-10\"}\n\
{broken json\n",
    );
    write(
        dir,
        "sys.log",
        "2026-01-15T10:00:04Z ERROR [payments] gateway timeout\nlevel=warn msg=\"slow query\" service=api trace_id=t-1\n",
    );
}

#[test]
fn scan_human_and_json() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args(["scan", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("records"), "{text}");
    assert!(text.contains("payment failed"), "{text}");

    let out = sift()
        .args(["scan", "--format", "json", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["total_records"], 6);
    assert_eq!(v["parsed_records"], 5);
    assert_eq!(v["malformed_records"], 1);
    assert_eq!(v["severity_distribution"]["error"], 3);
}

#[test]
fn scan_stdin() {
    let (ok, out, err) = run_with_stdin(
        &["scan", "--format", "json", "-"],
        "{\"level\":\"error\",\"message\":\"from stdin\"}\nplain ERROR line\n",
    );
    assert!(ok, "stderr: {err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["total_records"], 2);
    assert_eq!(v["parsed_records"], 2);
}

#[test]
fn query_filters() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args([
            "query",
            "--level",
            "error",
            "--service",
            "payments",
            "--format",
            "jsonl",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    for l in &lines {
        let v: serde_json::Value = serde_json::from_str(l).unwrap();
        assert_eq!(v["severity"], "error");
    }

    // Regression: query malformed tallies must match scan (no double-count).
    let out = sift()
        .args([
            "query",
            "--level",
            "error",
            "--format",
            "json",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["malformed_records"], 1, "{v}");
    assert_eq!(v["matched_total"], 3);
}

#[test]
fn correlate_trace_across_files() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args([
            "correlate",
            "--trace-id",
            "t-1",
            "--context",
            "0",
            "--format",
            "jsonl",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let count = text.lines().count();
    // t-1: jsonl info + error, logfmt warn = 3
    assert_eq!(count, 3, "{text}");
}

#[test]
fn correlate_requires_id_exit_2() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args(["correlate", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn redact_never_touches_sources_and_refuses_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let src_jsonl = dir.path().join("app.jsonl");
    let src_log = dir.path().join("sys.log");
    let before_j = hash(&src_jsonl);
    let before_l = hash(&src_log);
    // Output must live outside the input tree (overlap guard).
    let out_temp = tempfile::tempdir().unwrap();
    let outdir = out_temp.path().join("sanitized");

    let out = sift()
        .args([
            "redact",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(hash(&src_jsonl), before_j, "source modified!");
    assert_eq!(hash(&src_log), before_l, "source modified!");

    let redacted = std::fs::read_to_string(outdir.join("app.jsonl")).unwrap();
    assert!(
        !redacted.contains("hunter2-test"),
        "secret survived: {redacted}"
    );
    assert!(redacted.contains("[REDACTED]"));

    // Second run without --force must refuse.
    let out2 = sift()
        .args([
            "redact",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!out2.status.success());

    // With --force it succeeds.
    let out3 = sift()
        .args([
            "redact",
            "--force",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out3.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out3.stderr)
    );
}

#[test]
fn redact_logfmt_and_plain() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "x.log",
        "level=info msg=\"login ok\" user=bob password=plain-secret-1\n2026-01-15T10:00:00Z ERROR token=abc123-should-not-stay here\n",
    );
    let out_temp = tempfile::tempdir().unwrap();
    let outdir = out_temp.path().join("out");
    let out = sift()
        .args([
            "redact",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let redacted = std::fs::read_to_string(outdir.join("x.log")).unwrap();
    assert!(!redacted.contains("plain-secret-1"), "{redacted}");
    assert!(!redacted.contains("abc123-should-not-stay"), "{redacted}");
}

#[test]
fn bundle_and_verify_and_tamper_detection() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out_temp = tempfile::tempdir().unwrap();
    let bundle = out_temp.path().join("incident");
    let out = sift()
        .args([
            "bundle",
            "--output",
            bundle.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    for f in [
        "manifest.json",
        "summary.json",
        "events.jsonl",
        "incidents.json",
        "diagnostics.json",
        "redaction.json",
        "report.html",
        "checksums.sha256",
    ] {
        assert!(bundle.join(f).exists(), "missing {f}");
    }
    let events = std::fs::read_to_string(bundle.join("events.jsonl")).unwrap();
    assert!(
        !events.contains("hunter2-test"),
        "secret in bundle: {events}"
    );
    assert!(events.lines().count() >= 2);

    let out = sift()
        .args(["verify-bundle", bundle.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Tamper with an exported event; verification must fail.
    let mut tampered = std::fs::read_to_string(bundle.join("events.jsonl")).unwrap();
    tampered.push_str("tampered\n");
    std::fs::write(bundle.join("events.jsonl"), tampered).unwrap();
    let out = sift()
        .args(["verify-bundle", bundle.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!out.status.success(), "tampered bundle verified OK!");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("mismatch"), "{err}");
}

#[test]
fn bundle_refuses_existing_without_force() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out_temp = tempfile::tempdir().unwrap();
    let bundle = out_temp.path().join("incident");
    let a1 = [
        "bundle",
        "--output",
        bundle.to_str().unwrap(),
        dir.path().to_str().unwrap(),
    ];
    assert!(sift().args(a1).output().unwrap().status.success());
    let out = sift()
        .args([
            "bundle",
            "--output",
            bundle.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
}

#[test]
fn gzip_scan_via_cli() {
    use flate2::Compression;
    use flate2::write::GzEncoder;
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("a.log.gz");
    let mut enc = GzEncoder::new(std::fs::File::create(&p).unwrap(), Compression::fast());
    enc.write_all(b"{\"level\":\"error\",\"message\":\"zipped\"}\n")
        .unwrap();
    enc.finish().unwrap();
    let out = sift()
        .args(["scan", "--format", "json", p.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["parsed_records"], 1);
}

#[test]
fn exit_codes_no_inputs_and_missing_path() {
    let dir = tempfile::tempdir().unwrap();
    let out = sift()
        .args(["scan", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3), "empty dir should be exit 3");

    let missing = dir.path().join("nope.log");
    let out = sift()
        .args(["scan", missing.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn doctor_and_version() {
    let out = sift().args(["doctor"]).output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("sift"), "{text}");
    let out = sift().args(["version"]).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("sift"));
}

#[test]
fn multiline_framing() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "stack.log",
        "2026-01-15T10:00:00Z ERROR boom\n\tat com.example.Foo.bar(Foo.java:42)\n\tat com.example.Main.main(Main.java:1)\n2026-01-15T10:00:01Z INFO recovered\n",
    );
    let p = dir.path().join("stack.log");
    let out = sift()
        .args([
            "scan",
            "--multiline",
            "--format",
            "json",
            p.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        v["total_records"],
        2,
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn output_inside_input_tree_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let inside = dir.path().join("sanitized");
    let out = sift()
        .args([
            "redact",
            "--output",
            inside.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "output inside input tree must be refused"
    );
    assert!(!inside.exists(), "nothing should have been written");
}

#[test]
fn redact_policy_file() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let policy = write(
        dir.path(),
        "privacy.yaml",
        "version: 1\nreplacement: \"[XXX]\"\nsensitive_fields: [\"trace_id\"]\n",
    );
    let outdir = dir.path().join("san");
    let out = sift()
        .args([
            "redact",
            "--policy",
            policy.to_str().unwrap(),
            "--output",
            outdir.to_str().unwrap(),
            dir.path().join("app.jsonl").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let redacted = std::fs::read_to_string(outdir.join("app.jsonl")).unwrap();
    // trace_id is now a sensitive field per the custom policy.
    assert!(!redacted.contains("\"t-1\""), "{redacted}");
    assert!(redacted.contains("[XXX]"), "{redacted}");
}
