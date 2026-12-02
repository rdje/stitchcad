#!/usr/bin/env bash
# Check that a fresh orientation map covers the task and decision sources in the index.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

map="$(knowledge-map/scripts/gen_knowledge_map.sh)"
links="$(printf '%s\n' "$map" |
  sed -nE '/^## Active task-trees$/,$s@^.*\]\((docs/(tasks|decisions)/[^()]*)\)$@\1@p' |
  LC_ALL=C sort)"
expected="$(git ls-files -- docs/tasks docs/decisions |
  awk '/^docs\/(tasks|decisions)\/[^\/]+\.md$/ && $0 !~ /\/TEMPLATE\.md$/ && $0 != "docs/decisions/INDEX.md"' |
  LC_ALL=C sort)"
if [ "$links" != "$expected" ]; then
  echo 'KNOWLEDGE-MAP: the freshly generated task and decision links differ from the index' >&2
  diff -u <(printf '%s\n' "$expected") <(printf '%s\n' "$links") >&2 || true
  exit 1
fi
