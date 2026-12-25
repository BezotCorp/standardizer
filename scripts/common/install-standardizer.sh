#!/usr/bin/env bash

standardizer_release() {
  local url="https://api.github.com/repos/BezotCorp/standardizer/releases/latest"
  local -a arguments=(
    --fail
    --silent
    --show-error
    --location
    --retry 3
    --header "Accept: application/vnd.github+json"
  )

  if [ -n "${GH_TOKEN:-}" ]; then
    arguments+=(--header "Authorization: Bearer $GH_TOKEN")
  fi

  curl "${arguments[@]}" "$url"
}

standardizer_target() {
  case "$1/$2" in
    Linux/X64) printf '%s\n' "x86_64-unknown-linux-gnu" ;;
    Linux/ARM64) printf '%s\n' "aarch64-unknown-linux-gnu" ;;
    Windows/X64) printf '%s\n' "x86_64-pc-windows-msvc" ;;
    Windows/ARM64) printf '%s\n' "aarch64-pc-windows-msvc" ;;
    macOS/X64) printf '%s\n' "x86_64-apple-darwin" ;;
    macOS/ARM64) printf '%s\n' "aarch64-apple-darwin" ;;
    *)
      printf 'Unsupported platform: %s/%s\n' "$1" "$2" >&2
      return 1
      ;;
  esac
}

standardizer_asset() {
  local release="$1"
  local target="$2"

  jq -ce --arg name "standardizer-$target.tar.gz" '
    [.assets[] | select(.name == $name)]
    | if length <= 1 then . else error("Duplicate release assets") end
  ' <<< "$release"
}

standardizer_version_matches() {
  local executable="$1"
  local expected="$2"
  local output

  output=$("$executable" --version) || return 1

  [ "$output" = "standardizer ${expected#v}" ]
}

standardizer_install_asset() (
  set -euo pipefail

  local asset="$1"
  local destination="$2"
  local executable="$3"
  local version="$4"

  local digest url directory checksum staged

  digest=$(jq -er '
    .[0].digest
    | select(type == "string")
    | select(test("^sha256:[0-9a-f]{64}$"))
  ' <<< "$asset")

  url=$(jq -er '.[0].browser_download_url' <<< "$asset")

  case "$url" in
    https://github.com/BezotCorp/standardizer/releases/download/*) ;;
    *)
      printf 'Unexpected release asset URL.\n' >&2
      exit 1
      ;;
  esac

  directory=$(mktemp -d)
  staged=""

  trap '
    rm -rf "$directory"
    if [ -n "$staged" ]; then
      rm -f "$staged"
    fi
  ' EXIT

  curl --fail --silent --show-error --location --retry 3 \
    "$url" \
    --output "$directory/standardizer.tar.gz"

  if command -v sha256sum >/dev/null 2>&1; then
    checksum=$(sha256sum "$directory/standardizer.tar.gz")
  elif command -v shasum >/dev/null 2>&1; then
    checksum=$(shasum -a 256 "$directory/standardizer.tar.gz")
  else
    printf 'No SHA-256 verification tool available.\n' >&2
    exit 1
  fi

  if [ "${checksum%% *}" != "${digest#sha256:}" ]; then
    printf 'Standardizer archive checksum mismatch.\n' >&2
    exit 1
  fi

  tar -xzf "$directory/standardizer.tar.gz" \
    -C "$directory" "./$executable"

  chmod +x "$directory/$executable"

  if ! standardizer_version_matches "$directory/$executable" "$version"; then
    printf 'Unexpected Standardizer binary version.\n' >&2
    exit 1
  fi

  mkdir -p "$destination"

  staged=$(mktemp "$destination/.standardizer.XXXXXXXX")

  cp "$directory/$executable" "$staged"
  chmod +x "$staged"

  mv -f "$staged" "$destination/$executable"

  staged=""

  "$destination/$executable" --version
)
