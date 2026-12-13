#!/usr/bin/env bash
# Portfolio demo: deterministic multi-service dataset +
# scan → query → correlate → incidents → redact → bundle → verify.
# All data synthetic (planted fake secrets only). See PORTFOLIO_DEMO_GUIDE.md.
set -u
cd "$(dirname "$0")/.."

if command -v sift >/dev/null 2>&1; then
  SIFT=sift
elif [ -x target/release/sift ]; then
  SIFT=./target/release/sift
elif [ -x target/release/sift.exe ]; then
  SIFT=./target/release/sift.exe
else
  echo "sift binary not found — build it first: cargo build --release" >&2
  exit 1
fi

LOGS=demo-logs
OUT=demo-out

step() {
  echo
  echo "--- $1 ---"
  local start end
  start=$(date +%s.%N)
  shift
  "$@"
  end=$(date +%s.%N)
  awk -v a="$start" -v b="$end" 'BEGIN{printf "[%.2fs]\n", b-a}'
}

echo "== Sift portfolio demo =="
echo "binary: $SIFT"

step "1. doctor" "$SIFT" doctor

step "2. generate deterministic demo dataset (examples/demo_data.rs)" bash -c "
  rm -rf $LOGS
  cargo run --quiet --release --example demo_data -- $LOGS
  ls -l $LOGS
"

step "3. scan (human summary)" "$SIFT" scan "$LOGS"

step "4. scan (JSON totals)" bash -c "
  $SIFT scan --format json $LOGS | grep -E '\"(total_records|parsed_records|malformed_records|distinct_trace_ids)\"'
"

step "5. query errors from payments" bash -c "
  $SIFT query $LOGS --level error --service payments --format jsonl --limit 3
  echo '  (first 3 of the payments errors; plain-text service parsed from [payments])'
"

step "6a. correlate structured trace demo-trace-0001 (jsonl + logfmt)" \
  "$SIFT" correlate "$LOGS" --trace-id demo-trace-0001 --context 0

step "6b. same trace mentioned in plain-text payments lines (--text)" \
  "$SIFT" query "$LOGS" --text demo-trace-0001 --format jsonl

step "7. incidents (candidate error-burst windows)" "$SIFT" incidents "$LOGS"

step "8. redact with examples/privacy.yaml (sources untouched)" bash -c "
  rm -rf $OUT
  $SIFT redact $LOGS --policy examples/privacy.yaml --output $OUT/sanitized
  if grep -rE 'hunter2-test|demo-secret-key|demo-token' $OUT/sanitized >/dev/null; then
    echo '  FAIL: planted secret survived redaction'
  else
    echo '  PASS: no planted secret in sanitized output'
  fi
"

step "9. bundle + verify" bash -c "
  $SIFT bundle $LOGS --policy examples/privacy.yaml --output $OUT/incident
  $SIFT verify-bundle $OUT/incident
  ls $OUT/incident
"

echo
echo "Demo complete. Outputs in $OUT (sanitized/ + incident/). Re-run anytime; dataset is deterministic."
