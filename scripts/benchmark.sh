#!/usr/bin/env bash
# Reproducible benchmark driver for Sift (Linux/macOS).
# Generates a deterministic dataset, times sift scan (seq vs parallel),
# sift query, and — when available — ripgrep/jq equivalents.
# Missing tools are reported as SKIPPED, never faked.
set -u
cd "$(dirname "$0")/.."

WORK_DIR="${1:-/tmp/sift-bench-data}"
RECORDS="${2:-1000000}"
FILES="${3:-4}"

cargo build --release --quiet || exit 1
cargo run --release --quiet --example generate -- "$WORK_DIR" \
  --records "$RECORDS" --files "$FILES"

BYTES=$(find "$WORK_DIR" -type f -exec stat -c%s {} \; 2>/dev/null | awk '{s+=$1} END {print s+0}')
echo "Dataset: $WORK_DIR bytes=$BYTES records=$RECORDS files=$FILES"

best_of_3() { # $1=label, rest=command
  local label="$1"; shift
  local best=0
  for _ in 1 2 3; do
    local start end
    start=$(date +%s.%N)
    "$@" >/dev/null 2>&1
    end=$(date +%s.%N)
    local dt
    dt=$(awk -v a="$start" -v b="$end" 'BEGIN{print b-a}')
    if [ "$best" = "0" ] || awk -v x="$dt" -v y="$best" 'BEGIN{exit !(x<y)}'; then best="$dt"; fi
  done
  local mbps
  mbps=$(awk -v b="$BYTES" -v t="$best" 'BEGIN{if(t>0) printf "%.1f", (b/1048576)/t; else print "0"}')
  printf '%-28s best=%7.3fs throughput=%8s MB/s\n' "$label" "$best" "$mbps"
}

SIFT=./target/release/sift
echo "--- sift (release) ---"
best_of_3 "scan seq (jobs=1)" "$SIFT" scan --jobs 1 --format json "$WORK_DIR"
best_of_3 "scan par (jobs=0)" "$SIFT" scan --jobs 0 --format json "$WORK_DIR"
best_of_3 "query level=error" "$SIFT" query --level error --format jsonl "$WORK_DIR"

echo "--- external comparisons (when available) ---"
if command -v rg >/dev/null 2>&1; then
  best_of_3 "ripgrep -c level-error" rg -c '"level":"error"' "$WORK_DIR"
else
  echo "ripgrep: SKIPPED (not installed)"
fi
if command -v jq >/dev/null 2>&1; then
  # Dedicated clean single-file JSONL dataset (no malformed lines):
  # equal work for jq and sift — emit records with level==error.
  cargo run --release --quiet --example generate -- "${WORK_DIR}-jq" \
    --records 200000 --files 1 --format jsonl --clean >/dev/null
  FIRST_JSONL=$(find "${WORK_DIR}-jq" -name '*.jsonl' | head -n1)
  best_of_3 "jq select level=error" jq -c 'select(.level=="error")' "$FIRST_JSONL"
  best_of_3 "sift query (1 file)" "$SIFT" query --level error --format jsonl "$FIRST_JSONL"
else
  echo "jq: SKIPPED (not installed)"
fi
echo "Versions: rg=$(rg --version 2>/dev/null | head -1) jq=$(jq --version 2>/dev/null)"
