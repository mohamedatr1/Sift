//! Deterministic benchmark/test-data generator (no real secrets; the one
//! planted credential is the obvious fake marker `hunter2-test`).
//!
//! Usage: cargo run --release --example generate -- <OUT_DIR> [--records N]
//!        [--files N] [--format jsonl|logfmt|plain|mixed] [--seed S]

use std::io::Write;
use std::path::PathBuf;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[(self.next() as usize) % xs.len()]
    }
}

const SERVICES: &[&str] = &[
    "payments",
    "auth",
    "checkout",
    "search",
    "inventory",
    "notify",
];
const HOSTS: &[&str] = &["web-01", "web-02", "api-01", "db-01"];
const INFOS: &[&str] = &[
    "request completed",
    "cache hit",
    "health check ok",
    "user login",
    "job finished",
    "retry scheduled",
];
const ERRORS: &[&str] = &[
    "connection timeout after 3000 ms",
    "database connection pool exhausted",
    "upstream returned 502",
    "payment declined by gateway",
    "failed to write record: disk full",
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().cloned().unwrap_or_else(|| "data".into()));
    let mut records: u64 = 100_000;
    let mut files: usize = 4;
    let mut format = "mixed".to_string();
    let mut seed: u64 = 42;
    let mut clean = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--records" => {
                i += 1;
                records = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(records);
            }
            "--files" => {
                i += 1;
                files = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(files);
            }
            "--format" => {
                i += 1;
                format = args.get(i).cloned().unwrap_or(format);
            }
            "--seed" => {
                i += 1;
                seed = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(seed);
            }
            "--clean" => {
                clean = true;
            }
            _ => {}
        }
        i += 1;
    }
    std::fs::create_dir_all(&out).unwrap();
    let mut rng = Lcg(seed);
    let per_file = records / files.max(1) as u64;
    // Deterministic base time: 2026-01-15T10:00:00Z, one event per second.
    let mut counter: u64 = 0;
    for f in 0..files {
        let fmt = match format.as_str() {
            "jsonl" | "logfmt" | "plain" => format.clone(),
            _ => ["jsonl", "logfmt", "plain"][f % 3].to_string(),
        };
        let ext = match fmt.as_str() {
            "jsonl" => "jsonl",
            "logfmt" => "logfmt",
            _ => "log",
        };
        let path = out.join(format!("file-{f:03}.{ext}"));
        let mut w = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        for _ in 0..per_file {
            let secs_total = 10 * 3600 + counter; // from 10:00:00, 1/sec
            let hh = (secs_total / 3600) % 24;
            let mm = (secs_total / 60) % 60;
            let ss = secs_total % 60;
            let ts = format!("2026-01-15T{hh:02}:{mm:02}:{ss:02}Z");
            let svc = rng.pick(SERVICES);
            let host = rng.pick(HOSTS);
            let is_err = rng.next() % 10 < 2; // ~20% errors, bursty enough with threshold defaults at scale
            let trace = format!("{:016x}", rng.next());
            let req = format!("req-{:08x}", rng.next() as u32);
            let line = if fmt == "jsonl" {
                if is_err {
                    let e = rng.pick(ERRORS);
                    format!(
                        "{{\"timestamp\":\"{ts}\",\"level\":\"error\",\"message\":\"{e}\",\"service\":\"{svc}\",\"host\":\"{host}\",\"trace_id\":\"{trace}\",\"request_id\":\"{req}\",\"error_type\":\"TimeoutError\",\"attempt\":{}}}",
                        rng.next() % 5
                    )
                } else {
                    let m = rng.pick(INFOS);
                    format!(
                        "{{\"timestamp\":\"{ts}\",\"level\":\"info\",\"message\":\"{m}\",\"service\":\"{svc}\",\"host\":\"{host}\",\"trace_id\":\"{trace}\",\"request_id\":\"{req}\"}}"
                    )
                }
            } else if fmt == "logfmt" {
                if is_err {
                    format!(
                        "ts={ts} level=error msg=\"{}\" service={svc} host={host} trace_id={trace} request_id={req}",
                        rng.pick(ERRORS)
                    )
                } else {
                    format!(
                        "ts={ts} level=info msg=\"{}\" service={svc} host={host} trace_id={trace} request_id={req}",
                        rng.pick(INFOS)
                    )
                }
            } else {
                // plain
                let (lvl, m) = if is_err {
                    ("ERROR", rng.pick(ERRORS))
                } else {
                    ("INFO", rng.pick(INFOS))
                };
                format!("{ts} {lvl} [{svc}] {m}")
            };
            writeln!(w, "{line}").unwrap();
            counter += 1;
            // Occasional planted fake secret + malformed line (deterministic).
            if counter % 50_000 == 0 {
                writeln!(
                    w,
                    "{{\"level\":\"info\",\"message\":\"login password=hunter2-test for svc\"}}"
                )
                .unwrap();
            }
            if !clean && counter % 77_777 == 0 {
                writeln!(w, "{{not valid json").unwrap();
            }
        }
        w.flush().unwrap();
        println!("wrote {} ({} records, {})", path.display(), per_file, fmt);
    }
    println!("total records: {counter} in {out:?}");
}
