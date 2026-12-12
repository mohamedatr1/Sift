//! Fuzz target: parse then filter/aggregate a single record. Exercises
//! the interaction between parser normalization, severity filtering and
//! aggregation invariants (counts always account for the record).
#![no_main]

use libfuzzer_sys::fuzz_target;
use sift::aggregate::Aggregator;
use sift::{Filter, Severity};

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let mut agg = Aggregator::new(1024, 300, 5);
    match sift::parsers::parse_auto(&s, "fuzz.log", 1) {
        Ok(ev) => {
            let f = Filter {
                min_level: Some(Severity::Error),
                ..Default::default()
            };
            let _ = f.matches(&ev);
            agg.add_event(&ev);
        }
        Err(e) => {
            agg.add_malformed("parse", "fuzz.log", 1, &e.to_string());
        }
    }
    let report = agg.finalize(10);
    debug_assert_eq!(report.total_records, 1);
});
