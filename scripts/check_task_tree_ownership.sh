#!/usr/bin/env bash
# scripts/check_task_tree_ownership.sh — TASK-TREE-OWNERSHIP doctrine.
#
# Binding rule: no code change lands unless a task-tree leaf owns it. This check is
# a heuristic backstop, not a proof: when a commit stages source/build files, it
# requires that the SAME commit also touches a task-tree file under docs/tasks/
# (evidence the change was routed through a leaf). The real ownership is enforced by
# COMMIT.md discipline + review; this catches the obvious "code with no tree" slip.
#
# Configure production paths in .doctrine/code_paths.txt. Set SPINE_ALLOW_UNOWNED=1 to bypass for a
# deliberate tree-less doc/scaffold commit (use sparingly, and say why in the message).
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"; cd "$ROOT"

[ "${SPINE_ALLOW_UNOWNED:-0}" = "1" ] && exit 0

staged="$(git diff --cached --name-only --diff-filter=ACM)"
[ -n "$staged" ] || exit 0

default_code_re='(^|/)(crates|src|scripts)/|\.(rs|sh)$|(^|/)Makefile$'
code_re="$default_code_re"
if [ -f .doctrine/code_paths.txt ]; then
  paths="$(grep -vE '^[[:space:]]*(#|$)' .doctrine/code_paths.txt | paste -sd'|' -)"
  code_re="${paths:-$default_code_re}"
fi

if grep -Eq "$code_re" <<< "$staged" && ! grep -Eq '^docs/tasks/[^/]+\.md$' <<< "$staged"; then
  echo "TASK-TREE-OWNERSHIP: code files are staged but no docs/tasks/ leaf was updated in this commit." >&2
  echo "  Create/extend a task-tree leaf that owns this change, or set SPINE_ALLOW_UNOWNED=1 for a deliberate exception." >&2
  exit 1
fi
exit 0
