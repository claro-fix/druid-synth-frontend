#!/usr/bin/env bash
set -euo pipefail

# Banned-words check for source files (code only).
# Usage: scripts/check_banned_words.sh [term1] [term2] ...
# If no terms are provided, defaults to: legacy

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

TERMS=("${@:-}")
if [ ${#TERMS[@]} -eq 0 ]; then
  TERMS=(legacy)
fi

FOUND=0
for term in "${TERMS[@]}"; do
  if grep -R -n -I -i -- "$term" src/ >/dev/null 2>&1; then
    echo "Error: banned term '$term' found under src/." >&2
    echo "Hits for '$term':" >&2
    grep -R -n -I -i -- "$term" src/ | sed 's/^/  /' >&2
    FOUND=1
  fi
done

if [ "$FOUND" -ne 0 ]; then
  exit 1
fi

echo "OK: no banned terms under src/."
