#!/usr/bin/env bash
set -euo pipefail

case "$GITHUB_EVENT_NAME" in
  pull_request) range="$PR_BASE...$PR_HEAD" ;;
  push)
    if ! git cat-file -e "$PUSH_BASE^{commit}" 2>/dev/null; then
      echo bundles=true
      exit 0
    fi
    range="$PUSH_BASE..$GITHUB_SHA"
    ;;
  *) echo bundles=true; exit 0 ;;
esac

files=$(mktemp)
trap 'rm -f "$files"' EXIT
git diff --no-renames --name-only -z "$range" > "$files"

while IFS= read -r -d '' file; do
  case "$file" in
    docs/desktop.md) ;;
    docs/qa/*.md) continue ;;
    docs/qa/*) ;;
    .github/workflows/*.yml|scripts/desktop/bundle-changes.sh|scripts/desktop/*.test.mjs) continue ;;
    docs/*|README.md|AGENTS.md|CODE_OF_CONDUCT*.md|.agents/*) continue ;;
  esac
  echo bundles=true
  exit 0
done < "$files"

echo bundles=false
