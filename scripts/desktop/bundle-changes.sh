#!/usr/bin/env bash
# Decides what the changes need: the Rust checks (rust), and packages with those checks on more platforms (bundles).
set -euo pipefail

report() {
  printf 'bundles=%s\nrust=%s\n' "$1" "$2"
  exit 0
}

bundles=true
case "$GITHUB_EVENT_NAME" in
  pull_request)
    # Only releases and hotfixes target main. Everything else gets its packages from the next Dev build.
    if [[ "$PR_BASE_REF" != main ]]; then
      bundles=false
    fi
    range="$PR_BASE...$PR_HEAD"
    ;;
  push)
    # Superseded pushes are never built, and a published Dev build can lack its macOS package.
    # The Sparkle feed names the last complete one.
    last_build=develop-$(git show origin/desktop-feed-develop:build.txt) || report true true
    git rev-parse --quiet --verify "$last_build^{commit}" > /dev/null || report true true
    range="$last_build..$GITHUB_SHA"
    ;;
  *) report true true ;;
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
  report "$bundles" true
done < "$files"

report false false
