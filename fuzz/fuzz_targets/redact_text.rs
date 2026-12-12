//! Fuzz target: redaction must be total and must not panic on arbitrary
//! input, including pathological (but linear-time-regex-safe) text.
#![no_main]

use libfuzzer_sys::fuzz_target;
use sift::redaction::Redactor;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    if let Ok(r) = Redactor::builtin() {
        let _ = r.redact_text(&s);
    }
});
