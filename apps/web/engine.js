"use strict";

const encoder = new TextEncoder();
const decoder = new TextDecoder();
const hexBytes = Array.from({length: 256}, (_unused, byte) => byte.toString(16).padStart(2, "0"));
let wasm;

async function readFolder(files) {
  const image = Object.create(null);
  let name = null;
  for (const {file, relativePath} of files) {
    const slash = relativePath.indexOf("/");
    const parent = relativePath.slice(0, slash);
    const path = relativePath.slice(slash + 1);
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

function send(bytes) {
  wasm.sc_input_clear(1);
  for (const byte of bytes) wasm.sc_input_push(1, byte);
}

function output() {
  const bytes = new Uint8Array(wasm.sc_output_len());
  for (let at = 0; at < bytes.length; at += 1) bytes[at] = wasm.sc_output_byte(at);
  return decoder.decode(bytes);
}

async function openProject({program, source, width, height}) {
  let project;
  if (source.files) {
    project = await readFolder(source.files);
  } else if (source.file) {
    project = {name: source.file.name, bytes: new Uint8Array(await source.file.arrayBuffer())};
  } else {
    project = {name: source.name, bytes: encoder.encode(source.image)};
  }
  wasm = new WebAssembly.Instance(program, {}).exports;
  send(project.bytes);
  if (wasm.sc_shell_open_project(BigInt(width), BigInt(height)) !== 0) throw new Error(output());
  return {name: project.name, state: JSON.parse(output())};
}

self.onmessage = async ({data}) => {
  const {id, command, input} = data;
  try {
    let result;
    switch (command) {
      case "open":
        result = await openProject(input);
        break;
      case "act":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_shell_act() !== 0) throw new Error("Open a project first.");
        result = JSON.parse(output());
        break;
      case "save":
        if (wasm.sc_shell_save_project() !== 0) throw new Error(output());
        result = output();
        break;
      default:
        throw new Error("The project worker received an unknown command.");
    }
    self.postMessage({id, result});
  } catch (error) {
    self.postMessage({id, error: error.message});
  }
};
