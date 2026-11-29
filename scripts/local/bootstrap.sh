#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

cd "$ROOT"

for TOOL in git cargo rustc bash; do
  if ! command -v "$TOOL" >/dev/null 2>&1; then
    printf 'Required tool not found: %s\n' "$TOOL" >&2
    exit 1
  fi
done

if ! command -v standardizer >/dev/null 2>&1; then
  cargo install standardizer --locked
fi

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"

if ! command -v standardizer >/dev/null 2>&1; then
  printf 'Standardizer is not available in PATH.\n' >&2
  exit 1
fi

if ! rustfmt --version >/dev/null 2>&1; then
  if standardizer tools --help 2>&1 | grep -q 'rustfmt'; then
    standardizer tools install rustfmt
  elif command -v rustup >/dev/null 2>&1; then
    rustup component add rustfmt
  else
    printf 'Required tool not found: rustfmt\\n' >&2
    exit 1
  fi
fi

rustfmt --version >/dev/null

./scripts/tests/test-integration.sh --prepare
./.githooks/install

printf 'Development environment ready.\n'
