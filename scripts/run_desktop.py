"""Build the desktop chrome and run StitchCAD from the checkout."""

import argparse
import os
from pathlib import Path
import runpy
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib


ROOT = Path(__file__).resolve().parent.parent
CHROME = Path('apps/desktop/chrome')
DESKTOP = Path('target/desktop')
DESKTOP_CARGO = DESKTOP / 'cargo'
SHARED_CHROME = tuple(Path('crates/sc-viewer/shell') / name for name in ('annotations.js', 'i18n.js', 'quote.js'))
CHROME_FILES = (
    'check-shell-messages.cjs',
    'render-gtk-messages.cjs',
    'package.json',
    'package-lock.json',
    'tsconfig.json',
    'public/index.html',
    'src/i18n.ts',
    'src/locales/catalogs.d.ts',
    'src/locales/en.ftl',
    'src/main.tsx',
    'src/style.css',
    'src/viewport.ts',
)
WEB_FILES = ('index.html', 'main.js', 'main.css', *(source.name for source in SHARED_CHROME))
DESKTOP_OUTPUTS = tuple(Path('web') / name for name in WEB_FILES) + (
    Path('icon.png'), Path('icon.ico'), Path('gtk-messages.json'),
)


def icon_png():
    """Produce the small runtime icon without an external asset or graphics tool."""
    width = 32

    def chunk(name, data):
        return struct.pack('>I', len(data)) + name + data + struct.pack('>I', zlib.crc32(name + data))

    pixels = bytearray()
    for row in range(width):
        pixels.append(0)
        for column in range(width):
            stitch = 5 <= row <= 26 and abs(column + row - 31) <= 1 and (row // 4) % 2
            pixels.extend((240, 233, 202, 255) if stitch else (37, 51, 46, 255))
    header = struct.pack('>IIBBBBB', width, width, 8, 6, 0, 0, 0)
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header) + chunk(b'IDAT', zlib.compress(pixels)) + chunk(b'IEND', b'')


def build_chrome(environment, offline, rtl_preview, pseudo_preview=False):
    desktop = ROOT / DESKTOP
    npm = shutil.which('npm', path=environment.get('PATH'))
    if npm is None:
        raise SystemExit('Install Node.js and npm before building the desktop application.')
    npm = os.path.abspath(npm)
    npm_environment = {name: value for name, value in environment.items()
                       if name.lower() != 'npm_config_cache'}
    npm_environment['npm_config_cache'] = str(desktop / 'npm-cache')
    with tempfile.TemporaryDirectory(prefix='chrome.', dir=desktop) as staging:
        stage = Path(staging)
        for name in CHROME_FILES:
            destination = stage / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / CHROME / name, destination)
        npm_cache_mode = '--offline' if offline else '--prefer-offline'
        subprocess.run(
            [npm, '--no-update-notifier', 'ci', npm_cache_mode, '--ignore-scripts', '--no-audit', '--no-fund'],
            cwd=stage, env=npm_environment, check=True,
        )
        subprocess.run([npm, '--no-update-notifier', 'run', 'check:shell-messages', '--', str(ROOT)],
                       cwd=stage, env=npm_environment, check=True)
        gtk_command = [npm, '--no-update-notifier', '--silent', 'run', 'render:gtk-messages', '--', str(ROOT)]
        if pseudo_preview:
            gtk_command.append('--pseudo-preview')
        (stage / 'gtk-messages.json').write_bytes(
            subprocess.check_output(gtk_command, cwd=stage, env=npm_environment),
        )
        subprocess.run([npm, '--no-update-notifier', 'run', 'build'],
                       cwd=stage, env=npm_environment, check=True)
        page = (stage / 'public/index.html').read_bytes()
        preview_attributes = (b' dir="rtl"' if rtl_preview else b'')
        if pseudo_preview:
            preview_attributes += b' data-pseudo-preview'
        if preview_attributes:
            page = page.replace(b'<html lang="en">', b'<html lang="en"' + preview_attributes + b'>', 1)
        (stage / 'web/index.html').write_bytes(page)
        for source in SHARED_CHROME:
            shutil.copyfile(ROOT / source, stage / 'web' / source.name)
        png = icon_png()
        (stage / 'icon.png').write_bytes(png)
        ico_header = struct.pack('<HHHBBBBHHII', 0, 1, 1, 32, 32, 0, 0, 1, 32, len(png), 22)
        (stage / 'icon.ico').write_bytes(ico_header + png)
        for relative in DESKTOP_OUTPUTS:
            source, destination = stage / relative, desktop / relative
            if not destination.is_file() or source.read_bytes() != destination.read_bytes():
                source.replace(destination)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build-only', action='store_true', help='compile without opening a window')
    parser.add_argument('--offline', action='store_true', help='use the repository-local dependency caches')
    parser.add_argument('--rtl-preview', action='store_true', help='preview right-to-left layout in the desktop app')
    parser.add_argument('--pseudo-preview', action='store_true', help='expand and accent the desktop app catalogue text')
    args = parser.parse_args()
    local = runpy.run_path(str(ROOT / 'scripts/local_environment.py'))
    # Tauri generates these schemas relative to its Cargo manifest.
    try:
        generated_schemas = local['directory'](ROOT, 'apps/desktop/gen/schemas', missing_ok=True)
    except (local['Refusal'], OSError) as error:
        parser.error(str(error))
    if generated_schemas.is_dir():
        for path in generated_schemas.iterdir():
            if path.is_symlink() or not path.is_file() or path.stat().st_nlink != 1:
                parser.error(f'the generated schema must be a regular local file: {path.name}')
    runtime = DESKTOP / 'runtime'
    linux_stores = {}
    if sys.platform == 'linux':
        linux_stores = {
            'XDG_CACHE_HOME': runtime / 'cache',
            'XDG_CONFIG_HOME': runtime / 'config',
            'XDG_DATA_HOME': runtime / 'data',
            'XDG_STATE_HOME': runtime / 'state',
            'MESA_SHADER_CACHE_DIR': runtime / 'cache',
        }
    environment = local['enter_producer'](
        ROOT,
        directories=(DESKTOP, DESKTOP_CARGO, DESKTOP / 'web', DESKTOP / 'npm-cache',
                     runtime, *linux_stores.values()),
        output_files=tuple(DESKTOP / name for name in DESKTOP_OUTPUTS),
        sources=tuple(CHROME / name for name in CHROME_FILES) + SHARED_CHROME
        + (Path('apps/web/app.js'), Path('apps/web/index.html'), Path('scripts/check_quote_markup.py')),
    )
    environment['CARGO_TARGET_DIR'] = str(ROOT / DESKTOP_CARGO)
    environment.update((name, str(ROOT / path)) for name, path in linux_stores.items())
    if os.name == 'nt':
        environment.update(TEMP=environment['TMPDIR'], TMP=environment['TMPDIR'])
    subprocess.run([sys.executable, '-I', '-B', 'scripts/check_quote_markup.py'],
                   cwd=ROOT, env=environment, check=True)
    build_chrome(environment, args.offline, args.rtl_preview, args.pseudo_preview)
    os.chdir(ROOT)
    command = 'build' if args.build_only else 'run'
    cargo_executable = shutil.which('cargo', path=environment.get('PATH'))
    if cargo_executable is None:
        parser.error('install Rust and Cargo before building the desktop application')
    cargo = [cargo_executable, command, '--locked', '-j', '2', '--manifest-path', 'apps/desktop/Cargo.toml']
    if args.offline:
        cargo.append('--offline')
    os.execve(cargo_executable, cargo, environment)


if __name__ == '__main__':
    try:
        main()
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from None
