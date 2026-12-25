#!/usr/bin/env bash
set -euo pipefail

HEAD_BRANCH="$1"
BASE_BRANCH="$2"
TITLE="$3"
MERGE_SUBJECT="$4"
REPO="${GITHUB_REPOSITORY}"

PR_URL=$(gh pr create --repo "$REPO" \
  --base "$BASE_BRANCH" --head "$HEAD_BRANCH" \
  --title "$TITLE" \
  --body "Automated — merges automatically once required checks pass." 2>&1) ||
  PR_URL=$(gh pr view --repo "$REPO" "$HEAD_BRANCH" --json url --jq .url)

echo "PR: $PR_URL"

MERGEABLE=$(gh pr view --repo "$REPO" "$HEAD_BRANCH" --json mergeable --jq .mergeable)

if [ "$MERGEABLE" = "CONFLICTING" ]; then
  echo "::error::Merge conflict between $HEAD_BRANCH and $BASE_BRANCH — cannot auto-resolve, needs manual review."
  echo "Resolve manually: $PR_URL"
  exit 1
fi

gh pr merge --repo "$REPO" "$HEAD_BRANCH" --merge \
  --subject "$MERGE_SUBJECT" \
  --auto

while true; do
  if ! PR_STATE=$(gh pr view --repo "$REPO" "$PR_URL" \
    --json state,mergeable,autoMergeRequest); then
    echo "::warning::Unable to retrieve PR state; retrying."
    sleep 30
    continue
  fi

  STATE=$(jq -er '.state' <<< "$PR_STATE")
  MERGEABLE=$(jq -er '.mergeable' <<< "$PR_STATE")

  case "$STATE" in
    MERGED)
      echo "Merged successfully into $BASE_BRANCH."
      exit 0
      ;;
    CLOSED)
      echo "::error::PR was closed without merging."
      echo "Review here: $PR_URL"
      exit 1
      ;;
  esac

  if [ "$MERGEABLE" = "CONFLICTING" ]; then
    echo "::error::PR has merge conflicts."
    echo "Review here: $PR_URL"
    exit 1
  fi

  CHECKS_STATUS=0

  CHECKS=$(gh pr checks --repo "$REPO" "$PR_URL" \
    --required --json name,state,bucket 2>/dev/null) ||
    CHECKS_STATUS=$?

  case "$CHECKS_STATUS" in
    0|1|8)
      if jq -e 'type == "array"' <<< "$CHECKS" >/dev/null 2>&1; then
        if jq -e 'any(.[]; .bucket == "pending")' \
          <<< "$CHECKS" >/dev/null; then
          echo "Required CI checks are still running."
        elif jq -e 'any(.[]; .bucket == "fail" or .bucket == "cancel")' \
          <<< "$CHECKS" >/dev/null; then
          echo "::error::Required CI checks failed or were cancelled."
          jq -r '.[] | select(.bucket == "fail" or .bucket == "cancel") | "\(.name): \(.state)"' \
            <<< "$CHECKS"
          echo "Review here: $PR_URL"
          exit 1
        else
          echo "Waiting for GitHub to merge the PR."
        fi
      else
        echo "Waiting for required CI checks to become available."
      fi
      ;;
    *)
      echo "::warning::Unable to retrieve required CI checks; retrying."
      ;;
  esac

  sleep 30
done
