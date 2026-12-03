# Runtime profiles

StitchCAD has three runtime profiles under roadmap §7.3. The commands below
build the current entry points from a checkout.

| Profile | Command | Holds today | Leaves out, and why |
| --- | --- | --- | --- |
| `native-full` | `python3 -I -B scripts/run_desktop.py --build-only` | Tauri and React controls, wgpu drawing and the shared Rust drafting API. The [desktop chapter](native-desktop.md) records where drawing has been verified | The SQLite catalog and complete native UX are roadmap work |
| `native-headless` | `make profile-native-headless` | The `stitchcad` command line, for agents and CI | Any viewport, GUI or database, because a headless machine has no display |
| `wasm-viewer` | `python3 -I -B scripts/run_browser.py` | Opens and saves project images, draws through WebGPU or Canvas 2D, and downloads drafts. `--chrome` enables [browser storage](browser-capabilities.md#save-a-browser-copy) | Profile-based release controls follow in G5 |

`make profile-native-full` builds the root Rust workspace. `bash scripts/check_profiles.sh`
checks that build, the headless CLI and the WebAssembly module. The desktop has a separate
dependency declaration and build command. Its GitHub Actions build matrix calls the checkout
launcher on each desktop system. See the [native desktop chapter](native-desktop.md) for what
the native window has been tested to do.
`make profile-wasm-viewer` builds the Rust module without starting the browser server.

```text
$ bash scripts/check_profiles.sh
native-full: the root Rust workspace builds natively
native-headless: target/debug/stitchcad builds, with no viewport, GUI or database dependency
wasm-viewer: target/wasm32-unknown-unknown/debug/sc_viewer.wasm builds, with no host imports and all five required replay exports
profiles: 3 built
```

**Compiling is not running.** [The browser capabilities chapter](browser-capabilities.md) says what actually ran, in
which browser, and what has not.

## How the browser side talks to Rust

Five replay functions pass bytes one at a time without raw pointers. The
module also exports functions for the development viewer and canvas spike.
The workspace allows `no_mangle` for these WebAssembly entry points.
The browser app runs project commands in a dedicated worker and draws the
returned geometry in the page. [Open and cancel a project](browser-capabilities.md#open-a-project-in-the-browser-app)

| Name | What it does |
| --- | --- |
| `sc_viewer` | The crate. It runs a session against a project image |
| `sc_viewer.wasm` | The built WebAssembly module |
| `sc_input_clear` | Empties an input: 0 is the session, anything else is the image |
| `sc_input_push` | Appends one byte to an input |
| `sc_run` | Runs the session, leaving the result as the output |
| `sc_shell_open_project` | Opens the saved image in slot `1` and leaves the viewport state at its stored revision in the output |
| `sc_shell_save_project` | Saves the open project and leaves its canonical image in the output, or a diagnostic on failure |
| `sc_output_len` | The output's length in bytes |
| `sc_output_byte` | One byte of the output |
| `no_mangle` | The attribute that keeps a Rust function's name for WebAssembly to export |
