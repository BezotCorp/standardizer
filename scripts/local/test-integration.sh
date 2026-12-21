#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

for tool in git cargo rustc curl tar; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        printf 'Missing required tool: %s\n' "$tool" >&2
        exit 1
    fi
done

if command -v sha256sum >/dev/null 2>&1; then
    sha256() {
        sha256sum "$1" | cut -d ' ' -f 1
    }
elif command -v shasum >/dev/null 2>&1; then
    sha256() {
        shasum -a 256 "$1" | cut -d ' ' -f 1
    }
else
    printf 'Missing SHA-256 verification tool\n' >&2
    exit 1
fi

preparer="standardizer-prepare-test-repository"
repository="BezotCorp/$preparer"

target=$(rustc -vV | sed -n 's/^host: //p')

if [[ -z "$target" ]]; then
    printf 'Cannot determine Rust host target\n' >&2
    exit 1
fi

executable="$preparer"

if [[ "$target" == *windows* ]]; then
    executable="$executable.exe"
fi

if ! command -v "$preparer" >/dev/null 2>&1; then
    printf 'Missing required executable: %s\n' "$preparer" >&2
    exit 1
fi

installed=$(command -v "$preparer")

release=$(curl --fail --silent --show-error --location \
    --output /dev/null \
    --write-out '%{url_effective}' \
    "https://github.com/$repository/releases/latest")

tag=${release##*/}
version=${tag#v}

if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    printf 'Cannot determine latest preparer version\n' >&2
    exit 1
fi

temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

verified=false
cargo_binary="${CARGO_HOME:-$HOME/.cargo}/bin/$executable"

if [[ -f "$cargo_binary" && "$installed" -ef "$cargo_binary" ]]; then
    packages=$(cargo install --list)

    if grep -Fxq "$preparer v$version:" <<< "$packages"; then
        verified=true
    fi
fi

if [[ "$verified" == false ]]; then
    asset="$preparer-$target.tar.gz"
    url="https://github.com/$repository/releases/download/$tag/$asset"

    curl --fail --silent --show-error --location \
        "$url" -o "$temporary/archive.tar.gz"

    tar -xzf "$temporary/archive.tar.gz" -C "$temporary"

    reference=$(find "$temporary" -type f -name "$executable" -print -quit)

    if [[ -z "$reference" ]]; then
        printf 'Missing executable in release archive\n' >&2
        exit 1
    fi

    if [[ "$(sha256 "$installed")" == "$(sha256 "$reference")" ]]; then
        verified=true
    fi
fi

if [[ "$verified" == false ]]; then
    printf 'Installed preparer does not match release %s\n' "$version" >&2
    printf 'Latest release: %s\n' "$release" >&2
    exit 1
fi

printf 'Verified preparer: %s %s\n' "$preparer" "$version"

while IFS= read -r variable; do
    unset "$variable"
done < <(compgen -e GIT_ || true)

touch "$temporary/gitconfig"

export GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL="$temporary/gitconfig"
export LC_ALL=C

cargo test --locked --no-fail-fast "$@"
