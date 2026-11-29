#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 2 ]; then
  echo "usage: publish-rust-crate.sh <crate-name> <owner/repository> [cargo-publish-options...]" >&2
  exit 2
fi

CRATE_NAME="$1"
REPOSITORY="$2"
shift 2
RELEASE_VERSION="${RELEASE_VERSION:?RELEASE_VERSION is required}"

DECLARED_VERSION="$(
  ./scripts/release/read-crate-version.sh "$CRATE_NAME"
)"

if [ "$DECLARED_VERSION" != "$RELEASE_VERSION" ]; then
  echo "declared version $DECLARED_VERSION differs from release version $RELEASE_VERSION" >&2
  exit 3
fi

set +e
PUBLICATION_STATE="$(
  ./scripts/release/publication/check-rust-publication.sh     "$CRATE_NAME"     "$RELEASE_VERSION"     "$REPOSITORY"
)"
PUBLICATION_STATUS=$?
set -e

if [ "$PUBLICATION_STATUS" -gt 1 ]; then
  echo "$PUBLICATION_STATE" >&2
  exit "$PUBLICATION_STATUS"
fi

CRATE_PUBLISHED="$(
  printf '%s\n' "$PUBLICATION_STATE" |
    sed -n 's/^crate_published=//p'
)"

GITHUB_RELEASE_PUBLISHED="$(
  printf '%s\n' "$PUBLICATION_STATE" |
    sed -n 's/^github_release_published=//p'
)"

case "$CRATE_PUBLISHED:$GITHUB_RELEASE_PUBLISHED" in
true:true | true:false | false:true | false:false) ;;
*)
  echo "invalid publication state: $PUBLICATION_STATE" >&2
  exit 3
  ;;
esac

if [ "$CRATE_PUBLISHED" = false ]; then
  echo "Publishing $CRATE_NAME $RELEASE_VERSION to crates.io..."

  ./scripts/release/publication/with-production-data.sh bash -euo pipefail -c '
    ./scripts/release/publication/check-package-integrity.sh
    cargo publish --package "$@"
  ' bash "$CRATE_NAME" --locked "$@"
else
  echo "$CRATE_NAME $RELEASE_VERSION is already published on crates.io."
fi

if [ "$GITHUB_RELEASE_PUBLISHED" = false ]; then
  if git ls-remote     --exit-code     --tags     origin     "refs/tags/$RELEASE_VERSION"     >/dev/null 2>&1; then
    echo "Tag $RELEASE_VERSION already exists."
  else
    git tag "$RELEASE_VERSION" origin/main
    git push origin "refs/tags/$RELEASE_VERSION"
  fi

  RELEASE_ASSETS=()

  if [ -n "${RELEASE_ASSETS_DIR:-}" ] &&
    [ -d "$RELEASE_ASSETS_DIR" ]; then
    for ASSET in "$RELEASE_ASSETS_DIR"/*.tar.gz; do
      [ -e "$ASSET" ] && RELEASE_ASSETS+=("$ASSET")
    done
  fi

  RELEASE_NOTES="$(
    ./scripts/release/publication/read-changelog-release.sh       CHANGELOG.md       "$RELEASE_VERSION" ||
      printf 'Release %s\n' "$RELEASE_VERSION"
  )"

  printf '%s\n' "$RELEASE_NOTES" |
    gh release create "$RELEASE_VERSION"       --repo "$REPOSITORY"       --title "$RELEASE_VERSION"       --notes-file -       "${RELEASE_ASSETS[@]}"
else
  echo "GitHub release $RELEASE_VERSION already exists."
fi
