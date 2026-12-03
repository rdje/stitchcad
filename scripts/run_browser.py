"""Build and serve the StitchCAD browser application from the checkout."""

import argparse
from functools import partial
import http.server
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parent.parent
SHELL = Path('crates/sc-viewer/shell')
WEB = Path('apps/web')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--port', type=int, default=8766)
    parser.add_argument('--offline', action='store_true', help='use the repository-local Cargo cache')
    parser.add_argument('--dev-session', type=Path, help='serve the development viewer with this session')
    args = parser.parse_args()
    if not 0 <= args.port <= 65535:
        parser.error('the port must be between 0 and 65535')

    sources = {'viewport.js': SHELL / 'viewport.js'}
    store = Path('target/browser_app')
    session = args.dev_session
    if session is None:
        sources.update({name: WEB / name for name in ('index.html', 'app.css', 'app.js')})
    else:
        session = ROOT / session
        if not session.is_file():
            parser.error(f'no session at {args.dev_session}')
        store = Path('target/dev_shell')
        sources['index.html'] = SHELL / 'shell.html'

    local = runpy.run_path(str(ROOT / 'scripts/local_environment.py'))
    environment = local['enter_producer'](ROOT, directories=(store,), sources=tuple(sources.values()))
    wasm_folder = Path(environment['CARGO_TARGET_DIR']) / 'wasm32-unknown-unknown/release'
    wasm_parent = wasm_folder.relative_to(ROOT)
    wasm = wasm_folder / 'sc_viewer.wasm'
    command = ['cargo', 'build', '--locked', '--release', '--target', 'wasm32-unknown-unknown',
               '-j', '2', '-p', 'sc-viewer']
    if args.offline:
        command.append('--offline')

    try:
        local['directory'](ROOT, wasm_parent, missing_ok=True)
        if wasm.is_symlink():
            parser.error('the WebAssembly output is a symbolic link')
        subprocess.run(command, cwd=ROOT, env=environment, check=True)
        local['directory'](ROOT, wasm_parent)
        if wasm.is_symlink() or not wasm.is_file():
            parser.error('the WebAssembly build did not produce a regular local file')
        with tempfile.TemporaryDirectory(prefix='site.', dir=ROOT / store) as generated:
            site = Path(generated)
            for name, source in sources.items():
                shutil.copyfile(ROOT / source, site / name)
            shutil.copyfile(wasm, site / wasm.name)
            if session is not None:
                shutil.copyfile(session, site / 'session.json')
            handler = partial(http.server.SimpleHTTPRequestHandler, directory=site)
            with http.server.ThreadingHTTPServer(('127.0.0.1', args.port), handler) as server:
                name = 'dev shell' if session is not None else 'StitchCAD'
                print(f'{name}: open http://127.0.0.1:{server.server_port}/ and press Ctrl-C here to stop',
                      flush=True)
                server.serve_forever()
    except KeyboardInterrupt:
        return
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from None
    except (OSError, local['Refusal']) as error:
        parser.error(str(error))


if __name__ == '__main__':
    main()
