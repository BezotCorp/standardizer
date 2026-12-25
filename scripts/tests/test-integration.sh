#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

cd "$ROOT"

if command -v standardizer-prepare-test-repository >/dev/null 2>&1; then
  if ! cargo install standardizer-prepare-test-repository --locked; then
    printf 'Attention : mise à jour du préparateur impossible, utilisation de la version installée.\n' >&2
  fi
else
  cargo install standardizer-prepare-test-repository --locked
fi

if ! command -v standardizer-prepare-test-repository >/dev/null 2>&1; then
  printf 'Erreur : préparateur introuvable dans PATH.\n' >&2
  exit 1
fi

if [ "${1:-}" = "--prepare" ]; then
  exit 0
fi

cargo test --locked --no-fail-fast "$@"