//! Fuzz target: every parser entry point must be total (no panic) on
//! arbitrary bytes. Invalid UTF-8 is lossily converted first, mirroring
//! how truncated/corrupt input reaches the parsers after the pipeline's
//! UTF-8 gate; the pipeline itself classifies and counts such records.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let _ = sift::parsers::parse_auto(&s, "fuzz.log", 1);
    let _ = sift::parsers::parse_json_line(&s, "fuzz.log", 1);
    let _ = sift::parsers::parse_logfmt_line(&s, "fuzz.log", 1);
    let _ = sift::parsers::parse_plain_line(&s, "fuzz.log", 1);
    let _ = sift::timestamp::parse_timestamp(&s);
});
