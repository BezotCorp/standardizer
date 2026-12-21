#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

cd "$ROOT"

if ! command -v standardizer-prepare-test-repository >/dev/null 2>&1; then
  printf 'Required tool not found: standardizer-prepare-test-repository\n' >&2
  exit 1
fi

while IFS= read -r variable; do
  unset "$variable"
done < <(compgen -e GIT_ || true)

temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

touch "$temporary/gitconfig"

export GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL="$temporary/gitconfig"
export LC_ALL=C

cargo test --locked --no-fail-fast "$@"
