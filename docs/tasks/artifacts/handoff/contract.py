"""Independent census fixtures and in-memory actual-guard faults; no source rewrites."""
from pathlib import Path
import os
import runpy
import sys
import subprocess
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[4]
SOURCE = ROOT / 'scripts/handoff_census.py'
PROFILE_SOURCE = ROOT / 'scripts/local_environment.py'
HANDOFF = ROOT / 'scripts/check_handoff.sh'
PROBE = Path(__file__).with_name('d217_probe.py')
HELD_FILE = ROOT / 'target/handoff-real-handle.txt'
if __name__ == '__main__' and sys.argv[1:] not in ([], ['--real']):
    raise SystemExit('usage: contract.py [--real]')
if (PROFILE_SOURCE.is_symlink() or not PROFILE_SOURCE.is_file() or PROFILE_SOURCE.parent.is_symlink() or
        not PROFILE_SOURCE.parent.is_dir() or PROFILE_SOURCE.stat().st_dev != ROOT.stat().st_dev or
        PROFILE_SOURCE.parent.stat().st_dev != ROOT.stat().st_dev or (PROFILE_SOURCE.parent / '.git').exists() or
        (PROFILE_SOURCE.parent / '.git').is_symlink()):
    raise SystemExit('handoff contract: unsafe profile bootstrap')
PROFILE = runpy.run_path(str(PROFILE_SOURCE))


def source_plan():
    """Readonly fixtures validate code inputs without inspecting or activating unused stores."""
    for source in (Path(__file__), PROFILE_SOURCE, SOURCE):
        relative = PROFILE['producer_path'](ROOT, source)
        PROFILE['directory'](ROOT, Path(relative).parent.as_posix())
        PROFILE['require'](not source.is_symlink() and source.is_file() and
                           source.stat().st_dev == ROOT.stat().st_dev, 'unsafe handoff contract source')


def real_plan(*, activate=False):
    sources = (Path(__file__), PROFILE_SOURCE, SOURCE, HANDOFF, PROBE)
    arguments = dict(sources=sources, directories=(ROOT / 'target',), output_files=(HELD_FILE,))
    if activate:
        return PROFILE['prepare_producer'](ROOT, **arguments)
    PROFILE['plan_producer'](ROOT, **arguments)
    return PROFILE['environment_for'](ROOT, os.environ, create=False)


source_plan()
RAW = SOURCE.read_bytes()
R = str(ROOT / 'target/handoff fixture')
NODE = str(ROOT / 'target/runtime/cua_node/bin/node')
SANDBOX = str(ROOT / 'target/runtime/codex-cli/CodexCLI.app/Contents/MacOS/codex')
KERNEL = NODE + ' --experimental-vm-modules worker/kernel.js --session-id abc-123 --working-dir ' + R
WRAPPER = SANDBOX + ' sandbox -c default_permissions="node_repl" -c permissions.node_repl={filesystem={}} -- ' + KERNEL
BASE_PS = '90 1 01:00 harness\n100 90 00:01 census\n'
BASE_LSOF = 'p100\nf0\ntPIPE\nn\n'
CASES = []


def case(name, ps=BASE_PS, lsof=BASE_LSOF, expected=(), advisory=(), idle=False, refusal=None,
         status_ps=0, status_lsof=0, deny=None):
    CASES.append((name, ps, lsof, expected, advisory, idle, refusal, status_ps, status_lsof, deny))


def file(pid, fd='3', path=None, kind='REG'):
    return 'p%d\nf%s\nt%s\nn%s\n' % (pid, fd, kind, path or R + '/tracked.md')


case('empty work')
case('inherited cwd', ps=BASE_PS+'200 90 01:00 caffeine\n', lsof=BASE_LSOF+file(200,'cwd',R,'DIR'), advisory=(200,))
case('real handle outside cwd', ps=BASE_PS+'200 90 01:00 ordinary\n', lsof=BASE_LSOF+file(200), expected=(200,))
case('checkout argument', ps=BASE_PS+'200 90 01:00 python '+R+'\n', expected=(200,))
case('script names do not exempt handles', ps=BASE_PS+'200 90 01:00 check_handoff.sh\n', lsof=BASE_LSOF+file(200), expected=(200,))
case('caller ancestor handles excluded', lsof=BASE_LSOF+file(90))
case('new PID after ps still blocks', lsof=BASE_LSOF+file(500), expected=(500,))
case('other root prefix handle', ps=BASE_PS+'200 90 01:00 ordinary\n', lsof=BASE_LSOF+file(200,path=R+'-other/tracked.md'))
case('outside file', ps=BASE_PS+'200 90 01:00 ordinary\n', lsof=BASE_LSOF+file(200,path=str(ROOT.parent/'other/file')))
PAIR_PS = BASE_PS+'200 90 01:00 '+WRAPPER+'\n300 200 01:00 '+KERNEL+'\n'
PAIR_LSOF = BASE_LSOF+file(200,'cwd',R,'DIR')+file(300,'cwd',R,'DIR')
case('CUA needs attestation', ps=PAIR_PS,lsof=PAIR_LSOF,expected=(200,300))
case('attested idle pair', ps=PAIR_PS,lsof=PAIR_LSOF,idle=True,advisory=(200,300))
case('kernel file handle beats attestation', ps=PAIR_PS,lsof=BASE_LSOF+file(300),idle=True,expected=(200,300))
case('wrapper file handle beats attestation', ps=PAIR_PS,lsof=BASE_LSOF+file(200),idle=True,expected=(200,300))
WORKER = NODE+' --experimental-vm-modules worker/trusted-worker.js '+R
WORKER_PS = PAIR_PS.replace(KERNEL,WORKER)
case('attested worker',ps=WORKER_PS,lsof=PAIR_LSOF,idle=True,advisory=(200,300))
case('extra executable args',ps=PAIR_PS.replace(KERNEL,KERNEL+' --eval work'),lsof=PAIR_LSOF,idle=True,expected=(200,300))
case('unpaired kernel',ps=BASE_PS+'300 90 01:00 '+KERNEL+'\n',lsof=BASE_LSOF+file(300,'cwd',R,'DIR'),idle=True,expected=(300,))
case('wrong wrapper',ps=PAIR_PS.replace('codex sandbox ','codex execute '),lsof=PAIR_LSOF,idle=True,expected=(200,300))
case('different child launch',ps=PAIR_PS.replace('300 200 01:00 '+KERNEL,'300 200 01:00 '+WORKER),lsof=PAIR_LSOF,idle=True,expected=(200,300))
case('missing permissions marker',ps=PAIR_PS.replace('permissions.node_repl=','permissions.other='),lsof=PAIR_LSOF,idle=True,expected=(200,300))
case('ps denied',deny='ps',refusal='permission')
case('lsof denied',deny='lsof',refusal='permission')
case('ps nonzero despite output',status_ps=1,refusal='ps unavailable')
case('lsof nonzero despite output',status_lsof=1,refusal='lsof unavailable')
case('ps empty',ps=' ',refusal='ps returned empty')
case('lsof empty',lsof='\n',refusal='lsof returned empty')
case('ps malformed',ps=BASE_PS+'oops\n',refusal='malformed ps')
case('duplicate ps pid',ps=BASE_PS+'100 90 00:00 duplicate\n',refusal='ps identity')
case('missing caller',ps='90 1 00:00 harness\n',refusal='caller ancestry')
case('missing ancestor',ps='100 90 00:00 census\n',refusal='caller ancestry')
case('cycle ancestry',ps='90 100 00:00 harness\n100 90 00:00 census\n',refusal='caller ancestry')
case('missing lsof caller',lsof=file(200),refusal='caller missing from lsof')
case('lsof bad pid',lsof='pX\n',refusal='lsof identity')
case('duplicate lsof pid',lsof=BASE_LSOF+BASE_LSOF,refusal='lsof identity')
case('file without process',lsof='f3\ntREG\nnx\n',refusal='file field')
case('name without file',lsof='p100\nnx\n',refusal='name field')
case('missing type',lsof='p100\nf3\nnx\n',refusal='type unavailable')
case('revoked caller handle',lsof='p100\nf10\nn(revoked)\n',refusal='type unavailable')
case('revoked ancestor handle',lsof=BASE_LSOF+'p90\nf10\nn(revoked)\n',refusal='type unavailable')
case('revoked unrelated runtime',ps=BASE_PS+'200 90 00:01 codex-code-mode-host\n',
     lsof=BASE_LSOF+'p200\nf10\nn(revoked)\n',refusal='type unavailable')
case('revoked name without file',lsof='p100\nn(revoked)\n',refusal='name field')
case('duplicate name still malformed',lsof=BASE_LSOF+'n(revoked)\n',refusal='name field')
case('typed marker is no exemption',ps=BASE_PS+'200 90 00:01 ordinary '+R+'\n',
     lsof=BASE_LSOF+'p200\nf10\ntREG\nn(revoked)\n',expected=(200,))
case('unknown field',lsof=BASE_LSOF+'Zx\n',refusal='unexpected lsof')
case('truncated process',lsof=BASE_LSOF+'p200\n',refusal='truncated lsof process')
case('truncated file',lsof='p100\nf3\ntREG\n',refusal='truncated lsof process')
case('unnamed regular file',lsof='p100\nf3\ntREG\nn\n',refusal='unnamed filesystem')
case('unnamed unknown type',lsof='p100\nf3\ntFUTURE\nn\n',refusal='unnamed filesystem')
case('unnamed NPOLICY',lsof=BASE_LSOF+'f4\ntNPOLICY\nn\n')
case('unnamed NEXUS',lsof=BASE_LSOF+'f4\ntNEXUS\nn\n')


def verify_managed_reasonbraid(ns):
    store = R + '/target/reasonbraid/cli'
    binding = store + '/listeners/' + 'a' * 64
    ready = '{"owned":true,"managed":true,"stream":"ready"}'
    supervisor = '200 90 01:00 rb mailbox listener supervise --as example-role\n'
    worker = (f'300 200 01:00 {ROOT / "target/runtime/rb"} mailbox listener run '
              '--as=example-role --server=http://127.0.0.1:4310\n')
    ps = BASE_PS + supervisor + worker
    parent_files = file(200, path=binding + '/supervisor/state.lock')
    child_files = file(300, path=binding + '/state.lock')
    lsof = BASE_LSOF + parent_files + child_files
    cases = (
        ('strict', ps, lsof, ready, False, (200, 300), (), False),
        ('ready pair', ps, lsof, ready, True, (), (200, 300), True),
        ('worker with other parent', ps.replace('300 200', '300 90'),
         lsof, ready, True, (200, 300), (), False),
        ('different role', ps.replace('--as=example-role', '--as=other-role'),
         lsof, ready, True, (200, 300), (), False),
        ('same name, different command', ps.replace('listener run ', 'listener stop '),
         lsof, ready, True, (200, 300), (), False),
        ('different binding', ps,
         BASE_LSOF + parent_files + child_files.replace('a' * 64, 'b' * 64),
         ready, True, (200, 300), (), False),
        ('extra handle from another listener', ps,
         lsof + 'f4\ntREG\nn' + binding.replace('a' * 64, 'b' * 64) + '/state.lock\n',
         ready, True, (200, 300), (), False),
        ('missing ownership handle', ps, lsof.replace('/state.lock', '/state.json'),
         ready, True, (200, 300), (), False),
        ('extra project handle on supervisor', ps,
         BASE_LSOF + parent_files + 'f4\ntREG\nn' + R + '/README.md\n' + child_files,
         ready, True, (200, 300), (), False),
        ('extra project handle on worker', ps, lsof + 'f4\ntREG\nn' + R + '/README.md\n',
         ready, True, (200, 300), (), False),
        ('another live project holder', ps, lsof + file(400),
         ready, True, (400,), (200, 300), True),
        ('status offline', ps, lsof, ready.replace('ready', 'reconnecting'),
         True, (200, 300), (), True),
        ('status unmanaged', ps, lsof, ready.replace('"managed":true', '"managed":false'),
         True, (200, 300), (), True),
        ('status ownership not proved', ps, lsof, ready.replace('"owned":true', '"owned":"true"'),
         True, (200, 300), (), True),
        ('status malformed', ps, lsof, 'bad status', True, (200, 300), (), True),
        ('status timed out', ps, lsof, None, True, (200, 300), (), True),
    )
    for name, process_text, file_text, status, enabled, blocks, notes, asks_status in cases:
        commands = []

        def run(command, **kwargs):
            name = command[0]
            commands.append(name)
            if name in ('ps', 'lsof'):
                return SimpleNamespace(returncode=0, stdout=process_text if name == 'ps' else file_text)
            assert command == ['rb', 'mailbox', 'listener', 'status', '--stream',
                               '--as', 'example-role', '--server', 'http://127.0.0.1:4310']
            assert kwargs['env']['REASONBRAID_CLI_STATE'] == store and kwargs['timeout'] == 3
            if status is None:
                raise subprocess.TimeoutExpired(command, timeout=3)
            return SimpleNamespace(returncode=0, stdout=status)

        blocking, advisory = ns['census'](R, 100, 999, run=run, managed_reasonbraid=enabled)
        assert tuple(row[0] for row in blocking) == blocks, (name, blocking, blocks)
        assert tuple(row[0] for row in advisory) == notes, (name, advisory, notes)
        assert commands == (['ps', 'lsof', 'rb'] if asks_status else ['ps', 'lsof']), (name, commands)
    return len(cases)


def verify(ns):
    assert issubclass(ns['Unresolved'], ns['Refusal']), 'an unresolved look is a refusal'
    for name,ps,lsof,expected,advisory,idle,refusal,status_ps,status_lsof,deny in CASES:
        calls=[]
        def run(command, **kwargs):
            calls.append(command[0])
            assert kwargs == {'capture_output':True,'text':True}
            if command[0]==deny: raise PermissionError('permission denied')
            return SimpleNamespace(returncode=status_ps if command[0]=='ps' else status_lsof,
                                   stdout=ps if command[0]=='ps' else lsof)
        try:
            blocks,notes=ns['census'](R,100,999,idle,run)
        except (ns['Refusal'],OSError) as e:
            assert refusal and refusal in str(e),(name,'unexpected refusal',str(e))
        else:
            assert refusal is None,(name,'failed to refuse',refusal)
            assert tuple(b[0] for b in blocks)==expected,(name,'blocking',blocks,expected)
            assert tuple(n[0] for n in notes)==advisory,(name,'advisory',notes,advisory)
            assert calls==['ps','lsof'],(name,'single primary snapshots',calls)
    # Exact independently specified diagnostics: no raw handle path or arbitrary
    # producer name is repeated, and a near-match is not labelled revoked.
    for evidence, expected in [
        ('p200\nf10\nn(revoked)\n',
         'lsof type unavailable for PID 200 FD 10 (revoked); handle identity unresolved'),
        ('p300\nf4\nn'+R+'/private.txt\n',
         'lsof type unavailable for PID 300 FD 4; handle identity unresolved'),
        ('p400\nf5\nn(revoked) extra\n',
         'lsof type unavailable for PID 400 FD 5; handle identity unresolved'),
    ]:
        try:
            ns['parse_handles'](evidence,R)
        except ns['Refusal'] as error:
            assert str(error)==expected,('exact diagnostic',str(error),expected)
        else:
            raise AssertionError('unresolved metadata admitted')
    # A holder blocks only if the same PID is on every complete look;a clear look is final;a failed look is retried.
    held = BASE_LSOF + file(200)
    other = BASE_LSOF + file(201)
    both = BASE_LSOF + file(200) + file(201)
    dying = 'p100\nf3\nn' + R + '/private.txt\n'
    gap, looks_allowed = ns['LOOK_GAP_SECONDS'], ns['LOOKS']
    assert gap * (looks_allowed - 1) < 100, ('the wait must stay inside the probe command timeout', gap, looks_allowed)
    undecodable = UnicodeDecodeError('utf-8', b'x', 0, 1, 'fixture')
    for name, looks, expected, pauses in (
        ('clear first look', (BASE_LSOF,), (), 0),
        ('holder gone on the second look', (held, BASE_LSOF), (), 1),
        ('holder replaced by a new reader', (held, other), (), 1),
        ('holder leaves after several looks', (held,) * 7 + (BASE_LSOF,), (), 7),
        ('readers overlap and each leaves', (held, both, other), (), 2),
        ('holder stays through every look', (held,) * looks_allowed, (200,), looks_allowed - 1),
        ('one of two holders stays', (both,) + (held,) * (looks_allowed - 1), (200,), looks_allowed - 1),
        ('dying descriptor then clear', (dying, BASE_LSOF), (), 1),
        ('undecodable output then clear', (undecodable, BASE_LSOF), (), 1),
        ('dying descriptor among holder looks', (held, dying) + (held,) * (looks_allowed - 2), (200,), looks_allowed - 1),
        ('holder first seen on the last look still blocks', (dying,) * (looks_allowed - 1) + (held,), (200,), looks_allowed - 1),
    ):
        answers, waited = list(looks), []
        def run(command, **kwargs):
            if command[0] == 'ps':
                return SimpleNamespace(returncode=0, stdout=BASE_PS)
            answer = answers.pop(0) if answers else BASE_LSOF
            if isinstance(answer, UnicodeError):
                raise answer
            return SimpleNamespace(returncode=0, stdout=answer)
        try:
            outcome = ns['settled_census'](R, 100, 999, False, run, waited.append)
        except (ns['Refusal'], UnicodeError) as error:
            raise AssertionError((name, 'refused', str(error)))
        assert outcome, (name, 'no verdict')
        assert tuple(b[0] for b in outcome[0]) == expected, (name, 'blocking', outcome[0], expected)
        assert waited == [gap] * pauses and not answers, (name, 'looks', waited, answers)
    # A look that fails on every try refuses;no other refusal is retried.
    for name, failure, wanted in (('dying descriptor on every look', dying, ns['Unresolved']),
                                  ('undecodable on every look', undecodable, UnicodeError)):
        waited = []
        def stuck(command, **kwargs):
            if command[0] == 'ps':
                return SimpleNamespace(returncode=0, stdout=BASE_PS)
            if isinstance(failure, UnicodeError):
                raise failure
            return SimpleNamespace(returncode=0, stdout=failure)
        try:
            outcome = ns['settled_census'](R, 100, 999, False, stuck, waited.append)
        except wanted:
            assert waited == [gap] * (looks_allowed - 1), (name, 'looks', waited)
        else:
            raise AssertionError((name, 'admitted', outcome))
    looked = []
    def failing(command, **kwargs):
        looked.append(command[0])
        return SimpleNamespace(returncode=1 if len(looked) > 2 and command[0] == 'lsof' else 0,
                               stdout=BASE_PS if command[0] == 'ps' else held)
    try:
        outcome = ns['settled_census'](R, 100, 999, False, failing, lambda seconds: None)
    except ns['Refusal'] as error:
        assert 'lsof unavailable' in str(error) and looked == ['ps', 'lsof', 'ps', 'lsof'], (str(error), looked)
    else:
        raise AssertionError(('later look evidence failure admitted', outcome))


def main_is_census(ns):
    # The entry itself must use the two-look census:its body names the only census it calls.
    names = ns['main'].__code__.co_names
    assert 'settled_census' in names and 'census' not in names, ('main census', names)


source_plan()
ns=runpy.run_path(str(SOURCE));verify(ns);main_is_census(ns)
managed_cases = verify_managed_reasonbraid(ns)
FAULTS=[
 ('nonzero evidence','if result.returncode != 0:','if False:'),
 ('empty evidence','if not result.stdout.strip():','if False:'),
 ('caller handle proof','if caller not in seen:','if False:'),
 ('actual file blocking','if count > 0 or (names_root and pid not in idle):','if names_root and pid not in idle:'),
 ('root argument blocking','if count > 0 or (names_root and pid not in idle):','if count > 0:'),
 ('idle attestation','if idle_cua else set()','if True else set()'),
 ('parent handle priority','and not handles.get(parent.pid, 0)','and True'),
 ('child handle priority','and not handles.get(child.pid, 0)','and True'),
 ('wrapper identity','if (shape and separator','if (True and separator'),
 ('matching launch','and tail == child.command','and True'),
 ('permissions marker',"and 'permissions.node_repl=' in launcher",'and True'),
 ('unnamed type proof',"if not value and kind not in ('PIPE', 'NPOLICY', 'NEXUS'):",'if False:'),
 ('missing type proof','if kind is None:','if False:'),
 ('diagnostic PID','% (pid, fd, marker)','% (999, fd, marker)'),
 ('diagnostic descriptor','% (pid, fd, marker)','% (pid, "0", marker)'),
 ('exact revoked marker',"value == '(revoked)'","value.startswith('(revoked)')"),
 ('truncation proof','if not named or complete != seen:','if False:'),
 ('later look taken','        suspects = {item[0] for item in blocking}\n','        return blocking, advisory\n'),
 ('same holder on every look','blocking = [item for item in blocking if item[0] in suspects]','pass'),
 ('pause before looking','pause(LOOK_GAP_SECONDS)','pass'),
 ('clear look is final','if not blocking or look == LOOKS - 1:','if look == LOOKS - 1:'),
 ('last look gives a verdict','if not blocking or look == LOOKS - 1:','if not blocking:'),
 ('failed look retried','except (Unresolved, UnicodeError):','except ZeroDivisionError:'),
 ('undecodable look retried','except (Unresolved, UnicodeError):','except Unresolved:'),
 ('dying descriptor retried','except (Unresolved, UnicodeError):','except UnicodeError:'),
 ('only a failed look retried','except (Unresolved, UnicodeError):','except (Refusal, UnicodeError):'),
 ('failed last look refuses','            if look == LOOKS - 1:\n                raise\n            continue','            continue'),
 ('unresolved is a refusal','class Unresolved(Refusal):','class Unresolved(Exception):'),
 ('type unavailable is unresolved',"raise Unresolved('lsof type unavailable","raise Refusal('lsof type unavailable"),
 ('main takes both looks','= settled_census(root, os.getpid()','= census(root, os.getpid()'),
 ('managed opt-in','if managed_reasonbraid else set()','if True else set()'),
 ('managed parentage','parent = processes.get(child.parent)\n        if not child_handles',
  'parent = processes.get(200)\n        if not child_handles'),
 ('managed scope','if len(bindings) == 1:\n        binding = next(iter(bindings))',
  'if bindings:\n        binding = min(bindings)'),
 ('managed ready','and status.get(\'stream\') == \'ready\'','and True'),
 ('managed ownership',"status.get('owned') is True", "bool(status.get('owned'))"),
 ('managed registration',"status.get('managed') is True",'True'),
]
for name,old,new in FAULTS:
    assert RAW.decode().count(old)==1,(name,'fault target')
    altered={'__name__':'handoff_fault'}
    exec(compile(RAW.decode().replace(old,new),str(SOURCE),'exec'),altered)
    try:verify(altered);main_is_census(altered);verify_managed_reasonbraid(altered)
    except AssertionError:pass
    else:raise AssertionError('actual guard fault escaped: '+name)
source_plan()
assert SOURCE.read_bytes()==RAW
print('handoff contract: %d fixtures / %d actual assertion reds / producer unchanged'
      % (len(CASES) + managed_cases, len(FAULTS)))

def real_contract():
    environment = real_plan(activate=True)
    if sys.platform == 'darwin':
        environment = real_plan()
        subprocess.run([sys.executable, '-I', '-B', str(Path(__file__).with_name('d217_probe.py')),
                        'calibrate'], cwd=ROOT, env=environment, check=True)
    entry = ['bash', 'scripts/check_handoff.sh', '--idle-cua']
    environment = real_plan()
    baseline = subprocess.run(entry, cwd=ROOT, env=environment, capture_output=True, text=True)
    assert baseline.returncode == 0, ('real baseline needs no owned jobs', baseline.stdout, baseline.stderr)
    environment = real_plan()
    child = subprocess.Popen([sys.executable, '-I', '-B', '-c',
        "import os,sys; f=open('target/handoff-real-handle.txt','w'); print(os.getpid(),flush=True); sys.stdin.read()"],
        cwd=ROOT, env=environment, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    try:
        pid = int(child.stdout.readline())
        environment = real_plan()
        result = subprocess.run(entry, cwd=ROOT, env=environment, capture_output=True, text=True)
        assert result.returncode == 1 and ('PID %d: repo handle' % pid) in result.stdout
        print('real held-file census: blocks PID %d, exit1' % pid)
    finally:
        child.stdin.close()
        child.wait(timeout=10)
        child.stdout.close()
    environment = real_plan()
    restored = subprocess.run(entry, cwd=ROOT, env=environment, capture_output=True, text=True)
    assert child.returncode == 0 and restored.returncode == 0, (restored.stdout, restored.stderr)
    print('real restored census: holder terminal0 / handoff OK0')


if __name__ == '__main__' and sys.argv[1:] == ['--real']:
    real_contract()
