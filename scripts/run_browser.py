"""Build and serve the StitchCAD browser application from the checkout."""

import argparse
import base64
from functools import partial
import hashlib
import hmac
import http.server
import json
import os
from pathlib import Path
import runpy
import secrets
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile


ROOT = Path(__file__).resolve().parent.parent
SHELL = Path('crates/sc-viewer/shell')
WEB = Path('apps/web')
CHROME = Path('apps/desktop/chrome')
NPM_CACHE = Path('target/desktop/npm-cache')


class BrowserHandler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, storage_token, **kwargs):
        self.storage_token = storage_token
        super().__init__(*args, **kwargs)

    def end_headers(self):
        self.send_header('Cache-Control', 'no-store')
        super().end_headers()

    def do_GET(self):
        if self.path != '/browser-storage':
            super().do_GET()
            return
        supplied = self.headers.get('X-StitchCAD-Storage', '').encode()
        allowed = self.storage_token is not None and hmac.compare_digest(supplied, self.storage_token)
        self.send_response(204 if allowed else 403)
        self.end_headers()


def inspect_browser_store(local, root, profile, temporary):
    """Check retained Chrome data without following links to another store."""
    device = ROOT.stat().st_dev
    pending = [ROOT / root]
    while pending:
        for path in pending.pop().iterdir():
            name = path.name
            info = path.lstat()
            if stat.S_ISLNK(info.st_mode) and path.parent == ROOT / profile:
                # Chrome can leave these IPC references behind after an interrupted run.
                target = Path(os.readlink(path))
                if name in ('SingletonLock', 'SingletonCookie') and len(target.parts) == 1:
                    if not target.is_absolute() and target.name != '..':
                        continue
                if name == 'SingletonSocket' and target.is_relative_to(temporary):
                    local['directory'](ROOT, target.parent.relative_to(ROOT), missing_ok=True)
                    if not target.is_symlink() and (not target.exists() or target.is_socket()):
                        continue
            directory = stat.S_ISDIR(info.st_mode)
            if (name.lower() == '.git' or info.st_dev != device or
                    getattr(info, 'st_file_attributes', 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT or
                    not (directory or (stat.S_ISREG(info.st_mode) and info.st_nlink == 1))):
                raise local['Refusal'](f'invalid browser store entry: {path.relative_to(ROOT)}')
            if directory:
                pending.append(path)


def serve(site, port, name, browser, environment):
    token = secrets.token_urlsafe(24) if browser else None
    handler = partial(BrowserHandler, directory=site, storage_token=token.encode() if token else None)
    with http.server.ThreadingHTTPServer(('127.0.0.1', port), handler) as server:
        address = f'http://127.0.0.1:{server.server_port}/'
        if not browser:
            print(f'{name}: open {address} and press Ctrl-C here to stop', flush=True)
            server.serve_forever()
            return
        command = [*browser, address + '#storage=' + token]
        print(f'{name}: launching managed Chrome at {address}. Close Chrome or press Ctrl-C here to stop.',
              flush=True)
        server.timeout = 0.25
        with subprocess.Popen(command, cwd=ROOT, env=environment, start_new_session=os.name != 'nt') as child:
            try:
                while child.poll() is None:
                    server.handle_request()
                if child.returncode:
                    raise subprocess.CalledProcessError(child.returncode, browser)
            finally:
                if child.poll() is None:
                    child.terminate()
                    try:
                        child.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        child.kill()
                        child.wait()


def stage_fluent(site, environment, offline):
    npm = shutil.which('npm', path=environment.get('PATH'))
    if npm is None:
        raise OSError('Install Node.js and npm before building the browser interface.')
    lock = json.loads((ROOT / CHROME / 'package-lock.json').read_text(encoding='utf-8'))
    fluent = lock['packages']['node_modules/@fluent/bundle']
    npm_environment = {name: value for name, value in environment.items()
                       if name.lower() != 'npm_config_cache'}
    npm_environment['npm_config_cache'] = str(ROOT / NPM_CACHE)
    with tempfile.TemporaryDirectory(prefix='fluent.', dir=site) as staging:
        npm_cache_mode = '--offline' if offline else '--prefer-offline'
        subprocess.run([npm, '--no-update-notifier', 'pack', '--json', '--ignore-scripts', npm_cache_mode,
                        '--pack-destination', staging, fluent['resolved']],
                       cwd=staging, env=npm_environment, stdout=subprocess.DEVNULL, check=True)
        archive = Path(staging) / f"fluent-bundle-{fluent['version']}.tgz"
        digest = base64.b64encode(hashlib.sha512(archive.read_bytes()).digest()).decode('ascii')
        if fluent['integrity'] != 'sha512-' + digest:
            raise OSError('The Fluent package differs from the dependency lock.')
        with tarfile.open(archive, 'r:gz') as package:
            bundle = package.getmember('package/index.js')
            if not bundle.isfile():
                raise OSError('The Fluent package is missing its standalone script.')
            with package.extractfile(bundle) as source:
                (site / 'fluent.js').write_bytes(source.read())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--port', type=int, default=8766)
    parser.add_argument('--offline', action='store_true', help='use the repository-local Cargo and npm caches')
    parser.add_argument('--dev-session', type=Path, help='serve the development viewer with this session')
    parser.add_argument('--chrome', metavar='EXECUTABLE', help='launch Chrome with local browser storage')
    parser.add_argument('--rtl-preview', action='store_true', help='preview right-to-left layout in the browser app')
    parser.add_argument('--pseudo-preview', action='store_true', help='expand and accent the browser app catalogue text')
    args = parser.parse_args()
    if not 0 <= args.port <= 65535:
        parser.error('the port must be between 0 and 65535')
    if args.chrome and (args.port == 0 or args.dev_session is not None):
        parser.error('managed Chrome needs a fixed port and the browser app')
    if (args.rtl_preview or args.pseudo_preview) and args.dev_session is not None:
        parser.error('layout and language previews use the browser app')
    chrome = shutil.which(args.chrome) if args.chrome else None
    if args.chrome and chrome is None:
        parser.error('select an installed Chrome or Chromium executable with --chrome')

    sources = {name: SHELL / name for name in ('annotations.js', 'viewport.js')}
    store = Path('target/browser_app')
    session = args.dev_session
    if session is None:
        sources['i18n.js'] = SHELL / 'i18n.js'
        sources['en.ftl'] = CHROME / 'src/locales/en.ftl'
        sources['quote.js'] = SHELL / 'quote.js'
        sources.update({name: WEB / name for name in ('index.html', 'app.css', 'app.js', 'engine.js')})
    else:
        session = ROOT / session
        if not session.is_file():
            parser.error(f'no session at {args.dev_session}')
        store = Path('target/dev_shell')
        sources['index.html'] = SHELL / 'shell.html'

    local = runpy.run_path(str(ROOT / 'scripts/local_environment.py'))
    managed = store / 'managed' / str(args.port)
    profile, cache, crashes = (managed / name for name in ('profile', 'cache', 'crashes'))
    linux_stores = {f'XDG_{name.upper()}_HOME': managed / name for name in ('config', 'data', 'state')}
    linux_stores['XDG_CACHE_HOME'] = cache
    linux_stores['MESA_SHADER_CACHE_DIR'] = cache
    if sys.platform != 'linux':
        linux_stores.clear()
    directories = (store, profile, cache, crashes, *linux_stores.values()) if chrome else (store,)
    inputs = tuple(sources.values())
    if session is None:
        directories += (NPM_CACHE,)
        inputs += (CHROME / 'package-lock.json', Path('scripts/check_quote_markup.py'))
    command = ['cargo', 'build', '--locked', '--release', '--target', 'wasm32-unknown-unknown',
               '-j', '2', '-p', 'sc-viewer']
    if args.offline:
        command.append('--offline')

    try:
        if chrome:
            store_path = local['directory'](ROOT, managed, missing_ok=True)
            temporary = local['select'](ROOT, 'TMPDIR', os.environ.get('TMPDIR'))
            if store_path.exists():
                inspect_browser_store(local, managed, profile, temporary)
        environment = local['enter_producer'](ROOT, directories=directories, sources=inputs)
        if session is None:
            subprocess.run([sys.executable, '-I', '-B', 'scripts/check_quote_markup.py'],
                           cwd=ROOT, env=environment, check=True)
        wasm_folder = Path(environment['CARGO_TARGET_DIR']) / 'wasm32-unknown-unknown/release'
        wasm_parent = wasm_folder.relative_to(ROOT)
        wasm = wasm_folder / 'sc_viewer.wasm'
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
            if session is None:
                stage_fluent(site, environment, args.offline)
            preview_attributes = (b' dir="rtl"' if args.rtl_preview else b'')
            if args.pseudo_preview:
                preview_attributes += b' data-pseudo-preview'
            if preview_attributes:
                page = site / 'index.html'
                page.write_bytes(page.read_bytes().replace(
                    b'<html lang="en">', b'<html lang="en"' + preview_attributes + b'>', 1))
            shutil.copyfile(wasm, site / wasm.name)
            if session is not None:
                shutil.copyfile(session, site / 'session.json')
            browser = None
            if chrome:
                temporary = Path(environment['TMPDIR'])
                local['directory'](ROOT, managed)
                inspect_browser_store(local, managed, profile, temporary)
                environment.update(TMP=str(temporary), TEMP=str(temporary))
                environment.update((name, str(ROOT / path)) for name, path in linux_stores.items())
                browser = [str(Path(chrome).absolute()), '--no-first-run', '--no-default-browser-check',
                           '--disable-background-networking', '--disable-component-update', '--disable-sync',
                           '--disable-crash-reporter', '--disable-breakpad', '--disable-extensions',
                           '--profile-directory=Default', '--user-data-dir=' + str(ROOT / profile),
                           '--disk-cache-dir=' + str(ROOT / cache), '--crash-dumps-dir=' + str(ROOT / crashes)]
            serve(site, args.port, 'dev shell' if session is not None else 'StitchCAD', browser, environment)
    except KeyboardInterrupt:
        return
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from None
    except (OSError, local['Refusal']) as error:
        parser.error(str(error))


if __name__ == '__main__':
    main()
