#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

source "$ROOT/scripts/common/install-standardizer.sh"

DIRECTORY="${CARGO_HOME:-$HOME/.cargo}/bin"

export PATH="$DIRECTORY:$PATH"

install_latest_standardizer() (
  set -euo pipefail

  local system architecture target release tag asset executable

  case "$(uname -s)" in
    Linux) system="Linux" ;;
    Darwin) system="macOS" ;;
    MINGW*|MSYS*|CYGWIN*) system="Windows" ;;
    *)
      printf 'Unsupported operating system.\n' >&2
      exit 1
      ;;
  esac

  case "$(uname -m)" in
    x86_64|amd64|AMD64) architecture="X64" ;;
    aarch64|arm64|ARM64) architecture="ARM64" ;;
    *)
      printf 'Unsupported architecture.\n' >&2
      exit 1
      ;;
  esac

  target=$(standardizer_target "$system" "$architecture")
  release=$(standardizer_release)
  tag=$(jq -er '.tag_name' <<< "$release")

  executable="standardizer"

  if [ "$system" = "Windows" ]; then
    executable="standardizer.exe"
  fi

  if command -v standardizer >/dev/null 2>&1 &&
    standardizer_version_matches standardizer "$tag"; then
    exit 0
  fi

  asset=$(standardizer_asset "$release" "$target")

  if [ "$(jq -er 'length' <<< "$asset")" -eq 0 ]; then
    printf 'No published binary for %s; installing from crates.io.\n' "$target"
    cargo install standardizer --version "=${tag#v}" --locked
    exit 0
  fi

  standardizer_install_asset "$asset" "$DIRECTORY" "$executable" "$tag"
)

# Execute independently so errexit remains active during installation,
# while allowing an existing working installation to be retained.
set +e
install_latest_standardizer
STATUS=$?
set -e

if [ "$STATUS" -ne 0 ]; then
  if command -v standardizer >/dev/null 2>&1 &&
    standardizer --version >/dev/null 2>&1; then
    printf 'Attention : mise à jour impossible, utilisation de la version installée.\n' >&2
  else
    printf 'Erreur : impossible d’installer Standardizer.\n' >&2
    exit 1
  fi
fi

standardizer --version >/dev/null
