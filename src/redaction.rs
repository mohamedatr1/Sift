//! Redaction engine: built-in detectors, field rules and user patterns.
//!
//! Pattern-based redaction cannot guarantee detection of every secret or
//! every form of personal data. Redacted output must not be described as
//! universally anonymous (see SECURITY.md).
//!
//! All matching uses the `regex` crate (linear-time automata), so a
//! hostile or careless pattern cannot cause exponential backtracking.
//! Compiled-pattern size is capped at policy load.

use crate::error::{Result, SiftError};
use crate::event::LogEvent;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashSet;
use std::path::Path;

/// Default replacement text.
pub const DEFAULT_REPLACEMENT: &str = "[REDACTED]";

fn default_true() -> bool {
    true
}

/// Toggles for built-in detectors. All default to enabled.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct DetectorConfig {
    /// `Authorization: Bearer …` style headers / assignments.
    pub authorization_header: bool,
    /// `Bearer <token>` anywhere in text.
    pub bearer_tokens: bool,
    /// `password=…`, `api_key: …` style assignments in text.
    pub key_assignments: bool,
    /// Secret-looking query parameters (`?api_key=…`).
    pub secret_query_params: bool,
    /// Recognizable key formats (AWS, GitHub, Stripe-style, JWT, PEM).
    pub known_key_formats: bool,
    /// Email addresses.
    pub email_addresses: bool,
}

impl Default for DetectorConfig {
    fn default() -> Self {
        DetectorConfig {
            authorization_header: true,
            bearer_tokens: true,
            key_assignments: true,
            secret_query_params: true,
            known_key_formats: true,
            email_addresses: true,
        }
    }
}

/// A field-level rule: values of the named fields are replaced wholesale.
#[derive(Debug, Clone, Deserialize)]
pub struct FieldRule {
    /// Optional rule name (for diagnostics).
    pub name: Option<String>,
    /// Field names (case-insensitive substring match, see Redactor docs).
    pub fields: Vec<String>,
    /// Replacement for this rule (defaults to the policy replacement).
    pub replacement: Option<String>,
}

/// A user regex pattern rule.
#[derive(Debug, Clone, Deserialize)]
pub struct PatternRule {
    /// Rule name (required, used in stats).
    pub name: String,
    /// Regular expression. `$1`…`$n` in `replacement` refer to captures.
    pub regex: String,
    /// Replacement template (defaults to the policy replacement).
    pub replacement: Option<String>,
    /// Restrict to these fields only (message uses key `message`).
    /// `None` means apply to message and every field value.
    pub fields: Option<Vec<String>>,
}

/// YAML redaction policy (schema documented in FORMAT_SPEC.md).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RedactionPolicy {
    /// Schema version (currently 1).
    pub version: Option<u32>,
    /// Default replacement text.
    pub replacement: Option<String>,
    /// Built-in detector toggles.
    pub detectors: DetectorConfig,
    /// Additional sensitive field-name fragments (merged with defaults).
    pub sensitive_fields: Vec<String>,
    /// Field-level rules.
    pub field_rules: Vec<FieldRule>,
    /// Custom regex pattern rules.
    pub patterns: Vec<PatternRule>,
}

/// Default sensitive field-name fragments (substring, case-insensitive).
pub const DEFAULT_SENSITIVE_FIELDS: &[&str] = &[
    "password",
    "passwd",
    "pwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "authorization",
    "credential",
    "private_key",
    "access_key",
    "client_secret",
    "session_key",
    "auth_key",
    "refresh_token",
    "access_token",
];

struct CompiledRule {
    regex: Regex,
    template: String,
}

impl std::fmt::Debug for Redactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Redactor")
            .field("replacement", &self.replacement)
            .field("builtin_rules", &self.builtins.len())
            .field("custom_patterns", &self.patterns.len())
            .field("sensitive_fragments", &self.sensitive_fragments.len())
            .finish_non_exhaustive()
    }
}

/// Compiled redactor. Cheap to clone? No — construct once per operation and
/// share by reference (it is `Sync` via `Regex`).
pub struct Redactor {
    replacement: String,
    detectors: DetectorConfig,
    sensitive_fragments: Vec<String>,
    field_rules: Vec<(HashSet<String>, String)>,
    patterns: Vec<(String, CompiledRule, Option<HashSet<String>>)>,
    builtins: Vec<(bool, CompiledRule)>,
}

fn escape_template_literal(s: &str) -> String {
    s.replace('$', "$$")
}

fn compile(pat: &str, template: &str) -> Result<CompiledRule> {
    let re = regex::RegexBuilder::new(pat)
        .size_limit(1 << 20)
        .dfa_size_limit(1 << 20)
        .build()
        .map_err(|e| SiftError::InvalidPolicy(format!("bad regex pattern: {e}")))?;
    Ok(CompiledRule {
        regex: re,
        template: template.to_string(),
    })
}

impl Redactor {
    /// Built-in-only redactor with default settings.
    pub fn builtin() -> Result<Self> {
        Self::from_policy(&RedactionPolicy::default())
    }

    /// Build a redactor from a parsed policy.
    pub fn from_policy(policy: &RedactionPolicy) -> Result<Self> {
        if let Some(v) = policy.version {
            if v != 1 {
                return Err(SiftError::InvalidPolicy(format!(
                    "unsupported policy version {v} (expected 1)"
                )));
            }
        }
        let replacement = policy
            .replacement
            .clone()
            .unwrap_or_else(|| DEFAULT_REPLACEMENT.to_string());
        let esc = escape_template_literal(&replacement);

        // Sensitive fragments: defaults + user additions (lowercased).
        let mut frags: Vec<String> = DEFAULT_SENSITIVE_FIELDS
            .iter()
            .map(|s| s.to_string())
            .collect();
        for f in &policy.sensitive_fields {
            let f = f.trim().to_lowercase();
            if !f.is_empty() {
                frags.push(f);
            }
        }

        let mut field_rules: Vec<(HashSet<String>, String)> = Vec::new();
        for r in &policy.field_rules {
            let set: HashSet<String> = r
                .fields
                .iter()
                .map(|f| f.trim().to_lowercase())
                .filter(|f| !f.is_empty())
                .collect();
            let repl = r.replacement.clone().unwrap_or_else(|| replacement.clone());
            field_rules.push((set, repl));
        }

        let mut patterns: Vec<(String, CompiledRule, Option<HashSet<String>>)> = Vec::new();
        for p in &policy.patterns {
            if p.name.trim().is_empty() {
                return Err(SiftError::InvalidPolicy(
                    "pattern rule missing name".to_string(),
                ));
            }
            if p.regex.is_empty() || p.regex.len() > 8192 {
                return Err(SiftError::InvalidPolicy(format!(
                    "pattern '{}' has invalid length",
                    p.name
                )));
            }
            let tmpl = match &p.replacement {
                Some(r) => escape_template_literal(r),
                None => esc.clone(),
            };
            // User templates may use $1..$n capture refs; only literal text
            // is escaped above, which turns a user's intended $1 into $$1
            // (literal). To support captures, do NOT escape user templates:
            let tmpl = if p.replacement.is_some() {
                p.replacement.clone().unwrap()
            } else {
                tmpl
            };
            let compiled = compile(&p.regex, &tmpl)?;
            let only_fields = p.fields.as_ref().map(|fs| {
                fs.iter()
                    .map(|f| f.trim().to_lowercase())
                    .collect::<HashSet<String>>()
            });
            patterns.push((p.name.clone(), compiled, only_fields));
        }

        let d = &policy.detectors;
        let mut builtins: Vec<(bool, CompiledRule)> = Vec::new();
        let mk = |pat: &str, templ: String| -> Result<(bool, CompiledRule)> {
            Ok((true, compile(pat, &templ)?))
        };
        if d.authorization_header {
            builtins.push(mk(
                r#"(?i)(authorization)(\s*[:=]\s*)(?:bearer|basic|digest|token)?[ \t]*[^\s"',;}\]&)]+"#,
                format!("$1$2{esc}"),
            )?);
        }
        if d.bearer_tokens {
            builtins.push(mk(
                r"(?i)\b(bearer[ \t]+)[A-Za-z0-9._\-+/=]{8,}",
                format!("$1{esc}"),
            )?);
        }
        if d.key_assignments {
            builtins.push(mk(
                r#"(?i)\b(api[_-]?key|apikey|access[_-]?key|client[_-]?secret|secret|password|passwd|access[_-]?token|refresh[_-]?token|auth[_-]?token|session[_-]?token|token)(\s*[:=]\s*["']?)([^\s"',;}\]&)]+)"#,
                format!("$1$2{esc}"),
            )?);
        }
        if d.secret_query_params {
            builtins.push(mk(
                r#"(?i)([?&](?:api[_-]?key|apikey|access[_-]?token|auth|token|secret|password|signature|key|session_id)=)[^&\s"',;]+"#,
                format!("$1{esc}"),
            )?);
        }
        if d.known_key_formats {
            builtins.push(mk(
                r"sk-(?:ant-|proj-)?[A-Za-z0-9_\-]{16,}|AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|xox[baprs]-[A-Za-z0-9-]{10,}|eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}|-----BEGIN [A-Z ]*PRIVATE KEY-----",
                esc.clone(),
            )?);
        }
        if d.email_addresses {
            builtins.push(mk(
                r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}",
                esc.clone(),
            )?);
        }

        Ok(Redactor {
            replacement,
            detectors: policy.detectors.clone(),
            sensitive_fragments: {
                let _ = default_true;
                frags
            },
            field_rules,
            patterns,
            builtins,
        })
    }

    /// Load a policy from a YAML file and compile it.
    pub fn from_yaml_file(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).map_err(|e| SiftError::Io {
            path: Some(path.to_path_buf()),
            source: e,
        })?;
        Self::from_yaml_str(&text)
    }

    /// Load a policy from a YAML string.
    pub fn from_yaml_str(text: &str) -> Result<Self> {
        let policy: RedactionPolicy = serde_yaml::from_str(text)
            .map_err(|e| SiftError::InvalidPolicy(format!("YAML parse error: {e}")))?;
        Self::from_policy(&policy)
    }

    /// The configured default replacement.
    pub fn replacement(&self) -> &str {
        &self.replacement
    }

    /// Whether the detector config enables built-ins (for diagnostics).
    pub fn detectors(&self) -> &DetectorConfig {
        &self.detectors
    }

    /// True if a field name matches a sensitive fragment (case-insensitive
    /// substring) or an explicit field rule.
    pub fn is_sensitive_field(&self, field: &str) -> bool {
        let lower = field.to_lowercase();
        if self
            .sensitive_fragments
            .iter()
            .any(|f| lower.contains(f.as_str()))
        {
            return true;
        }
        self.field_rules.iter().any(|(set, _)| set.contains(&lower))
    }

    fn apply_rule(text: &str, rule: &CompiledRule) -> (String, usize) {
        let count = rule.regex.find_iter(text).count();
        if count == 0 {
            return (text.to_string(), 0);
        }
        let out = rule
            .regex
            .replace_all(text, rule.template.as_str())
            .into_owned();
        (out, count)
    }

    /// Redact free text. Returns (redacted, replacement_count).
    pub fn redact_text(&self, text: &str) -> (String, usize) {
        let mut count = 0usize;
        let mut cur: String = text.to_string();
        for (_, rule) in &self.builtins {
            let (next, c) = Self::apply_rule(&cur, rule);
            count += c;
            cur = next;
        }
        for (_, rule, only) in &self.patterns {
            if let Some(fields) = only {
                if !fields.contains("message") && !fields.contains("*") {
                    continue;
                }
            }
            let (next, c) = Self::apply_rule(&cur, rule);
            count += c;
            cur = next;
        }
        (cur, count)
    }

    /// Redact one field value given its field name.
    /// Returns (redacted, replacement_count, was_sensitive_field).
    pub fn redact_field(&self, field: &str, value: &str) -> (String, usize, bool) {
        // Explicit field rules first (exact name, case-insensitive).
        let lower = field.to_lowercase();
        for (set, repl) in &self.field_rules {
            if set.contains(&lower) {
                if value.is_empty() {
                    return (String::new(), 0, true);
                }
                return (repl.clone(), 1, true);
            }
        }
        if self.is_sensitive_field(field) {
            if value.is_empty() {
                return (String::new(), 0, true);
            }
            return (self.replacement.clone(), 1, true);
        }
        let (mut cur, mut count) = self.redact_text(value);
        // Custom field-restricted patterns need the field context; apply
        // those targeting this field (redact_text already handled
        // message/unrestricted). Avoid double-applying unrestricted ones:
        for (_, rule, only) in &self.patterns {
            if let Some(fields) = only {
                if fields.contains(&lower) {
                    let (next, c) = Self::apply_rule(&cur, rule);
                    count += c;
                    cur = next;
                }
            }
        }
        (cur, count, false)
    }

    /// Redact an event in place. Returns the number of replacements.
    pub fn redact_event(&self, ev: &mut LogEvent) -> usize {
        let mut count = 0usize;
        let (m, c) = self.redact_text(&ev.message);
        ev.message = m;
        count += c;
        if let Some(v) = &ev.error_type {
            let (nv, c) = self.redact_text(v);
            ev.error_type = Some(nv);
            count += c;
        }
        let keys: Vec<String> = ev.fields.keys().cloned().collect();
        for k in keys {
            let old = ev.fields.get(&k).cloned().unwrap_or_default();
            let (nv, c, _) = self.redact_field(&k, &old);
            count += c;
            ev.fields.insert(k, nv);
        }
        count
    }

    /// Redact a JSON value recursively (for structured passthrough in the
    /// `redact` command). Returns replacement count.
    pub fn redact_json(&self, v: &mut serde_json::Value) -> usize {
        let mut count = 0usize;
        match v {
            serde_json::Value::Object(map) => {
                let keys: Vec<String> = map.keys().cloned().collect();
                for k in keys {
                    if self.is_sensitive_field(&k) {
                        // Field rules may specify a different replacement.
                        let lower = k.to_lowercase();
                        let repl = self
                            .field_rules
                            .iter()
                            .find(|(set, _)| set.contains(&lower))
                            .map(|(_, r)| r.clone())
                            .unwrap_or_else(|| self.replacement.clone());
                        let old = map.get(&k).cloned().unwrap_or(serde_json::Value::Null);
                        if !matches!(old, serde_json::Value::String(ref s) if s.is_empty()) {
                            count += 1;
                        }
                        map.insert(k, serde_json::Value::String(repl));
                    } else if let Some(child) = map.get_mut(&k) {
                        count += self.redact_json(child);
                    }
                }
            }
            serde_json::Value::Array(arr) => {
                for item in arr.iter_mut() {
                    count += self.redact_json(item);
                }
            }
            serde_json::Value::String(s) => {
                let (nv, c) = self.redact_text(s);
                *s = nv;
                count += c;
            }
            _ => {}
        }
        count
    }

    /// Field names targeted by custom patterns (for diagnostics/tests).
    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_and_assignment() {
        let r = Redactor::builtin().unwrap();
        let (out, c) = r.redact_text("Authorization: Bearer abcdefgh12345678 done");
        assert!(c >= 1, "out={out}");
        assert!(!out.contains("abcdefgh12345678"));
        let (out, _) = r.redact_text("password=hunter2-test host=db");
        assert!(!out.contains("hunter2-test"), "out={out}");
        assert!(out.contains("host=db"));
    }

    #[test]
    fn query_param_and_known_formats() {
        let r = Redactor::builtin().unwrap();
        let (out, _) = r.redact_text("GET /x?api_key=sekrit123&page=2");
        assert!(!out.contains("sekrit123"));
        assert!(out.contains("page=2"));
        let (out, _) = r.redact_text("key AKIAIOSFODNN7EXAMPLE end");
        assert!(!out.contains("AKIAIOSFODNN7EXAMPLE"));
        let (out, _) = r.redact_text("mail bob@example.com now");
        assert!(!out.contains("bob@example.com"));
    }

    #[test]
    fn sensitive_field_values_replaced() {
        let r = Redactor::builtin().unwrap();
        let (v, c, sensitive) = r.redact_field("db_password", "whatever1");
        assert!(sensitive);
        assert_eq!(c, 1);
        assert_eq!(v, "[REDACTED]");
        let (_, _, sensitive) = r.redact_field("region", "eu-west-1");
        assert!(!sensitive);
    }

    #[test]
    fn json_recursive() {
        let r = Redactor::builtin().unwrap();
        let mut v: serde_json::Value =
            serde_json::from_str(r#"{"user":{"password":"pw123456","name":"amy"},"n":[1,2]}"#)
                .unwrap();
        let c = r.redact_json(&mut v);
        assert!(c >= 1);
        let s = v.to_string();
        assert!(!s.contains("pw123456"));
        assert!(s.contains("amy"));
    }

    #[test]
    fn custom_policy_yaml() {
        let yaml = r#"
version: 1
replacement: "[X]"
detectors:
  email_addresses: false
sensitive_fields: ["ssn"]
patterns:
  - name: cards
    regex: "\\b\\d{4}-\\d{4}\\b"
"#;
        let r = Redactor::from_yaml_str(yaml).unwrap();
        let (v, _, sensitive) = r.redact_field("ssn", "111-22-3333");
        assert!(sensitive);
        assert_eq!(v, "[X]");
        let (out, _) = r.redact_text("card 4111-1111 charged");
        assert!(!out.contains("4111-1111"));
        let (out, _) = r.redact_text("mail a@b.com");
        assert!(out.contains("a@b.com"), "email detector disabled: {out}");
    }

    #[test]
    fn bad_regex_rejected() {
        let yaml = "patterns:\n  - name: bad\n    regex: \"([\"\n";
        assert!(Redactor::from_yaml_str(yaml).is_err());
    }
}
