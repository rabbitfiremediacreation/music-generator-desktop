#!/usr/bin/env bash
# Decides what the changes need: packages for every platform (bundles), only the Rust checks on Linux (rust) or neither.
set -euo pipefail

report() {
  printf 'bundles=%s\nrust=%s\n' "$1" "$2"
  exit 0
}

bundles=true
rust=false
case "$GITHUB_EVENT_NAME" in
  pull_request)
    # Only releases and hotfixes target main. Everything else gets its packages from the next Dev build.
    if [[ "$PR_BASE_REF" != main ]]; then
      bundles=false
      rust=true
    fi
    range="$PR_BASE...$PR_HEAD"
    ;;
  push)
    # Superseded pushes are never built, so compare with the last published Dev build.
    last_build=$(git describe --tags --abbrev=0 --match 'develop-[0-9]*' "$GITHUB_SHA") || report true false
    range="$last_build..$GITHUB_SHA"
    ;;
  *) report true false ;;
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
    docs/*|README.md|AGENTS.md|CODE_OF_CONDUCT*.md|.agents/*|.claude/skills) continue ;;
  esac
  report "$bundles" "$rust"
done < "$files"

report false false
