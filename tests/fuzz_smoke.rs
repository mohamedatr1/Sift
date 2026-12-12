//! Deterministic fuzz-smoke regression harness.
//!
//! The real fuzz targets live in `fuzz/` (cargo-fuzz, requires nightly).
//! This harness runs a seeded mutation loop over a small corpus with the
//! stable toolchain so parser robustness is exercised in ordinary CI:
//! mutated and truncated inputs must never panic the parsers, the
//! timestamp parser, or the redactor.

use sift::parsers::parse_auto;
use sift::redaction::Redactor;
use sift::timestamp::parse_timestamp;

const CORPUS: &[&str] = &[
    "{\"timestamp\":\"2026-01-15T10:00:00Z\",\"level\":\"error\",\"message\":\"boom\",\"trace_id\":\"abc123\"}",
    "level=error msg=\"quoted \\\"value\\\"\" service=pay retries=3",
    "2026-01-15T10:00:00Z ERROR [payments] failed password=sekrit",
    "{\"nested\":{\"a\":[1,2,{\"b\":\"c\"}]},\"n\":null,\"f\":1.5}",
    "ts=1768479000 level=warn msg=slow",
    "",
    " ",
    "{",
    "\"unterminated",
    "a=b",
    "====",
    "\u{2603} snowman \u{1f600} emoji line",
];

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
}

#[test]
fn every_truncation_is_safe() {
    let r = Redactor::builtin().unwrap();
    for line in CORPUS {
        for end in 0..=line.len() {
            if !line.is_char_boundary(end) {
                continue;
            }
            let s = &line[..end];
            let _ = parse_auto(s, "f.log", 1);
            let _ = r.redact_text(s);
            let _ = parse_timestamp(s);
        }
    }
}

#[test]
fn seeded_mutations_never_panic() {
    let r = Redactor::builtin().unwrap();
    let mut rng = Lcg(0x5eed);
    for _ in 0..20_000 {
        let base = CORPUS[(rng.next() as usize) % CORPUS.len()];
        let mut bytes: Vec<u8> = base.bytes().collect();
        // Apply 1-4 byte mutations.
        let mutations = 1 + (rng.next() % 4) as usize;
        for _ in 0..mutations {
            if bytes.is_empty() {
                break;
            }
            let pos = (rng.next() as usize) % bytes.len();
            match rng.next() % 3 {
                0 => bytes[pos] = (rng.next() & 0xff) as u8,
                1 => {
                    bytes.insert(pos, (rng.next() & 0xff) as u8);
                }
                _ => {
                    bytes.remove(pos);
                }
            }
        }
        let s = String::from_utf8_lossy(&bytes);
        let _ = parse_auto(&s, "f.log", 1);
        let _ = r.redact_text(&s);
        let _ = parse_timestamp(&s);
        // Also force the explicit-format paths.
        let _ = sift::parsers::parse_json_line(&s, "f.log", 1);
        let _ = sift::parsers::parse_logfmt_line(&s, "f.log", 1);
    }
}

#[test]
fn long_and_wide_inputs_are_safe() {
    let r = Redactor::builtin().unwrap();
    let long = "x".repeat(1_000_000);
    let _ = parse_auto(&long, "f.log", 1);
    let (out, _) = r.redact_text(&long);
    assert_eq!(out.len(), 1_000_000);
    let many_keys = (0..10_000)
        .map(|i| format!("k{i}=v{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let _ = parse_auto(&many_keys, "f.log", 1);
    let _ = r.redact_text(&many_keys);
}
