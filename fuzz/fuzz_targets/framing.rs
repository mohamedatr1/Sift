//! Fuzz target: streaming record framing (RecordReader) over arbitrary
//! bytes with attacker-chosen multiline/max-record settings. Must never
//! panic, never accumulate beyond the record cap, and never report
//! consuming more bytes than the input contains.
#![no_main]

use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

fuzz_target!(|data: &[u8]| {
    let multiline = data.first().is_some_and(|b| b & 1 == 1);
    let max_rec = 64 + (data.get(1).copied().unwrap_or(0) as usize) * 4;
    let mut rr = sift::pipeline::RecordReader::new(Cursor::new(data), 4096, max_rec, multiline);
    let mut count = 0usize;
    loop {
        match rr.next_logical() {
            Ok(Some(rec)) => {
                count += 1;
                if !rec.too_long {
                    if rec.invalid_utf8 {
                        // Lossy UTF-8 conversion expands each invalid byte
                        // to the 3-byte U+FFFD: raw-byte cap still bounds
                        // the result (<= 3x). Such records are classified
                        // malformed and never parsed (found by fuzzing).
                        debug_assert!(rec.text.len() <= 3 * max_rec);
                    } else {
                        debug_assert!(rec.text.len() <= max_rec);
                    }
                }
                if count > 100_000 {
                    break;
                }
            }
            Ok(None) => break,
            Err(_) => break, // controlled read errors are acceptable
        }
    }
    debug_assert!(rr.bytes_read() <= data.len() as u64);
});
