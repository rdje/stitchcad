#!/usr/bin/env bash
# Use the staged ignore policy and the whole index, including forced additions.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if [ "${1:-}" = "--self-test" ] && [ "$#" -eq 1 ]; then
  if ! python3 -I -B scripts/local_environment.py --verify >/dev/null 2>&1; then
    exec python3 -I -B scripts/local_environment.py -- bash scripts/check_artifact_index.sh --self-test
  fi
  scratch="$(mktemp -d "$TMPDIR/artifact-index.XXXXXX")"
  trap 'rm -rf -- "$scratch"' EXIT
  cp "$(git rev-parse --git-path index)" "$scratch/index"
  export GIT_INDEX_FILE="$scratch/index"
  output="target/generated-index-control-${scratch##*.}.log"
  source_blob="$(git rev-parse :README.md)"
  bash scripts/check_artifact_index.sh
  git update-index --add --cacheinfo "100644,$source_blob,$output"
  if finding="$(bash scripts/check_artifact_index.sh 2>&1)"; then
    echo "artifact index self-test: forced entry escaped" >&2
    exit 1
  fi
  if ! grep -Fxq "artifact index: remove generated or ignored path '$output'" <<< "$finding"; then
    printf '%s\n' "$finding" >&2
    exit 1
  fi
  echo "artifact index self-test: clean index passed and forced entry refused"
  exit 0
fi
if [ "$#" -ne 0 ]; then
  echo "usage: scripts/check_artifact_index.sh [--self-test]" >&2
  exit 2
fi

exec python3 -I -B - <<'PY'
import os
import subprocess
import sys

# Temporary transition. Existing bytes at these paths stay frozen until the
# owned migrations in SPINE.24 can preserve the source inputs and their readers.
LEGACY_BASE = '88a6a1cbe92a1c1546291472778eb891c7af4c22'
LEGACY_PATHS = (
    '.doctrine/history_archive',
    'conformance/goldens/canonical-two-pieces.json',
    'conformance/goldens/graded',
    'conformance/goldens/grading/digests.tsv',
    'conformance/goldens/grading/reference-skirt/base_plus_rules.rul',
    'conformance/goldens/reference-bodice',
    'conformance/goldens/reference-skirt',
    'conformance/goldens/reference-trousers',
    'conformance/printed-square/renderer-measurements.tsv',
    'docs/book/src/spec/dev-shell-skirt.png',
    'docs/history/payloads',
    'conformance/agent-gate',
    'conformance/agent-gate-history',
)


def git(*args):
    return subprocess.check_output(['git', *args])


try:
    rules = git('show', ':0:.gitignore').splitlines()
    patterns = [b'--exclude=' + rule for rule in rules if rule and not rule.startswith(b'#')]
    ignored = set(git('ls-files', '--cached', '--ignored', '-z', *patterns).split(b'\0')) - {b''}
    blocked = ignored.copy()
    if ignored:
        baseline = {}
        for entry in git('ls-tree', '-r', '-z', LEGACY_BASE, '--', *LEGACY_PATHS).split(b'\0'):
            if entry:
                metadata, path = entry.split(b'\t', 1)
                mode, kind, oid = metadata.split()
                if kind == b'blob':
                    baseline[path] = mode, oid
        for entry in git('ls-files', '--stage', '-z').split(b'\0'):
            if entry:
                metadata, path = entry.split(b'\t', 1)
                mode, oid, stage = metadata.split()
                if stage == b'0' and path in blocked and baseline.get(path) == (mode, oid):
                    blocked.remove(path)
except (OSError, ValueError, subprocess.CalledProcessError) as error:
    sys.exit(f'artifact index: unable to inspect staged inputs: {error}')

if blocked:
    for path in sorted(blocked):
        print(f'artifact index: remove generated or ignored path {os.fsdecode(path)!r}', file=sys.stderr)
    sys.exit(1)

print(f'artifact index: clean of new artifacts; {len(ignored)} frozen legacy entries')
PY
