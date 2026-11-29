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

rm -- build.rs

"$@"
