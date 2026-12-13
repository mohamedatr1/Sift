#!/usr/bin/env bash
# Regenerates all_project_sift.md — the entire project (docs + codebase)
# in a single Markdown file, excluding caches, build output and temp files.
#
# Usage: bash scripts/generate-all-project.sh [output-path]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$ROOT/all_project_sift.md}"
cd "$ROOT"

# Directories never included (caches / build output / temp).
PRUNE=( -name .git -o -name target -o -name node_modules -o -name __pycache__ \
        -o -name .cache -o -name .idea -o -name .vscode -o -name tmp -o -name temp \
        -o -name demo-logs -o -name demo-out )

mapfile -t FILES < <(find . -type d \( "${PRUNE[@]}" \) -prune -o -type f -print \
  | grep -v -x "./all_project_sift.md" | LC_ALL=C sort)

{
  echo '# Sift — complete project (docs + codebase)'
  echo
  echo "Generated: $(date '+%Y-%m-%d %H:%M:%S %z') by scripts/generate-all-project.sh"
  echo "Files included: ${#FILES[@]} (caches/temp/build output excluded: .git/, target/, node_modules/, __pycache__/, .cache/, tmp/)"
  echo
  echo '## Contents'
  for f in "${FILES[@]}"; do echo "- \`${f#./}\`"; done
  echo

  for f in "${FILES[@]}"; do
    rel="${f#./}"
    echo "## $rel"
    echo
    size=$(stat -c%s "$f" 2>/dev/null || stat -f%z "$f")
    if [ "$size" -gt 2097152 ]; then
      echo "_Skipped: file exceeds 2 MB._"
      echo
      continue
    fi
    if head -c 8192 "$f" | od -An -tx1 | grep -q ' 00'; then
      echo "_Binary file omitted ($size bytes)._"
      echo
      continue
    fi
    case "$rel" in
      *.rs) lang=rust ;; *.md) lang=markdown ;; *.toml|*.lock) lang=toml ;;
      *.yml|*.yaml) lang=yaml ;; *.ps1) lang=powershell ;; *.sh) lang=bash ;;
      *.py) lang=python ;; *.json) lang=json ;; *) lang='' ;;
    esac
    # Fence longer than any backtick run inside the file.
    maxrun=$(tr -cd '`' < "$f" | awk '{print length}' | sort -rn | head -1)
    fence='```'; n=${#maxrun}
    while [ "$n" -ge 3 ]; do fence="${fence}\`"; n=$((n-1)); done
    echo "$fence$lang"
    cat "$f"
    echo "$fence"
    echo
  done
} > "$OUT"

echo "Wrote $OUT ($(stat -c%s "$OUT" 2>/dev/null || stat -f%z "$OUT") bytes, ${#FILES[@]} files)"
