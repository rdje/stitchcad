"use strict";

const stage = document.getElementById("stage");
const folder = document.getElementById("project-folder");
const project = document.getElementById("project");
const projectName = document.getElementById("project-name");
const revision = document.getElementById("project-revision");
const pieceCount = document.getElementById("piece-count");
const status = document.getElementById("status");
const backend = document.getElementById("backend");
const empty = document.getElementById("empty");
const exportForm = document.getElementById("export-form");
const exportControls = document.getElementById("export-controls");
const exportFormat = document.getElementById("export-format");
const exportFile = document.getElementById("export-file");
const exportRecord = document.getElementById("export-record");
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const hexBytes = Array.from({length: 256}, (_unused, byte) => byte.toString(16).padStart(2, "0"));
const formats = new Map([
  ["canonical", {format: "canonical", path: "exports/pattern.json", mime: "application/json"}],
  ["dxf", {format: "dxf", semantics: "cut_as_1", path: "exports/pattern.dxf", mime: "application/octet-stream"}],
  ["a0", {format: "pdf", layout: "a0", path: "exports/pattern-a0.pdf", mime: "application/pdf"}],
  ["a3", {format: "pdf", layout: "a3_tiled", path: "exports/pattern-a3.pdf", mime: "application/pdf"}],
  ["a4", {format: "pdf", layout: "a4_tiled", path: "exports/pattern-a4.pdf", mime: "application/pdf"}],
]);

function showStatus(message, failed = false) {
  status.textContent = message;
  status.dataset.error = String(failed);
}

function clearDownloads() {
  for (const link of [exportFile, exportRecord]) {
    if (link.hidden) continue;
    URL.revokeObjectURL(link.href);
    link.removeAttribute("href");
    link.hidden = true;
  }
}

function offerDownload(link, file, mime) {
  const bytes = new Uint8Array(file.hex.length / 2);
  for (let at = 0; at < bytes.length; at += 1) {
    bytes[at] = Number.parseInt(file.hex.slice(at * 2, at * 2 + 2), 16);
  }
  link.href = URL.createObjectURL(new Blob([bytes], {type: mime}));
  link.download = file.path.split("/").at(-1);
  link.hidden = false;
}

async function projectImage(files) {
  const image = Object.create(null);
  let name = null;
  for (const file of files) {
    const slash = file.webkitRelativePath.indexOf("/");
    const parent = file.webkitRelativePath.slice(0, slash);
    const path = file.webkitRelativePath.slice(slash + 1);
    if (slash < 1 || !path || (name !== null && name !== parent)) {
      throw new Error("Choose one saved project folder.");
    }
    if (Object.hasOwn(image, path)) {
      throw new Error("The folder contains two entries for " + path + ".");
    }
    name = parent;
    let hex = "";
    for (const byte of new Uint8Array(await file.arrayBuffer())) {
      hex += hexBytes[byte];
    }
    image[path] = hex;
  }
  return {name, image: JSON.stringify(image)};
}

async function start() {
  const response = await fetch("sc_viewer.wasm");
  if (!response.ok) throw new Error("The StitchCAD module could not be loaded.");
  const program = await WebAssembly.instantiateStreaming(response, {});
  const module = program.instance.exports;
  const viewport = await createPatternViewport(stage, document.getElementById("surface"), null,
    (name) => { backend.textContent = name; });
  let state = null;

  function send(text) {
    module.sc_input_clear(1);
    for (const byte of encoder.encode(text)) module.sc_input_push(1, byte);
  }

  function output() {
    const bytes = new Uint8Array(module.sc_output_len());
    for (let at = 0; at < bytes.length; at += 1) bytes[at] = module.sc_output_byte(at);
    return decoder.decode(bytes);
  }

  function paint() {
    revision.textContent = state.revision;
    pieceCount.textContent = state.piece_count;
    empty.hidden = true;
    viewport.paint(state);
  }

  folder.addEventListener("change", async () => {
    const files = Array.from(folder.files);
    if (files.length === 0) return;
    folder.disabled = true;
    exportControls.disabled = true;
    showStatus("Opening project…");
    try {
      const {name, image} = await projectImage(files);
      send(image);
      const width = Math.max(1, stage.clientWidth);
      const height = Math.max(1, stage.clientHeight);
      const code = module.sc_shell_open_project(BigInt(width), BigInt(height));
      if (code !== 0) throw new Error(output());
      state = JSON.parse(output());
      clearDownloads();
      projectName.textContent = name;
      project.hidden = false;
      paint();
      showStatus(state.failed ? state.status : "", state.failed);
    } catch (error) {
      showStatus(error.message, true);
    } finally {
      folder.value = "";
      folder.disabled = false;
      exportControls.disabled = !state?.piece_count;
    }
  });

  exportFormat.addEventListener("change", clearDownloads);
  exportForm.addEventListener("submit", (event) => {
    event.preventDefault();
    const selection = formats.get(exportFormat.value);
    if (exportControls.disabled || !selection) return;
    clearDownloads();
    try {
      const {mime, ...request} = selection;
      send(JSON.stringify({do: "export_pattern", ...request}));
      if (module.sc_shell_act() !== 0) throw new Error("Open a project before exporting.");
      state = JSON.parse(output());
      if (state.failed) {
        showStatus(state.status, true);
        return;
      }
      if (!state.file) throw new Error("The export returned no file.");
      offerDownload(exportFile, state.file, mime);
      exportFile.textContent = "Download " + exportFile.download;
      if (state.file.record) offerDownload(exportRecord, state.file.record, "application/json");
      showStatus(state.status);
    } catch (error) {
      clearDownloads();
      showStatus(error.message, true);
    }
  });

  new ResizeObserver(() => {
    if (!state || stage.clientWidth === 0 || stage.clientHeight === 0) return;
    send(JSON.stringify({do: "resize", width: stage.clientWidth, height: stage.clientHeight}));
    if (module.sc_shell_act() === 0) {
      state = JSON.parse(output());
      paint();
    }
  }).observe(stage);

  folder.disabled = false;
  showStatus("");
}

start().catch((error) => showStatus(error.message, true));
