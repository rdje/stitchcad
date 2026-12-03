# Native desktop shell

StitchCAD's macOS desktop shell opens a saved project through the same Rust
API as the [command line and MCP server](api-and-mcp.md). Its first workflow
shows the selected project folder and the saved design revision in a native
window. The desktop uses Tauri for the window and React for the controls.

## Open a saved project

Run the following from the checkout with Rust, Node.js, npm and the Xcode
command-line tools installed.

```sh
python3 -I -B scripts/run_desktop.py
```

The first build resolves the locked Cargo and npm packages into local caches.
To build without opening a window, add `--build-only`. Add `--offline` when
the local caches already contain the locked packages. The desktop build and
the CLI have independent dependency declarations. Build products and WebView
data live under `target/`. Tauri generates its ignored capability schemas under
`apps/desktop/gen/`. On macOS, the WebView uses an ephemeral data store.
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
[Tauri WebView configuration](https://v2.tauri.app/reference/config/#windowconfig)

The desktop workspace supplies the small comparison used by `dirs-sys` to
keep the runtime dependency tree within StitchCAD's license policy. The
macOS runtime census checks normal dependencies with procedural macros
excluded. Tauri stays in the desktop workspace and neither Rust lockfile
contains the Z3 oracle.

For example, prepare the saved reference skirt in a fresh local directory.

```sh
mkdir -p target/projects/skirt
python3 -I -B scripts/local_environment.py -- \
  cargo run --offline -j 2 -p sc-cli --bin stitchcad -- replay \
  conformance/reference-skirt/session.json target/projects/skirt
```

Enter `target/projects/skirt` in **Project folder**, then choose **Open**.
The window reports the revision returned by the saved project. A nonexistent
folder or unreadable project produces a visible error. Paths are relative to
the checkout. The shell checks that the folder uses real directories inside
the repository and is on the workspace volume on macOS.

On macOS 27.2.1, the native window showed revision `0` for that saved skirt and
refused a missing folder and `../outside`. All 13 saved files matched a fresh CLI replay after the
window closed. The window check used a temporary app bundle with the exact
executable produced by the launcher.

The [development viewer](dev-shell.md) remains available for drawing and
editing. Its [pattern arrangement](viewport.md#arrange-a-draft-for-inspection)
is shared Rust code, and the [Rust API](api-and-mcp.md) can return the exact
draft geometry of a saved project. The G5 desktop canvas will use the
[measured native wgpu topology](canvas-hosting.md). Windows and Linux native
execution, installer behavior and UI parity have their own G5 checks.

## Names used in this chapter

| Name | Meaning |
| --- | --- |
| `scripts/run_desktop.py` | Builds the local chrome and starts the desktop window |
| `--build-only` | Builds the native executable without opening a window |
| `--offline` | Uses the checkout's existing dependency caches |
| `apps/desktop/gen/` | Ignored directory where Tauri generates capability schemas |
| `target/projects/skirt` | Example local directory holding the saved reference skirt |
| `inspect_project` | Desktop command that opens the saved project and reads its revision through `sc-api` |
| `dirs-sys` | Transitive native library that resolves OS user directories |
