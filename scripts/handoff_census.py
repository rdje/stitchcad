"""Check project handoff readiness with operating-system process and handle evidence."""
import argparse
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import time

LOOK_GAP_SECONDS = 3
LOOKS = 20


class Refusal(Exception):
    """A complete process census could not be established."""


class Unresolved(Refusal):
    """One descriptor had no type,usually a process dying under lsof. A later complete look decides."""


@dataclass(frozen=True)
class Process:
    pid: int
    parent: int
    elapsed: str
    command: str


def command_output(command, run):
    result = run(command, capture_output=True, text=True)
    if result.returncode != 0:
        raise Refusal(command[0] + ' unavailable (exit ' + str(result.returncode) + ')')
    if not result.stdout.strip():
        raise Refusal(command[0] + ' returned empty evidence')
    return result.stdout


def parse_processes(text):
    processes = {}
    for line in text.splitlines():
        fields = line.strip().split(None, 3)
        if (len(fields) != 4 or not fields[0].isdigit() or not fields[1].isdigit()
                or not re.fullmatch(r'[\d:-]+', fields[2]) or not fields[3]):
            raise Refusal('malformed ps evidence')
        pid, parent = map(int, fields[:2])
        if pid <= 0 or pid in processes:
            raise Refusal('duplicate/invalid ps identity')
        processes[pid] = Process(pid, parent, fields[2], fields[3])
    return processes


def parse_handles(text, root):
    """Read lsof's process/file/name fields without guessing from command names."""
    handles, cwd, seen = {}, set(), set()
    pid = fd = kind = None
    named = False
    complete = set()
    for line in text.splitlines():
        if not line:
            raise Refusal('malformed lsof evidence')
        field, value = line[0], line[1:]
        if field in ('p', 'f') and fd is not None and not named:
            raise Refusal('truncated lsof file evidence')
        if field == 'p':
            if not value.isdigit() or int(value) <= 0 or int(value) in seen:
                raise Refusal('duplicate/invalid lsof identity')
            pid, fd, kind = int(value), None, None
            seen.add(pid)
        elif field == 'f':
            if pid is None or not value:
                raise Refusal('malformed lsof file field')
            fd, kind, named = value, None, False
        elif field == 't':
            if pid is None or fd is None or kind is not None or not value:
                raise Refusal('malformed lsof type field')
            kind = value
        elif field == 'n':
            if pid is None or fd is None or named:
                raise Refusal('malformed lsof name field')
            if kind is None:
                # lsof omits unavailable fields. Its Darwin "(revoked)" marker
                # reports an ENOENT lookup, not a proved harmless descriptor.
                marker = ' (revoked)' if value == '(revoked)' else ''
                raise Unresolved('lsof type unavailable for PID %d FD %s%s; '
                              'handle identity unresolved' % (pid, fd, marker))
            if not value and kind not in ('PIPE', 'NPOLICY', 'NEXUS'):
                raise Refusal('unnamed filesystem/unknown lsof handle')
            named = True
            complete.add(pid)
            if value == root or value.startswith(root + os.sep):
                if fd == 'cwd':
                    cwd.add(pid)
                else:
                    handles.setdefault(pid, []).append((Path(value), kind))
        else:
            raise Refusal('unexpected lsof field')
    if not named or complete != seen:
        raise Refusal('truncated lsof process evidence')
    return handles, cwd, seen


def caller_ancestry(processes, caller):
    excluded = set()
    current = caller
    while current > 1:
        if current in excluded or current not in processes:
            raise Refusal('incomplete/cyclic caller ancestry')
        excluded.add(current)
        current = processes[current].parent
    if caller not in excluded:
        raise Refusal('caller missing from ps evidence')
    return excluded


def cua_launch(command, root):
    """Only the observed kernel/worker argument shapes, never a process-name exemption."""
    prefix = r'\S+/cua_node/bin/node --experimental-vm-modules \S+/'
    kernel = prefix + r'kernel\.js --session-id [A-Za-z0-9-]+ --working-dir ' + re.escape(root)
    worker = prefix + r'trusted-worker\.js ' + re.escape(root)
    return bool(re.fullmatch(kernel, command) or re.fullmatch(worker, command))


def idle_cua_pairs(processes, handles, root):
    idle = set()
    for child in processes.values():
        if not cua_launch(child.command, root):
            continue
        parent = processes.get(child.parent)
        if parent is None:
            continue
        launcher, separator, tail = parent.command.partition(' -- ')
        shape = bool(re.match(r'^\S+/codex-cli/CodexCLI\.app/Contents/MacOS/codex sandbox ', launcher))
        if (shape and separator and tail == child.command
                and 'default_permissions="node_repl"' in launcher
                and 'permissions.node_repl=' in launcher
                and not handles.get(child.pid, 0) and not handles.get(parent.pid, 0)):
            idle.update((child.pid, parent.pid))
    return idle


def reasonbraid_binding(command, action):
    executable, separator, arguments = command.partition(' mailbox listener ')
    if not separator or Path(executable).name != 'rb':
        return None
    try:
        words = shlex.split(arguments)
    except ValueError:
        return None
    if words[:1] != [action]:
        return None
    options = {}
    for index, word in enumerate(words[1:], start=1):
        key, equals, value = word.partition('=')
        if key in ('--as', '--server'):
            if not equals:
                value = words[index + 1] if index + 1 < len(words) else ''
            if key in options or not value or value.startswith('-'):
                return None
            options[key] = value
    return options


def reasonbraid_listener_directory(handles, store):
    listeners = store / 'listeners'
    if not handles or any(kind not in ('REG', 'DIR') for _, kind in handles):
        return None
    try:
        scopes = [path.relative_to(listeners).parts for path, _ in handles]
    except ValueError:
        return None
    if any(not parts or '..' in parts for parts in scopes):
        return None
    bindings = {parts[0] for parts in scopes}
    if len(bindings) == 1:
        binding = next(iter(bindings))
        if re.fullmatch(r'[0-9a-f]{64}', binding):
            return listeners / binding
    return None


def managed_reasonbraid_pair(processes, handles, root, run):
    store = Path(root) / 'target/reasonbraid/cli'
    candidates = []
    for child in processes.values():
        child_handles = handles.get(child.pid, ())
        parent = processes.get(child.parent)
        if not child_handles or parent is None:
            continue
        worker = reasonbraid_binding(child.command, 'run')
        supervisor = reasonbraid_binding(parent.command, 'supervise')
        if not worker or supervisor is None or any(
            worker.get(key) != value for key, value in supervisor.items()
        ):
            continue
        role, server = worker.get('--as'), worker.get('--server')
        parent_handles = handles.get(parent.pid, ())
        scope = reasonbraid_listener_directory([*parent_handles, *child_handles], store)
        if (scope is not None and role and server
                and (scope / 'supervisor/state.lock', 'REG') in parent_handles
                and (scope / 'state.lock', 'REG') in child_handles):
            candidates.append((parent.pid, child.pid, role, server))
    if len(candidates) != 1:
        return set()
    parent, child, role, server = candidates[0]
    try:
        result = run(
            ['rb', 'mailbox', 'listener', 'status', '--stream', '--as', role, '--server', server],
            capture_output=True, text=True, timeout=3,
            env={**os.environ, 'REASONBRAID_CLI_STATE': str(store)},
        )
        status = json.loads(result.stdout) if result.returncode == 0 else None
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return set()
    if (isinstance(status, dict) and status.get('owned') is True
            and status.get('managed') is True and status.get('stream') == 'ready'):
        return {parent, child}
    return set()


def census(root, caller, uid, idle_cua=False, run=subprocess.run, *, managed_reasonbraid=False):
    processes = parse_processes(command_output(['ps', '-Ao', 'pid=,ppid=,etime=,command='], run))
    excluded = caller_ancestry(processes, caller)
    handles, cwd, seen = parse_handles(command_output(['lsof', '-u', str(uid), '-Fpftn'], run), root)
    if caller not in seen:
        raise Refusal('caller missing from lsof evidence')
    idle = idle_cua_pairs(processes, handles, root) if idle_cua else set()
    managed = managed_reasonbraid_pair(processes, handles, root, run) if managed_reasonbraid else set()
    blocking, advisory = [], []
    for pid in sorted(set(processes) | set(handles) | cwd):
        if pid in excluded:
            continue
        if pid in managed:
            advisory.append((pid, 'attested managed ReasonBraid listener'))
            continue
        process = processes.get(pid)
        names_root = process is not None and root in process.command
        count = len(handles.get(pid, ()))
        if count > 0 or (names_root and pid not in idle):
            blocking.append((pid, count, 'repo handle' if count else 'checkout argument'))
        elif pid in cwd or pid in idle:
            advisory.append((pid, 'attested idle CUA metadata' if pid in idle else 'inherited cwd'))
    return blocking, advisory


def settled_census(root, caller, uid, idle_cua=False, run=subprocess.run, pause=time.sleep,
                   *, managed_reasonbraid=False):
    """A job stays through every look;a passing reader of the checkout does not. No name is exempted."""
    suspects = None
    for look in range(LOOKS):
        if look:
            pause(LOOK_GAP_SECONDS)
        try:
            blocking, advisory = census(root, caller, uid, idle_cua, run,
                                        managed_reasonbraid=managed_reasonbraid)
        except (Unresolved, UnicodeError):
            if look == LOOKS - 1:
                raise
            continue
        if suspects is not None:
            blocking = [item for item in blocking if item[0] in suspects]
        if not blocking or look == LOOKS - 1:
            return blocking, advisory
        suspects = {item[0] for item in blocking}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--all', action='store_true', help='list advisory PIDs')
    parser.add_argument('--idle-cua', action='store_true',
                        help='attest that no CUA call/result remains in flight; real handles still block')
    parser.add_argument('--managed-reasonbraid', action='store_true',
                        help='attest the ready checkout-local ReasonBraid listener for a session handoff')
    args = parser.parse_args()
    root = str(Path(__file__).resolve().parent.parent)
    try:
        blocking, advisory = settled_census(root, os.getpid(), os.getuid(), args.idle_cua,
                                            managed_reasonbraid=args.managed_reasonbraid)
    except (Refusal, OSError, UnicodeError) as error:
        print('handoff: REFUSED — ' + str(error), file=sys.stderr)
        return 2
    if blocking:
        print('handoff: BLOCKED — %d project process(es) still running' % len(blocking))
        for pid, count, reason in blocking:
            print('  PID %d: %s (%d repo file handles)' % (pid, reason, count))
        return 1
    print('handoff: OK — no project-owned background job is running')
    if args.all:
        for pid, reason in advisory:
            print('  advisory PID %d: %s' % (pid, reason))
    else:
        print('  advisory: %d inherited-cwd or attested process(es)' % len(advisory))
    return 0


if __name__ == '__main__':
    sys.exit(main())
