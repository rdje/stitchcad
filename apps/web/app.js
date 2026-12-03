"use strict";

const stage = document.getElementById("stage");
const folder = document.getElementById("project-folder");
const imageFile = document.getElementById("project-image");
const saveProject = document.getElementById("save-project");
const openBrowserCopy = document.getElementById("open-browser-copy");
const saveBrowserCopy = document.getElementById("save-browser-copy");
const projectDownload = document.getElementById("project-download");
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
const imageSuffix = ".stitchcad.json";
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

function clearDownload(link) {
  if (link.hidden) return;
  URL.revokeObjectURL(link.href);
  link.removeAttribute("href");
  link.hidden = true;
}

function clearExports() {
  clearDownload(exportFile);
  clearDownload(exportRecord);
}

function offerDownload(link, filename, contents, mime) {
  link.href = URL.createObjectURL(new Blob([contents], {type: mime}));
  link.download = filename;
  link.hidden = false;
}

function offerExport(link, file, mime) {
  const bytes = new Uint8Array(file.hex.length / 2);
  for (let at = 0; at < bytes.length; at += 1) {
    bytes[at] = Number.parseInt(file.hex.slice(at * 2, at * 2 + 2), 16);
  }
  offerDownload(link, file.path.split("/").at(-1), bytes, mime);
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
  return {name, bytes: encoder.encode(JSON.stringify(image))};
}

async function browserStorageAllowed(token) {
  if (!token) return false;
  try {
    if (!globalThis.indexedDB) return false;
    const response = await fetch("browser-storage", {headers: {"X-StitchCAD-Storage": token}});
    return response.status === 204;
  } catch {
    return false;
  }
}

function openBrowserStorage() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open("stitchcad-projects", 1);
    let blocked = false;
    request.onupgradeneeded = () => request.result.createObjectStore("images");
    request.onerror = () => reject(request.error);
    request.onblocked = () => {
      blocked = true;
      reject(new Error("Close the other tabs using this browser copy and try again."));
    };
    request.onsuccess = () => {
      if (blocked) request.result.close();
      else resolve(request.result);
    };
  });
}

async function browserImage(mode, command) {
  const database = await openBrowserStorage();
  try {
    return await new Promise((resolve, reject) => {
      const transaction = database.transaction("images", mode, {durability: "strict"});
      const request = command(transaction.objectStore("images"));
      transaction.oncomplete = () => resolve(request.result);
      transaction.onabort = () => reject(transaction.error ?? new Error("Browser storage did not finish."));
    });
  } finally {
    database.close();
  }
}

async function start() {
  const response = await fetch("sc_viewer.wasm");
  if (!response.ok) throw new Error("The StitchCAD module could not be loaded.");
  const program = await WebAssembly.instantiateStreaming(response, {});
  const module = program.instance.exports;
  const viewport = await createPatternViewport(stage, document.getElementById("surface"), null,
    (name) => { backend.textContent = name; });
  const storageToken = new URLSearchParams(location.hash.slice(1)).get("storage");
  const browserStorage = await browserStorageAllowed(storageToken);
  let state = null;

  function sendBytes(bytes) {
    module.sc_input_clear(1);
    for (const byte of bytes) module.sc_input_push(1, byte);
  }

  function send(text) {
    sendBytes(encoder.encode(text));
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

  function openProject(name, bytes) {
    sendBytes(bytes);
    const width = BigInt(Math.max(1, stage.clientWidth));
    const height = BigInt(Math.max(1, stage.clientHeight));
    if (module.sc_shell_open_project(width, height) !== 0) throw new Error(output());
    state = JSON.parse(output());
    clearExports();
    clearDownload(projectDownload);
    projectName.textContent = name;
    project.hidden = false;
    paint();
    showStatus(state.failed ? state.status : "", state.failed);
  }

  function setBusy(busy) {
    folder.disabled = busy;
    imageFile.disabled = busy;
    saveProject.disabled = busy || state === null;
    exportControls.disabled = busy || !state?.piece_count;
    openBrowserCopy.disabled = busy || !browserStorage;
    saveBrowserCopy.disabled = busy || !browserStorage || state === null;
  }

  async function projectOperation(message, operation) {
    setBusy(true);
    showStatus(message);
    try {
      await operation();
    } catch (error) {
      showStatus(error.message, true);
    } finally {
      setBusy(false);
    }
  }

  function savedImage() {
    if (module.sc_shell_save_project() !== 0) throw new Error(output());
    return output();
  }

  function openFrom(picker, read) {
    picker.addEventListener("change", async () => {
      const files = Array.from(picker.files);
      if (files.length === 0) return;
      picker.value = "";
      await projectOperation("Opening project…", async () => {
        const {name, bytes} = await read(files);
        openProject(name, bytes);
      });
    });
  }

  openFrom(folder, projectImage);
  openFrom(imageFile, async ([file]) => ({
    name: file.name,
    bytes: new Uint8Array(await file.arrayBuffer()),
  }));

  saveProject.addEventListener("click", () => {
    clearDownload(projectDownload);
    try {
      const name = projectName.textContent;
      const filename = name.endsWith(imageSuffix) ? name : name + imageSuffix;
      offerDownload(projectDownload, filename, savedImage(), "application/json");
      showStatus("Project image ready to download.");
    } catch (error) {
      showStatus(error.message, true);
    }
  });

  if (browserStorage) {
    openBrowserCopy.hidden = false;
    saveBrowserCopy.hidden = false;
    openBrowserCopy.addEventListener("click", () => projectOperation("Opening browser copy…", async () => {
      const saved = await browserImage("readonly", (images) => images.get("project"));
      if (saved === undefined) throw new Error("This browser profile has no saved project.");
      openProject(saved.name, encoder.encode(saved.image));
    }));
    saveBrowserCopy.addEventListener("click", () => projectOperation("Saving browser copy…", async () => {
      const copy = {name: projectName.textContent, image: savedImage()};
      await browserImage("readwrite", (images) => images.put(copy, "project"));
      showStatus("Browser copy saved.");
    }));
  }

  exportFormat.addEventListener("change", clearExports);
  exportForm.addEventListener("submit", (event) => {
    event.preventDefault();
    const selection = formats.get(exportFormat.value);
    if (exportControls.disabled || !selection) return;
    clearExports();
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
      clearDownload(projectDownload);
      offerExport(exportFile, state.file, mime);
      exportFile.textContent = "Download " + exportFile.download;
      if (state.file.record) offerExport(exportRecord, state.file.record, "application/json");
      showStatus(state.status);
    } catch (error) {
      clearExports();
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

  setBusy(false);
  const storageRefused = Boolean(storageToken) && !browserStorage;
  showStatus(storageRefused ? "Browser storage is unavailable. Use a project image file." : "", storageRefused);
}

start().catch((error) => showStatus(error.message, true));
