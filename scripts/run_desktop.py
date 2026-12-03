"""Build the desktop chrome and run StitchCAD from the checkout."""

import argparse
import os
from pathlib import Path
import runpy
import shutil
import struct
import subprocess
import tempfile
import zlib


ROOT = Path(__file__).resolve().parent.parent
CHROME = Path('apps/desktop/chrome')
DESKTOP = Path('target/desktop')
CHROME_FILES = (
    'package.json',
    'package-lock.json',
    'tsconfig.json',
    'public/index.html',
    'src/main.tsx',
    'src/style.css',
)
WEB_FILES = ('index.html', 'main.js', 'main.css')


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


def build_chrome(environment, offline):
    desktop = ROOT / DESKTOP
    npm = ['npm', '--cache', str(desktop / 'npm-cache'), '--no-update-notifier']
    with tempfile.TemporaryDirectory(prefix='chrome.', dir=desktop) as staging:
        stage = Path(staging)
        for name in CHROME_FILES:
            destination = stage / name
            destination.parent.mkdir(exist_ok=True)
            shutil.copyfile(ROOT / CHROME / name, destination)
        npm_cache_mode = '--offline' if offline else '--prefer-offline'
        subprocess.run(
            [*npm, 'ci', npm_cache_mode, '--ignore-scripts', '--no-audit', '--no-fund'],
            cwd=stage, env=environment, check=True,
        )
        subprocess.run([*npm, 'run', 'build'], cwd=stage, env=environment, check=True)
        shutil.copyfile(stage / 'public/index.html', stage / 'web/index.html')
        png = icon_png()
        (stage / 'icon.png').write_bytes(png)
        ico_header = struct.pack('<HHHBBBBHHII', 0, 1, 1, 32, 32, 0, 0, 1, 32, len(png), 22)
        (stage / 'icon.ico').write_bytes(ico_header + png)
        outputs = tuple(Path('web') / name for name in WEB_FILES) + (Path('icon.png'), Path('icon.ico'))
        for relative in outputs:
            source, destination = stage / relative, desktop / relative
            if not destination.is_file() or source.read_bytes() != destination.read_bytes():
                source.replace(destination)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build-only', action='store_true', help='compile without opening a window')
    parser.add_argument('--offline', action='store_true', help='use the repository-local dependency caches')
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
    environment = local['enter_producer'](
        ROOT,
        directories=(DESKTOP, DESKTOP / 'web', DESKTOP / 'npm-cache', DESKTOP / 'runtime'),
        output_files=tuple(DESKTOP / 'web' / name for name in WEB_FILES)
        + (DESKTOP / 'icon.png', DESKTOP / 'icon.ico'),
        sources=tuple(CHROME / name for name in CHROME_FILES),
    )
    build_chrome(environment, args.offline)
    os.chdir(ROOT)
    command = 'build' if args.build_only else 'run'
    cargo = ['cargo', command, '--locked', '-j', '2', '--manifest-path', 'apps/desktop/Cargo.toml']
    if args.offline:
        cargo.append('--offline')
    os.execvpe('cargo', cargo, environment)


if __name__ == '__main__':
    try:
        main()
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from None
