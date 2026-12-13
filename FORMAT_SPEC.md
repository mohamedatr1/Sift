# Sift Format Specification

## 1. Supported record formats

### 1.1 JSON Lines (`.jsonl`, `.ndjson`)

One JSON **object** per line. Non-object JSON (`[1,2]`, `"str"`, `42`)
is a malformed record. Core-field aliases (first non-empty wins):

| Normalized field | Source aliases |
|---|---|
| timestamp | `timestamp`, `ts`, `time`, `@timestamp`, `datetime`, `date` |
| severity | `severity`, `level`, `lvl`, `sev`, `log_level`, `priority` |
| message | `message`, `msg`, `event`, `log`, `body` (falls back to a string `error` field) |
| service | `service`, `svc`, `app`, `application`, `service_name`, `name` |
| host | `host`, `hostname`, `host_name` |
| trace_id | `trace_id`, `traceId`, `trace.id`, `trace` |
| span_id | `span_id`, `spanId`, `span.id`, `span` |
| request_id | `request_id`, `requestId`, `request.id`, `request` |
| error_type | `error_type`, `errorType`, `error.type`, `exception`, `error_name`, or `error.type`/`error.name` when `error` is an object |

All other fields are preserved in `fields` as strings (numbers/bools
stringified, objects/arrays compact-JSON serialized), each capped at
4096 chars; truncation sets `_sift_truncated: "true"`. Duplicate keys
within one JSON object: last value wins (serde_json semantics, tested).

### 1.2 logfmt

Whitespace-separated `key=value` pairs; bare keys are `true`;
double-quoted values support `\" \\ \n \t \r`. Duplicate keys: last
wins. Keys must match `[A-Za-z0-9_.\-/ @]+`-style tokens (see parser).
Unterminated quotes and invalid keys are malformed. Alias mapping is
identical to JSONL; non-core pairs land in `fields`.

### 1.3 Plain text

Heuristic, documented, never fails structurally:

- Leading timestamp: RFC 3339-ish token, `YYYY-MM-DD HH:MM:SS[.fff]`,
  `YYYY/MM/DD HH:MM:SS`, Apache `10/Oct/2000:13:55:36 -0700`, syslog
  `Jan 15 10:30:00` (year = current UTC year), bracketed `[<ts>]`, or a
  ≥10-digit epoch integer. Bare short integers are *not* timestamps.
- Severity: first token (splitting on non-alphanumeric/underscore) in
  the first 160 chars of the message head that normalizes to a known
  level (bounded scan; tokens deeper in the line are not considered).
- Service: bracketed `[name]` immediately after the timestamp.
- Message: remainder after the timestamp prefix (whole line if none).
  Nothing else is stripped.

### 1.4 Auto-detection

Per record: trimmed leading `{` → JSONL; first token `k=v`-shaped →
logfmt; else plain. Structured-looking failures are malformed, never
reclassified. `--input-format {auto,jsonl,logfmt,plain}` overrides.

### 1.5 Severity normalization

Names (case-insensitive): `trace/verbose`, `debug`, `info/information/
notice`, `warn/warning`, `error/err/severe`, `fatal/critical/crit/
emerg`, `panic`. Numeric: syslog 0–7 (0 emerg,1 alert,2 crit,3 err,
4 warn,5 notice,6 info,7 debug) and tens-scale 10/20/30/40/50
(debug/info/warn/error/fatal). Anything else → `unknown`, which ranks
below `trace` (so `--level X` for any known X excludes unknowns).

### 1.6 Timestamps

RFC 3339 (Z or offset, fractional ok); naive `YYYY-MM-DD[T ]HH:MM:SS
[.fff]` and `YYYY/MM/DD HH:MM:SS` assumed UTC; comma-fraction variant;
bare epoch integers (sec/ms/µs/ns by magnitude: ≥18 digits ns, ≥15 µs,
≥12 ms, else seconds); Apache format; syslog month-day-time (current
UTC year). Unparseable timestamps keep their raw string and a `None`
normalized value; time-bounded filters do not match them.

### 1.7 Framing & transport

LF or CRLF. Blank lines are counted separately (`skipped_empty_lines`).
`--multiline`: lines beginning with space/tab continue the previous
record. Records over `--max-record-bytes` are `too_long` malformed.
Invalid UTF-8 records are `invalid_utf8` malformed. Gzip detected by
magic bytes regardless of extension.

## 2. Error-message normalization (top-errors & incidents)

Digit runs → `#`; alphanumeric tokens of length ≥ 8 containing a digit
and consisting only of hex digits (ids) → `#`; whitespace collapsed;
capped at 240 chars. Ordinary words are preserved.

## 3. Incident candidate windows

Error events (severity ≥ error) with timestamps are bucketed by
`window_secs` (default 300; bucket = floor(ts/window)). A *candidate
window* is a maximal run of consecutive buckets each with
≥ `incident_threshold` errors (default 5). Windows carry per-service
counts and top normalized messages. These are **statistical groupings
of error bursts — not proof of a single root cause**. Parameters are
echoed in every report for reproducibility.

## 4. Redaction policy (YAML, schema v1)

```yaml
version: 1                      # required if present; only 1 supported
replacement: "[REDACTED]"       # default replacement text
detectors:                      # all default true
  authorization_header: true
  bearer_tokens: true
  key_assignments: true
  secret_query_params: true
  known_key_formats: true       # AWS AKIA…, ghp_…, JWTs, PEM headers, sk-…
  email_addresses: true
sensitive_fields: ["ssn"]       # substring fragments ADDED to defaults
field_rules:
  - name: example
    fields: ["pin"]             # exact names, case-insensitive
    replacement: "[X]"          # optional
patterns:
  - name: cards
    regex: "\\b\\d{4}-\\d{4}\\b"
    replacement: "[CARD]"       # optional; $1..$n capture refs allowed
    fields: ["message", "note"] # optional restriction (default: all)
```

Default sensitive-field fragments (case-insensitive substring on the
field name): `password, passwd, pwd, secret, token, api_key, apikey,
api-key, authorization, credential, private_key, access_key,
client_secret, session_key, auth_key, refresh_token, access_token`.
A sensitive field's whole value is replaced. Custom patterns use the
linear-time `regex` engine with a 1 MiB compiled-size cap and an 8 KiB
source cap. Invalid YAML/regex/version is a usage error (exit 2) —
never a crash, never a silent fallback to no redaction.

**Policy parsing strictness (hardening round).** Policies are parsed
with hard resource bounds: ≤ 256 KiB document, nesting depth ≤ 32,
≤ 100 000 YAML events, exactly one document. Duplicate mapping keys
are **rejected**, YAML aliases are **rejected**, unknown fields at any
level are **rejected**, and every field's type is checked exactly.
(Previously, duplicates/unknown fields were silently tolerated by the
older YAML stack; strictness is an intentional behavior change —
see DECISIONS/0005.) Error messages name field paths only, never
policy values.

**Limits.** Pattern-based redaction cannot detect every secret or
every form of PII. Redacted output is not anonymous. See SECURITY.md.

## 5. Incident bundle layout (`sift bundle`, format_version 1)

```
<output>/
  manifest.json      versioned manifest: tool/version, inputs (basename,
                     size, counts — no paths), per-file sha256+bytes,
                     limits, events_included, redactions_applied
  summary.json       full ScanReport (same schema as `scan --format json`)
  events.jsonl       redacted error events (<= --event-limit), LogEvent schema
  incidents.json     window parameters + candidate windows
  diagnostics.json   parser diagnostics samples + per-file stats + caps
  redaction.json     replacement count (exported events), detector toggles,
                     custom pattern count
  report.html        standalone, script-free, fully escaped HTML report
  checksums.sha256   "<sha256>  <name>" lines for the six content files
```

`manifest.json` is not listed inside `checksums.sha256` (self-reference
would be circular); instead the manifest records the SHA-256 *of*
`checksums.sha256`. `sift verify-bundle <dir>` recomputes every hash
and cross-checks manifest vs. checksums file; any mismatch/missing/
unsafe entry is reported and exits non-zero. Bundles are staged in a
sibling temp directory and renamed into place only when complete;
`--force` replacement keeps a rollback copy until the new bundle is in
place. Raw source logs are never copied into a bundle.

## 6. Output schemas

- `scan --format json`: `ScanReport` — `total_records, parsed_records,
  malformed_records, invalid_utf8_records, too_long_records,
  skipped_empty_lines, bytes_read, severity_distribution,
  service_distribution, host_distribution, format_distribution,
  time_min?, time_max?, top_errors[{message,count,first_seen?,
  last_seen?,services[]}], distinct_trace_ids,
  distinct_request_ids, cardinality_overflow, incidents[{start,end,
  error_count,services,top_errors}], incident_window_secs,
  incident_threshold, files[{name,bytes,total_records,parsed_records,
  malformed_records,invalid_utf8_records,too_long_records}],
  diagnostics[{file,line_no,reason}]` (≤50, content-free).
  `service_distribution`/`host_distribution` hold at most
  `--max-cardinality` named keys; overflow folds into an `"__other__"`
  key (totals preserved, `cardinality_overflow` set). All timestamps
  serialize as RFC 3339 strings with `Z` (e.g. `2026-01-15T10:30:00Z`).
- Event JSON/JSONL: `LogEvent` — `timestamp?` (RFC 3339), `timestamp_raw?,
  severity, level_raw?, message, service?, host?, trace_id?, span_id?,
  request_id?, error_type?, fields{}, source, line_no, format,
  is_context?` (omitted when false). `source` is a basename only.
- CSV scan: `dimension,key,count` rows (severity/service/host/
  top_error). CSV events: timestamp,severity,service,host,trace_id,
  span_id,request_id,error_type,message,source,line_no,format,context.

## 7. Exit codes

`0` success · `1` runtime error · `2` usage error · `3` no inputs
found · `130` user cancellation (128+SIGINT convention).

**Graceful shutdown.** The CLI installs signal handlers
(Ctrl-C/SIGINT and, on Unix, SIGTERM). On the first signal: no new
input files are scheduled, in-flight files may continue until
`--shutdown-timeout-ms` (default 5000) after the signal, then abort.
A second signal aborts immediately. File outputs are published only
via temp-file + atomic rename after completion, so a cancelled run
never corrupts or partially replaces existing outputs and removes
its temp files; stdout results are emitted only on completion, so
a cancelled run prints nothing to stdout (one diagnostic line on
stderr) and exits 130 — partial results are never presented as a
completed scan.
