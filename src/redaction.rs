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

/// Hard cap on redaction-policy document size (bytes).
pub const MAX_POLICY_BYTES: usize = 256 * 1024;
/// Hard cap on YAML nesting depth in a policy document.
pub const MAX_POLICY_DEPTH: usize = 32;
/// Hard cap on YAML events in a policy document.
pub const MAX_POLICY_EVENTS: usize = 100_000;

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
    /// The file is read with a hard size cap (`MAX_POLICY_BYTES`);
    /// oversize policies are rejected before parsing.
    pub fn from_yaml_file(path: &Path) -> Result<Self> {
        use std::io::Read;
        let f = std::fs::File::open(path).map_err(|e| SiftError::Io {
            path: Some(path.to_path_buf()),
            source: e,
        })?;
        let mut text = String::new();
        f.take((MAX_POLICY_BYTES + 1) as u64)
            .read_to_string(&mut text)
            .map_err(|e| SiftError::Io {
                path: Some(path.to_path_buf()),
                source: e,
            })?;
        Self::from_yaml_str(&text)
    }

    /// Load a policy from a YAML string.
    ///
    /// Hardened parsing (see `policy_yaml`): size cap, nesting-depth
    /// cap, event cap, duplicate-key rejection, single-document only,
    /// no aliases, strict field/type validation (unknown fields are
    /// rejected). Policy schema is v1 (see FORMAT_SPEC.md).
    pub fn from_yaml_str(text: &str) -> Result<Self> {
        let policy = policy_yaml::parse_policy(text)?;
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

/// Strict, bounded YAML policy parsing on top of yaml-rust2 (pure Rust).
///
/// Replaces the deprecated `serde_yaml`/`unsafe-libyaml` stack.
/// Guarantees: size cap, depth cap, event cap, single document,
/// duplicate mapping keys rejected, aliases rejected, unknown fields
/// rejected, exact type checks. Errors name field paths only — never
/// policy values.
mod policy_yaml {
    use super::{
        DetectorConfig, FieldRule, MAX_POLICY_BYTES, MAX_POLICY_DEPTH, MAX_POLICY_EVENTS,
        PatternRule, RedactionPolicy,
    };
    use crate::error::{Result, SiftError};
    use std::collections::HashSet;
    use yaml_rust2::parser::{Event, EventReceiver, Parser};
    use yaml_rust2::{Yaml, YamlLoader};

    fn invalid(msg: String) -> SiftError {
        SiftError::InvalidPolicy(msg)
    }

    /// Validation pass over the event stream: caps + duplicate keys.
    #[derive(Default)]
    struct Validator {
        depth: usize,
        events: usize,
        documents: usize,
        // Stack of mapping-key sets; None frame = sequence.
        stack: Vec<Option<HashSet<String>>>,
        // Whether the innermost mapping expects a key next.
        expect_key: Vec<bool>,
        error: Option<String>,
    }

    impl Validator {
        fn fail(&mut self, msg: &str) {
            if self.error.is_none() {
                self.error = Some(msg.to_string());
            }
        }
        fn note_value_slot(&mut self) {
            // A value (scalar or collection) just occupied a slot in the
            // parent mapping: toggle its key expectation.
            if let Some(top) = self.expect_key.last_mut() {
                *top = !*top;
            }
        }
    }

    impl EventReceiver for Validator {
        fn on_event(&mut self, ev: Event) {
            if self.error.is_some() {
                return;
            }
            self.events += 1;
            if self.events > MAX_POLICY_EVENTS {
                self.fail("policy document exceeds maximum event count");
                return;
            }
            match ev {
                Event::StreamStart | Event::StreamEnd | Event::Nothing => {}
                Event::DocumentStart => {
                    self.documents += 1;
                    if self.documents > 1 {
                        self.fail("policy must contain exactly one document");
                    }
                }
                Event::DocumentEnd => {}
                Event::Scalar(value, _, _, _) => {
                    let is_key = self.stack.last().map(|f| f.is_some()).unwrap_or(false)
                        && self.expect_key.last().copied().unwrap_or(false);
                    if is_key {
                        let frame = self.stack.last_mut().expect("mapping frame");
                        if let Some(set) = frame {
                            if !set.insert(value) {
                                self.fail("duplicate key in policy mapping");
                                return;
                            }
                        }
                    }
                    self.note_value_slot();
                }
                Event::Alias(_) => {
                    self.fail("YAML aliases are not supported in redaction policies");
                }
                Event::SequenceStart(_, _) | Event::MappingStart(_, _) => {
                    self.depth += 1;
                    if self.depth > MAX_POLICY_DEPTH {
                        self.fail("policy document exceeds maximum nesting depth");
                        return;
                    }
                    self.note_value_slot();
                    if matches!(ev, Event::MappingStart(..)) {
                        self.stack.push(Some(HashSet::new()));
                        self.expect_key.push(true);
                    } else {
                        self.stack.push(None);
                        self.expect_key.push(false);
                    }
                }
                Event::SequenceEnd | Event::MappingEnd => {
                    self.stack.pop();
                    self.expect_key.pop();
                    self.depth = self.depth.saturating_sub(1);
                }
            }
        }
    }

    pub fn parse_policy(text: &str) -> Result<RedactionPolicy> {
        if text.len() > MAX_POLICY_BYTES {
            return Err(invalid(format!(
                "policy document exceeds maximum size of {MAX_POLICY_BYTES} bytes"
            )));
        }
        if text.trim().is_empty() {
            return Err(invalid("empty policy document".to_string()));
        }
        // Validation pass (also surfaces scanner errors).
        let mut validator = Validator::default();
        let mut parser = Parser::new_from_str(text);
        parser
            .load(&mut validator, false)
            .map_err(|e| invalid(format!("YAML parse error: {e}")))?;
        if let Some(msg) = validator.error {
            return Err(invalid(msg));
        }
        if validator.documents == 0 {
            return Err(invalid("empty policy document".to_string()));
        }
        // Materialize and decode strictly.
        let docs = YamlLoader::load_from_str(text)
            .map_err(|e| invalid(format!("YAML parse error: {e}")))?;
        if docs.len() != 1 {
            return Err(invalid(
                "policy must contain exactly one document".to_string(),
            ));
        }
        decode_root(&docs[0])
    }

    fn type_name(y: &Yaml) -> &'static str {
        match y {
            Yaml::Real(_) => "number",
            Yaml::Integer(_) => "integer",
            Yaml::String(_) => "string",
            Yaml::Boolean(_) => "boolean",
            Yaml::Array(_) => "sequence",
            Yaml::Hash(_) => "mapping",
            Yaml::Alias(_) => "alias",
            Yaml::Null => "null",
            Yaml::BadValue => "invalid",
        }
    }

    fn as_hash<'a>(y: &'a Yaml, ctx: &str) -> Result<&'a yaml_rust2::yaml::Hash> {
        match y {
            Yaml::Hash(h) => Ok(h),
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a mapping, found {}",
                type_name(other)
            ))),
        }
    }

    fn as_string(y: &Yaml, ctx: &str) -> Result<String> {
        match y {
            Yaml::String(s) => Ok(s.clone()),
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a string, found {}",
                type_name(other)
            ))),
        }
    }

    fn as_bool(y: &Yaml, ctx: &str) -> Result<bool> {
        match y {
            Yaml::Boolean(b) => Ok(*b),
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a boolean, found {}",
                type_name(other)
            ))),
        }
    }

    fn as_string_seq(y: &Yaml, ctx: &str) -> Result<Vec<String>> {
        match y {
            Yaml::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(as_string(item, &format!("{ctx}[{i}]"))?);
                }
                Ok(out)
            }
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a sequence, found {}",
                type_name(other)
            ))),
        }
    }

    fn get<'a>(hash: &'a yaml_rust2::yaml::Hash, key: &str) -> Option<&'a Yaml> {
        hash.get(&Yaml::String(key.to_string()))
    }

    fn reject_unknown(hash: &yaml_rust2::yaml::Hash, allowed: &[&str], ctx: &str) -> Result<()> {
        for k in hash.keys() {
            match k {
                Yaml::String(s) if allowed.contains(&s.as_str()) => {}
                Yaml::String(s) => {
                    return Err(invalid(format!("{ctx}: unknown field '{s}'")));
                }
                other => {
                    return Err(invalid(format!(
                        "{ctx}: field names must be strings, found {}",
                        type_name(other)
                    )));
                }
            }
        }
        Ok(())
    }

    fn decode_root(root: &Yaml) -> Result<RedactionPolicy> {
        let hash = as_hash(root, "policy")?;
        reject_unknown(
            hash,
            &[
                "version",
                "replacement",
                "detectors",
                "sensitive_fields",
                "field_rules",
                "patterns",
            ],
            "policy",
        )?;
        let mut policy = RedactionPolicy::default();
        if let Some(v) = get(hash, "version") {
            match v {
                Yaml::Integer(1) => policy.version = Some(1),
                Yaml::Integer(n) => {
                    return Err(invalid(format!(
                        "unsupported policy version {n} (expected 1)"
                    )));
                }
                other => {
                    return Err(invalid(format!(
                        "policy.version: expected integer 1, found {}",
                        type_name(other)
                    )));
                }
            }
        }
        if let Some(v) = get(hash, "replacement") {
            policy.replacement = Some(as_string(v, "policy.replacement")?);
        }
        if let Some(v) = get(hash, "detectors") {
            policy.detectors = decode_detectors(v)?;
        }
        if let Some(v) = get(hash, "sensitive_fields") {
            policy.sensitive_fields = as_string_seq(v, "policy.sensitive_fields")?;
        }
        if let Some(v) = get(hash, "field_rules") {
            policy.field_rules = decode_field_rules(v)?;
        }
        if let Some(v) = get(hash, "patterns") {
            policy.patterns = decode_patterns(v)?;
        }
        Ok(policy)
    }

    fn decode_detectors(y: &Yaml) -> Result<DetectorConfig> {
        let hash = as_hash(y, "policy.detectors")?;
        reject_unknown(
            hash,
            &[
                "authorization_header",
                "bearer_tokens",
                "key_assignments",
                "secret_query_params",
                "known_key_formats",
                "email_addresses",
            ],
            "policy.detectors",
        )?;
        let mut d = DetectorConfig::default();
        let set = |key: &str, slot: &mut bool| -> Result<()> {
            if let Some(v) = get(hash, key) {
                *slot = as_bool(v, &format!("policy.detectors.{key}"))?;
            }
            Ok(())
        };
        set("authorization_header", &mut d.authorization_header)?;
        set("bearer_tokens", &mut d.bearer_tokens)?;
        set("key_assignments", &mut d.key_assignments)?;
        set("secret_query_params", &mut d.secret_query_params)?;
        set("known_key_formats", &mut d.known_key_formats)?;
        set("email_addresses", &mut d.email_addresses)?;
        Ok(d)
    }

    fn as_hash_seq<'a>(y: &'a Yaml, ctx: &str) -> Result<Vec<&'a yaml_rust2::yaml::Hash>> {
        match y {
            Yaml::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(as_hash(item, &format!("{ctx}[{i}]"))?);
                }
                Ok(out)
            }
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a sequence, found {}",
                type_name(other)
            ))),
        }
    }

    fn decode_field_rules(y: &Yaml) -> Result<Vec<FieldRule>> {
        let mut out = Vec::new();
        for (i, hash) in as_hash_seq(y, "policy.field_rules")?
            .into_iter()
            .enumerate()
        {
            let ctx = format!("policy.field_rules[{i}]");
            reject_unknown(hash, &["name", "fields", "replacement"], &ctx)?;
            let fields_yaml = get(hash, "fields")
                .ok_or_else(|| invalid(format!("{ctx}: missing required field 'fields'")))?;
            out.push(FieldRule {
                name: match get(hash, "name") {
                    Some(v) => Some(as_string(v, &format!("{ctx}.name"))?),
                    None => None,
                },
                fields: as_string_seq(fields_yaml, &format!("{ctx}.fields"))?,
                replacement: match get(hash, "replacement") {
                    Some(v) => Some(as_string(v, &format!("{ctx}.replacement"))?),
                    None => None,
                },
            });
        }
        Ok(out)
    }

    fn decode_patterns(y: &Yaml) -> Result<Vec<PatternRule>> {
        let mut out = Vec::new();
        for (i, hash) in as_hash_seq(y, "policy.patterns")?.into_iter().enumerate() {
            let ctx = format!("policy.patterns[{i}]");
            reject_unknown(hash, &["name", "regex", "replacement", "fields"], &ctx)?;
            let name_yaml = get(hash, "name")
                .ok_or_else(|| invalid(format!("{ctx}: missing required field 'name'")))?;
            let regex_yaml = get(hash, "regex")
                .ok_or_else(|| invalid(format!("{ctx}: missing required field 'regex'")))?;
            out.push(PatternRule {
                name: as_string(name_yaml, &format!("{ctx}.name"))?,
                regex: as_string(regex_yaml, &format!("{ctx}.regex"))?,
                replacement: match get(hash, "replacement") {
                    Some(v) => Some(as_string(v, &format!("{ctx}.replacement"))?),
                    None => None,
                },
                fields: match get(hash, "fields") {
                    Some(v) => Some(as_string_seq(v, &format!("{ctx}.fields"))?),
                    None => None,
                },
            });
        }
        Ok(out)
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

    #[test]
    fn duplicate_keys_rejected() {
        let yaml = "replacement: \"[A]\"\nreplacement: \"[B]\"\n";
        assert!(Redactor::from_yaml_str(yaml).is_err());
        let nested = "detectors:\n  email_addresses: true\n  email_addresses: false\n";
        assert!(Redactor::from_yaml_str(nested).is_err());
    }

    #[test]
    fn unknown_fields_rejected() {
        assert!(Redactor::from_yaml_str("bogus_field: 1\n").is_err());
        assert!(Redactor::from_yaml_str("detectors:\n  bogus: true\n").is_err());
        assert!(
            Redactor::from_yaml_str("patterns:\n  - name: x\n    regex: \"a\"\n    bogus: 1\n")
                .is_err()
        );
    }

    #[test]
    fn wrong_types_rejected() {
        assert!(Redactor::from_yaml_str("replacement: [1,2]\n").is_err());
        assert!(Redactor::from_yaml_str("detectors:\n  email_addresses: \"yes\"\n").is_err());
        assert!(Redactor::from_yaml_str("sensitive_fields:\n  - 42\n").is_err());
        assert!(Redactor::from_yaml_str("version: 2\n").is_err());
        assert!(Redactor::from_yaml_str("version: \"1\"\n").is_err());
    }

    #[test]
    fn structural_limits_enforced() {
        // Empty document.
        assert!(Redactor::from_yaml_str("").is_err());
        assert!(Redactor::from_yaml_str("   \n").is_err());
        // Multiple documents.
        assert!(
            Redactor::from_yaml_str("---\nreplacement: \"[A]\"\n---\nreplacement: \"[B]\"\n")
                .is_err()
        );
        // Excessive nesting (flow mapping opened 40 times).
        let deep = format!("replacement: {}1{}", "[".repeat(40), "]".repeat(40));
        assert!(Redactor::from_yaml_str(&deep).is_err());
        // Oversize document.
        let big = format!("replacement: \"{}\"", "x".repeat(MAX_POLICY_BYTES + 1));
        assert!(Redactor::from_yaml_str(&big).is_err());
    }

    #[test]
    fn event_cap_enforced_under_size_cap() {
        // ~100k tiny flow-sequence entries: under the byte cap, over
        // the event cap — must be rejected by the event limit.
        let entries = "a,".repeat(100_001);
        let yaml = format!("sensitive_fields: [{entries}]");
        assert!(yaml.len() < MAX_POLICY_BYTES);
        assert!(Redactor::from_yaml_str(&yaml).is_err());
        // And a comfortably smaller variant still parses (201 entries).
        let entries = "a,".repeat(200);
        let yaml = format!("sensitive_fields: [{entries}]");
        assert!(Redactor::from_yaml_str(&yaml).is_ok());
    }

    #[test]
    fn aliases_rejected() {
        let yaml = "replacement: &r \"[A]\"\nsensitive_fields: [*r]\n";
        assert!(Redactor::from_yaml_str(yaml).is_err());
    }

    #[test]
    fn missing_required_fields_rejected() {
        assert!(Redactor::from_yaml_str("patterns:\n  - regex: \"a\"\n").is_err());
        assert!(Redactor::from_yaml_str("patterns:\n  - name: x\n").is_err());
        assert!(Redactor::from_yaml_str("field_rules:\n  - replacement: \"[X]\"\n").is_err());
    }
}
