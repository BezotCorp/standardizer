#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

cd "$ROOT"

if ! command -v standardizer-prepare-test-repository >/dev/null 2>&1; then
  printf 'Required tool not found: standardizer-prepare-test-repository\n' >&2
  exit 1
fi

exec cargo test --locked --no-fail-fast "$@"
