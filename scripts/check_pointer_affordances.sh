#!/usr/bin/env bash
set -euo pipefail

# Guardrail: Ensure clickable Yew HTML elements have a pointer affordance.
# Heuristic: Any line with `onclick` (in component .rs) must have either:
#  - a class containing `cursor-pointer` OR `btn` (buttons already define cursor) OR whitelist comment.
# Whitelist comment: // pointer-ok: implicit

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
FAILURES=()

while IFS= read -r -d '' file; do
  while IFS= read -r line; do
    [[ "$line" =~ onclick ]] || continue
    [[ "$line" =~ pointer-ok:\ implicit ]] && continue
    if [[ "$line" =~ class= ]]; then
      if [[ "$line" =~ cursor-pointer ]] || [[ "$line" =~ "btn" ]]; then
        continue
      fi
    fi
    FAILURES+=("$file:$line")
  done <"$file"
done < <(find "$ROOT_DIR/src" -type f -name '*.rs' -print0)

if ((${#FAILURES[@]})); then
  echo "Pointer affordance violations (missing cursor-pointer or btn class):" >&2
  for v in "${FAILURES[@]}"; do
    echo "  $v" >&2
  done
  echo "Use class=\"cursor-pointer\" or // pointer-ok: implicit to whitelist." >&2
  exit 1
fi

echo "Pointer affordances: OK"