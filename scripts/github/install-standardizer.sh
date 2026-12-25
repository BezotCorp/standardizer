#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

source "$ROOT/scripts/common/install-standardizer.sh"

TARGET=$(standardizer_target "$RUNNER_OS" "$RUNNER_ARCH")
RELEASE=$(standardizer_release)
TAG=$(jq -er '.tag_name' <<< "$RELEASE")
ASSET=$(standardizer_asset "$RELEASE" "$TARGET")

if [ "$(jq -er 'length' <<< "$ASSET")" -eq 0 ]; then
  echo "::notice::No published binary for $TARGET; installing from crates.io."
  cargo install standardizer --version "=${TAG#v}" --locked
  standardizer --version
  exit 0
fi

DIRECTORY="$RUNNER_TEMP/standardizer-bin"
EXECUTABLE="standardizer"

if [ "$RUNNER_OS" = "Windows" ]; then
  EXECUTABLE="standardizer.exe"
fi

standardizer_install_asset "$ASSET" "$DIRECTORY" "$EXECUTABLE" "$TAG"

if [ "$RUNNER_OS" = "Windows" ]; then
  cygpath -w "$DIRECTORY" >> "$GITHUB_PATH"
else
  printf '%s\n' "$DIRECTORY" >> "$GITHUB_PATH"
fi
