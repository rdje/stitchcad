"""Conservative, repository-local artifact cleanup with a frozen plan and safety refusals."""
from pathlib import Path
import hashlib
import json
import os
import runpy
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
PROFILE_SOURCE = ROOT / 'scripts/local_environment.py'
PROFILE = runpy.run_path(str(PROFILE_SOURCE))
HANDOFF = ROOT / 'scripts/check_handoff.sh'
CORE_INPUTS = (Path(__file__), PROFILE_SOURCE, HANDOFF, ROOT / 'scripts/handoff_census.py')
TREES = ('target/doctrine_scratch', 'target/scratch', 'target/tmp',
         'target/debug/incremental', 'target/wasm32-unknown-unknown/debug/incremental',
         'docs/book/book')
AUDIT = 'target/artifact_cleanup_audit'
PROTECTED = (AUDIT, 'target/cargo-home', 'target/scaffold_backup',
             'target/debug/deps', 'target/release/deps',
             'target/trig_forward_certificate', 'target/inverse_threshold_certificate',
             'target/irrational_platform_certificate',
             'target/root_body_faults', 'target/arc_body_faults',
             'target/forward_body_faults', 'target/inverse_body_faults',
             'target/tangent_body_faults', 'target/tangent_resource_body_faults',
             'target/browser_app/managed', 'target/projects', 'target/reasonbraid')
PROOF_FAMILIES = ('history-capture-', 'history-generations-', 'history-proof-',
                  'history-review-', 'book_search_')
SUFFIXES = ('.log', '.bin', '.tmp', '.orig', '.rej')


class Refusal(Exception):
    """A selected path cannot be proved safe to remove."""


def require(condition, reason):
    if not condition:
        raise Refusal(reason)


def source_plan(*, sources=(), directories=(), output_files=(), activate=False):
    """Check read-only authority or prepare a complete producing plan before effects."""
    plan = dict(sources=(*CORE_INPUTS, *sources), directories=directories, output_files=output_files)
    try:
        PROFILE['plan_producer'](ROOT, **plan)
        if activate:
            return PROFILE['prepare_producer'](ROOT, **plan)
        return PROFILE['environment_for'](ROOT, os.environ, create=False)
    except (PROFILE['Refusal'], OSError) as error:
        raise Refusal('producer plan: ' + str(error)) from None


try:
    source_plan()
except Refusal as error:
    print('cleanup refused:', error, file=sys.stderr)
    raise SystemExit(2) from None


def git(*args):
    environment = source_plan()
    return subprocess.check_output(['git', '-C', str(ROOT), *args], env=environment)


def tracked():
    return {part.decode() for part in git('ls-files', '-z').split(b'\0') if part}


def under(path, prefix):
    return path == prefix or path.startswith(prefix + '/')


def retained_proof(name):
    """Retained workspace identities remain protected when a later capture adds a new suffix."""
    parts = Path(name).parts
    return len(parts) >= 2 and parts[0] == 'target' and any(
        parts[1].startswith(prefix) for prefix in PROOF_FAMILIES)


def saved_project_root(path):
    """Protect saved content even when the manifest is malformed or a link."""
    return path.is_relative_to(ROOT / 'target') and os.path.lexists(path / 'project.json')


def local(path):
    require(not path.is_absolute() and '..' not in path.parts and bool(path.parts), 'path locality')
    full = ROOT / path
    for parent in [full, *full.parents]:
        if parent == ROOT:
            break
        require(not parent.is_symlink(), 'symlink ancestor: ' + str(path))
        if parent.is_dir():
            require(parent.stat().st_dev == ROOT.stat().st_dev, 'foreign device: ' + str(path))
            require(not (parent / '.git').exists(), 'nested repository: ' + str(path))
    return full


def inspect(name, tracked_paths):
    """Fingerprint every selected entry; reject links, Git boundaries and tracked descendants."""
    path = local(Path(name))
    require(not retained_proof(name), 'protected proof workspace: ' + name)
    require(not any(under(name, p) for p in PROTECTED), 'protected output/store: ' + name)
    require(not any(saved_project_root(parent) for parent in path.parents), 'protected saved project: ' + name)
    require(not any(under(p, name) for p in tracked_paths), 'tracked descendant: ' + name)
    environment = source_plan()
    require(subprocess.run(['git', '-C', str(ROOT), 'check-ignore', '-q', '--', name], env=environment).returncode == 0,
            'not ignored: ' + name)
    digest = hashlib.sha256()
    files = size = 0
    entries = [path]
    while entries:
        entry = entries.pop()
        rel = entry.relative_to(ROOT).as_posix()
        require(not entry.is_symlink(), 'symlink entry: ' + rel)
        require(entry.stat().st_dev == ROOT.stat().st_dev, 'foreign device: ' + rel)
        require(entry.name != '.git', 'nested repository: ' + rel)
        require(entry.is_file() or entry.is_dir(), 'special entry: ' + rel)
        digest.update((rel + '\0').encode())
        if entry.is_dir():
            require(not saved_project_root(entry), 'protected saved project: ' + rel)
            digest.update(b'directory\0')
            entries.extend(sorted(entry.iterdir(), reverse=True))
        else:
            require(entry.stat().st_nlink == 1, 'hard-linked entry: ' + rel)
            digest.update(b'file\0')
            content = hashlib.sha256()
            file_size = 0
            with entry.open('rb') as stream:
                while True:
                    data = stream.read(1024 * 1024)
                    if not data:
                        break
                    size += len(data)
                    file_size += len(data)
                    content.update(data)
            digest.update(str(file_size).encode() + b'\0' + content.digest())
            files += 1
    return {'path': name, 'kind': 'tree' if path.is_dir() else 'file',
            'files': files, 'bytes': size, 'sha256': digest.hexdigest()}


def tracked_digest(paths):
    source_plan(sources=tuple(ROOT / name for name in paths))
    digest = hashlib.sha256()
    for name in sorted(paths):
        path = local(Path(name))
        require(path.is_file(), 'missing tracked input: ' + name)
        digest.update((name + '\0').encode())
        digest.update(path.read_bytes())
    return digest.hexdigest()


def census():
    source_plan()
    paths = tracked()
    candidates = []
    skipped = []
    for name in TREES:
        if (ROOT / name).exists() or (ROOT / name).is_symlink():
            try:
                candidates.append(inspect(name, paths))
            except Refusal as error:
                skipped.append({'path': name, 'reason': str(error)})
    # Probe/build stores and source inputs are preserved. Walk only the project's target output.
    for directory, dirs, files in os.walk(ROOT / 'target', followlinks=False):
        rel = Path(directory).relative_to(ROOT).as_posix()
        if retained_proof(rel) or any(under(rel, prefix) for prefix in (*TREES, *PROTECTED)):
            dirs[:] = []
            continue
        if saved_project_root(Path(directory)):
            skipped.append({'path': rel, 'reason': 'protected saved project'})
            dirs[:] = []
            continue
        if '.git' in dirs or '.git' in files:
            skipped.append({'path': rel, 'reason': 'nested repository'})
            dirs[:] = []
            continue
        safe_dirs = []
        for name in dirs:
            child = Path(directory) / name
            if child.is_symlink() or child.stat().st_dev != ROOT.stat().st_dev:
                skipped.append({'path': child.relative_to(ROOT).as_posix(), 'reason': 'link/device'})
            else:
                safe_dirs.append(name)
        dirs[:] = safe_dirs
        for name in files:
            if name.endswith(SUFFIXES) or name == '.DS_Store':
                item = (Path(directory) / name).relative_to(ROOT).as_posix()
                try:
                    candidates.append(inspect(item, paths))
                except Refusal as error:
                    skipped.append({'path': item, 'reason': str(error)})
    source_plan()
    return {'producer_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
            'head': git('rev-parse', 'HEAD').decode().strip(),
            'tracked_sha256': tracked_digest(paths),
            'candidates': sorted(candidates, key=lambda row: row['path']),
            'skipped': sorted(skipped, key=lambda row: row['path'])}


def record_directory(name):
    path = Path(name)
    require(len(path.parts) == 3 and path.parts[:2] == ('target', 'artifact_cleanup_audit'),
            'record must be target/artifact_cleanup_audit/<run>')
    return local(path)


def save(path, value):
    source_plan(directories=(path.parent,), output_files=(path,))
    with path.open('x') as stream:
        json.dump(value, stream, sort_keys=True, indent=2)
        stream.write('\n')


def validate_plan(plan, current):
    require(current == plan, 'plan drift: regenerate with a fresh run identity')


def audit_plan(directory, mode, *, activate=False):
    """Resolve both CLI and borrowed audit authority before reads, creation or deletion."""
    require(mode in ('plan', 'apply'), 'unknown audit mode')
    try:
        relative = PROFILE['producer_path'](ROOT, directory)
    except PROFILE['Refusal'] as error:
        raise Refusal('producer plan: ' + str(error)) from None
    directory = record_directory(relative)
    plan_input = (directory / 'plan.json',) if mode == 'apply' else ()
    outputs = (directory / ('plan.json' if mode == 'plan' else 'result.json'),)
    source_plan(sources=plan_input, directories=(directory,), output_files=outputs)
    inputs = (*plan_input, *(ROOT / name for name in tracked()))
    return source_plan(sources=inputs, directories=(directory,),
                       output_files=outputs, activate=activate)


def apply(directory, *, idle_cua=False, managed_reasonbraid=False):
    audit_plan(directory, 'apply')
    plan_path = local((directory / 'plan.json').relative_to(ROOT))
    plan = json.loads(plan_path.read_text())
    require(not (directory / 'result.json').exists(), 'run already applied')
    require(shutil.rmtree.avoids_symlink_attacks, 'runtime lacks safe directory removal')
    environment = audit_plan(directory, 'apply', activate=True)
    validate_plan(plan, census())
    audit_plan(directory, 'apply')
    subprocess.run(['bash', str(HANDOFF), *(['--idle-cua'] if idle_cua else []),
                    *(['--managed-reasonbraid'] if managed_reasonbraid else [])],
                   cwd=ROOT, env=environment, check=True)
    for row in plan['candidates']:
        # Recheck immediately before each removal as well as against the complete frozen census.
        require(inspect(row['path'], tracked()) == row, 'candidate drift: ' + row['path'])
        path = local(Path(row['path']))
        audit_plan(directory, 'apply')
        if row['kind'] == 'tree':
            shutil.rmtree(path)
        else:
            path.unlink()
    require(all(not (ROOT / row['path']).exists() and not (ROOT / row['path']).is_symlink()
                for row in plan['candidates']), 'selected residue')
    require(tracked_digest(tracked()) == plan['tracked_sha256'], 'tracked input changed')
    result = {'removed_trees': sum(row['kind'] == 'tree' for row in plan['candidates']),
              'removed_strays': sum(row['kind'] == 'file' for row in plan['candidates']),
              'removed_files': sum(row['files'] for row in plan['candidates']),
              'removed_bytes': sum(row['bytes'] for row in plan['candidates']),
              'residue': 0, 'tracked_change': False, 'skipped': plan['skipped']}
    save(directory / 'result.json', result)
    return result


def main():
    options = sys.argv[3:]
    require(len(sys.argv) >= 3 and sys.argv[1] in ('plan', 'apply')
            and (not options or (sys.argv[1] == 'apply' and len(set(options)) == len(options)
                                 and set(options) <= {'--idle-cua', '--managed-reasonbraid'})),
            'usage: cleanup.py plan|apply target/artifact_cleanup_audit/<run>'
            ' [--idle-cua] [--managed-reasonbraid] (apply only)')
    directory = record_directory(sys.argv[2])
    if sys.argv[1] == 'plan':
        audit_plan(directory, 'plan', activate=True)
        value = census()
        save(directory / 'plan.json', value)
        print('cleanup plan:', len(value['candidates']), 'candidates;', len(value['skipped']), 'skipped')
    else:
        print('cleanup result:', json.dumps(
            apply(directory, idle_cua='--idle-cua' in options,
                  managed_reasonbraid='--managed-reasonbraid' in options),
            sort_keys=True))


if __name__ == '__main__':
    try:
        main()
    except (Refusal, OSError, subprocess.CalledProcessError, ValueError) as error:
        print('cleanup refused:', error, file=sys.stderr)
        sys.exit(2)
