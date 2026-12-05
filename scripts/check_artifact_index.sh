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
  git update-index --force-remove -- "$output"
  published=9bbc0bffa24640a5b722f5062bc98fa187e3aa63
  glossary="docs/book/src/spec/glossary.md"
  current_blob="$(git rev-parse ":0:$glossary")"
  legacy_blob="$(git rev-parse "$published:$glossary")"
  git update-index --cacheinfo "100644,$legacy_blob,$glossary"
  if finding="$(bash scripts/check_artifact_index.sh 2>&1)" ||
     ! grep -Fxq "artifact index: generated glossary index in '$glossary'" <<< "$finding"; then
    printf '%s\n' "$finding" >&2
    exit 1
  fi
  git update-index --cacheinfo "100644,$current_blob,$glossary"
  workflow="docs/book/src/spec/command-workflows.md"
  legacy_blob="$(git rev-parse "$published:$workflow")"
  git update-index --cacheinfo "100644,$legacy_blob,$workflow"
  if finding="$(bash scripts/check_artifact_index.sh 2>&1)" ||
     ! grep -Fxq "artifact index: generated workflow table in '$workflow'" <<< "$finding"; then
    printf '%s\n' "$finding" >&2
    exit 1
  fi
  echo "artifact index self-test: clean index passed; forced output, glossary index and workflow table refused"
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


def git(*args):
    return subprocess.check_output(['git', *args])


def contains_workflow_table(content):
    headers = {
        (b'Workflow', b'Steps', b'Commands', b'Classes', b'Permissions'),
        (b'Workflow', b'Command class', b'Authority required', b'UI', b'API', b'MCP', b'Verified by', b'State parity'),
    }
    for line in content.splitlines():
        line = line.strip()
        if line.startswith(b'|') and tuple(cell.strip() for cell in line.strip(b'|').split(b'|')) in headers:
            return True
    return False


try:
    rules = git('show', ':0:.gitignore').splitlines()
    patterns = [b'--exclude=' + rule for rule in rules if rule and not rule.startswith(b'#')]
    blocked = set(git('ls-files', '--cached', '--ignored', '-z', *patterns).split(b'\0')) - {b''}
    glossary = 'docs/book/src/spec/glossary.md'
    check = subprocess.run(['bash', 'docs/tasks/artifacts/glossary/run_glossary_census.sh', '--check-index-source'],
                           input=git('show', f':0:{glossary}'), capture_output=True)
    workflow = 'docs/book/src/spec/command-workflows.md'
    embedded_workflow = contains_workflow_table(git('show', f':0:{workflow}'))
except (OSError, ValueError, subprocess.CalledProcessError) as error:
    sys.exit(f'artifact index: unable to inspect staged inputs: {error}')

for path in sorted(blocked):
    print(f'artifact index: remove generated or ignored path {os.fsdecode(path)!r}', file=sys.stderr)
if check.returncode != 0:
    print(f'artifact index: generated glossary index in {glossary!r}', file=sys.stderr)
if embedded_workflow:
    print(f'artifact index: generated workflow table in {workflow!r}', file=sys.stderr)
if blocked or check.returncode != 0 or embedded_workflow:
    sys.exit(1)

print('artifact index: no ignored paths or embedded book outputs tracked')
PY
