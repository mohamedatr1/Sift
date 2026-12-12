//! Fuzz target: bundle manifest parsing (untrusted input boundary for
//! `verify_bundle`). Structural validation must be total: any byte
//! string yields Ok(parsed) or a clean Err, never a panic.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    if let Ok(v) = sift::export::parse_manifest(&s) {
        if let Some(files) = v.get("files").and_then(|f| f.as_array()) {
            for f in files {
                let _ = f.get("path").and_then(|x| x.as_str());
                let _ = f.get("sha256").and_then(|x| x.as_str());
                let _ = f.get("bytes").and_then(|x| x.as_u64());
            }
        }
        let _ = v.get("format_version").and_then(|x| x.as_u64());
    }
});
