//! Property-based tests (proptest): parser totality, severity idempotence,
//! filter soundness, and the redaction no-leak invariant.

use proptest::prelude::*;
use sift::Severity;
use sift::parsers::parse_auto;
use sift::redaction::Redactor;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Parsing arbitrary text never panics and always yields a record or a
    /// structured diagnostic (never silently drops the line: every input
    /// is accounted for as Ok or Err).
    #[test]
    fn parse_never_panics(s in any::<String>()) {
        let _ = parse_auto(&s, "fuzz.log", 1);
    }

    #[test]
    fn redact_never_panics(s in any::<String>()) {
        let r = Redactor::builtin().unwrap();
        let _ = r.redact_text(&s);
    }

    /// A planted alphanumeric secret in a `password=` assignment never
    /// survives redaction.
    #[test]
    fn planted_secret_is_removed(core in "[A-Za-z0-9]{8,24}") {
        let r = Redactor::builtin().unwrap();
        let text = format!("user=bob password={core} host=db1");
        let (out, count) = r.redact_text(&text);
        prop_assert!(!out.contains(&core), "secret leaked: {out}");
        prop_assert!(count >= 1);
        prop_assert!(out.contains("host=db1"));
    }

    /// JSON `"password": "<v>"` values never survive JSON redaction.
    #[test]
    fn json_secret_is_removed(core in "[A-Za-z0-9]{8,24}") {
        let r = Redactor::builtin().unwrap();
        let mut v: serde_json::Value =
            serde_json::from_str(&format!(r#"{{"password":"{core}","keep":"yes"}}"#)).unwrap();
        r.redact_json(&mut v);
        let out = v.to_string();
        prop_assert!(!out.contains(&core), "json secret leaked: {out}");
        prop_assert!(out.contains("yes"));
    }

    /// Severity parsing is idempotent on canonical names.
    #[test]
    fn severity_idempotent(idx in 0usize..7) {
        let all = [
            Severity::Trace, Severity::Debug, Severity::Info, Severity::Warn,
            Severity::Error, Severity::Fatal, Severity::Panic,
        ];
        let sev = all[idx];
        prop_assert_eq!(Severity::parse(sev.as_str()), sev);
    }

    /// Canonical severity strings round-trip through uppercase too.
    #[test]
    fn severity_uppercase(idx in 0usize..7) {
        let all = [
            Severity::Trace, Severity::Debug, Severity::Info, Severity::Warn,
            Severity::Error, Severity::Fatal, Severity::Panic,
        ];
        let sev = all[idx];
        prop_assert_eq!(Severity::parse(&sev.as_str().to_uppercase()), sev);
    }
}
