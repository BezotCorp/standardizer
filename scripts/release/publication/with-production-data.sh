#!/usr/bin/env bash
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

if [[ "$#" -eq 0 ]]; then
  printf 'Usage: with-production-data.sh <command> [arguments...]\n' >&2
  exit 2
fi

./scripts/release/publication/check-package-integrity.sh --before-generation

git ls-files --error-unmatch -- build.rs >/dev/null

./scripts/data/generate-data.sh

GENERATED_FILES=(
  "data/routing.bin"
  "data/tools.bin"
)

TRACKED_FILES="$(git ls-files -- "${GENERATED_FILES[@]}")"

if IGNORED_FILES="$(git check-ignore -- "${GENERATED_FILES[@]}")"; then
  :
else
  STATUS=$?
  if [[ "$STATUS" -ne 1 ]]; then
    exit "$STATUS"
  fi
fi

VALIDATED_FILES=()
INVALID_FILES=0

for FILE in "${GENERATED_FILES[@]}"; do
  EXISTS=false
  REGULAR=false
  NON_EMPTY=false
  TRACKED=false
  IGNORED=false
  VALID=false

  if METADATA="$(stat -c '%f %s' -- "$FILE" 2>/dev/null)"; then
    read -r FILE_MODE FILE_SIZE <<< "$METADATA"

    EXISTS=true

    if (( (16#$FILE_MODE & 0170000) == 0100000 )); then
      REGULAR=true
    fi

    if (( FILE_SIZE > 0 )); then
      NON_EMPTY=true
    fi
  fi

  if grep -Fxq -- "$FILE" <<< "$TRACKED_FILES"; then
    TRACKED=true
  fi

  if grep -Fxq -- "$FILE" <<< "$IGNORED_FILES"; then
    IGNORED=true
  fi

  if [[ "$EXISTS" == true &&
        "$REGULAR" == true &&
        "$NON_EMPTY" == true &&
        "$TRACKED" == false &&
        "$IGNORED" == true ]]; then
    VALID=true
    VALIDATED_FILES+=("$FILE")
  else
    INVALID_FILES=$((INVALID_FILES + 1))
  fi

  printf '%s: exists=%s regular=%s non_empty=%s tracked=%s ignored=%s valid=%s\n' \
    "$FILE" "$EXISTS" "$REGULAR" "$NON_EMPTY" \
    "$TRACKED" "$IGNORED" "$VALID"
done

if (( INVALID_FILES != 0 )); then
  printf 'Generated artifact validation failed: %s invalid artifact(s).\n' \
    "$INVALID_FILES" >&2
  exit 1
fi

printf 'Generated artifact validation passed: %s/%s.\n' \
  "${#VALIDATED_FILES[@]}" "${#GENERATED_FILES[@]}"

VALIDATED_GENERATED_FILES="$(printf '%s\n' "${VALIDATED_FILES[@]}")"
export VALIDATED_GENERATED_FILES

rm -- build.rs

"$@"
