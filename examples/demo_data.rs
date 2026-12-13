//! Deterministic multi-service demo dataset generator for the
//! portfolio showcase (see PORTFOLIO_DEMO_GUIDE.md).
//!
//! Produces, into the output directory (default ./demo-logs):
//!   gateway.jsonl   JSON Lines from the API gateway
//!   payments.log    plain-text payments service (incl. an error burst)
//!   auth.logfmt     logfmt auth service
//!   inventory.log.gz gzip-compressed plain logs
//!
//! Story: a checkout request (trace demo-trace-0001) flows
//! gateway → checkout → payments, where payments times out repeatedly
//! (a 5-minute error burst = candidate incident window). Contains
//! planted *fake* secrets (password=hunter2-test etc.) solely to
//! demonstrate redaction, plus a few malformed lines. No real data.

use std::io::Write;
use std::path::PathBuf;

fn ts(offset_secs: u64) -> String {
    // Base 2026-01-15T10:00:00Z + offset seconds (same day, < 2h used).
    let s = 10 * 3600 + offset_secs;
    format!(
        "2026-01-15T{:02}:{:02}:{:02}Z",
        (s / 3600) % 24,
        (s / 60) % 60,
        s % 60
    )
}

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "demo-logs".to_string()),
    );
    std::fs::create_dir_all(&out).unwrap();

    // --- gateway.jsonl -------------------------------------------------
    {
        let mut w =
            std::io::BufWriter::new(std::fs::File::create(out.join("gateway.jsonl")).unwrap());
        let mut t = 0u64;
        for i in 0..300 {
            let trace = if i % 97 == 0 {
                "demo-trace-0001".to_string()
            } else {
                format!("trace-{i:04}")
            };
            let (lvl, msg) = if i % 97 == 0 {
                ("info", "POST /checkout accepted")
            } else if i % 31 == 0 {
                ("warn", "upstream latency high")
            } else {
                ("info", "GET /items 200")
            };
            writeln!(
                w,
                "{{\"timestamp\":\"{}\",\"level\":\"{}\",\"message\":\"{}\",\"service\":\"gateway\",\"host\":\"edge-01\",\"trace_id\":\"{}\",\"request_id\":\"req-{:04}\"}}",
                ts(t),
                lvl,
                msg,
                trace,
                i
            )
            .unwrap();
            t += 2;
            if i == 150 {
                writeln!(w, "{{broken json line").unwrap();
            }
        }
        w.flush().unwrap();
    }

    // --- payments.log (plain) with error burst -------------------------
    {
        let mut w =
            std::io::BufWriter::new(std::fs::File::create(out.join("payments.log")).unwrap());
        writeln!(w, "2026-01-15T10:01:00Z [payments] INFO service started").unwrap();
        writeln!(
            w,
            "2026-01-15T10:02:00Z [payments] INFO charge attempt trace_id=demo-trace-0001"
        )
        .unwrap();
        // 40 timeout errors within 10 minutes -> incident window (300s buckets).
        for i in 0..40 {
            let off = 600 + i * 15;
            writeln!(
                w,
                "{} [payments] ERROR payment gateway timeout after {} ms trace_id=demo-trace-{}",
                ts(off),
                3000 + (i % 5) * 500,
                if i == 0 {
                    "0001".to_string()
                } else {
                    format!("{:04}", 100 + i)
                }
            )
            .unwrap();
        }
        writeln!(
            w,
            "2026-01-15T10:20:00Z [payments] ERROR login failed password=hunter2-test user=demo-user"
        )
        .unwrap();
        writeln!(
            w,
            "2026-01-15T10:21:00Z [payments] INFO recovered, circuit breaker half-open"
        )
        .unwrap();
        w.flush().unwrap();
    }

    // --- auth.logfmt -----------------------------------------------------
    {
        let mut w =
            std::io::BufWriter::new(std::fs::File::create(out.join("auth.logfmt")).unwrap());
        let mut t = 120u64;
        for i in 0..200 {
            let (lvl, msg) = if i % 53 == 0 {
                ("error", "token validation failed")
            } else {
                ("info", "user session ok")
            };
            let trace = if i == 0 {
                "demo-trace-0001".to_string()
            } else {
                format!("trace-{:04}", i * 3 % 300)
            };
            writeln!(
                w,
                "ts={} level={} msg=\"{}\" service=auth host=idp-01 trace_id={}",
                ts(t),
                lvl,
                msg,
                trace
            )
            .unwrap();
            t += 3;
        }
        writeln!(
            w,
            "ts=2026-01-15T10:05:00Z level=info msg=\"oauth callback\" service=auth api_key=demo-secret-key-12345"
        )
        .unwrap();
        writeln!(
            w,
            "ts=2026-01-15T10:06:00Z level=info msg=\"Authorization: Bearer demo-token-abcdef123456\" service=auth"
        )
        .unwrap();
        writeln!(w, "{{malformed logfmt line").unwrap();
        w.flush().unwrap();
    }

    // --- inventory.log.gz -------------------------------------------------
    {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        let f = std::fs::File::create(out.join("inventory.log.gz")).unwrap();
        let mut gz = GzEncoder::new(f, Compression::fast());
        for i in 0..120 {
            let off = 180 + i * 4;
            writeln!(
                gz,
                "{} [inventory] INFO stock check sku-{} ok",
                ts(off),
                i % 40
            )
            .unwrap();
        }
        gz.finish().unwrap();
    }

    println!(
        "demo dataset written to {} (gateway.jsonl, payments.log, auth.logfmt, inventory.log.gz)",
        out.display()
    );
    println!("story trace: demo-trace-0001 (gateway -> payments timeout burst)");
}
