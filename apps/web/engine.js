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

function act(action) {
  send(encoder.encode(JSON.stringify(action)));
  if (wasm.sc_shell_act() !== 0) throw new Error("Open a project first.");
  return JSON.parse(output());
}

async function openProject({program, source, width, height, measurementUnit}) {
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
  const {
    piece_list: pieces,
    authored_draft: authored,
    cut_plan_diagnostic: cutPlanDiagnostic,
    materials_diagnostic: materialsDiagnostic,
    size_set: sizeSet,
    size_set_diagnostic: sizeSetDiagnostic,
    ...opened
  } = JSON.parse(output());
  let state = opened;
  if (measurementUnit && measurementUnit !== state.measurement_unit) {
    state = act({do: "set_measurement_unit", unit: measurementUnit});
    if (state.measurement_unit !== measurementUnit) throw new Error(state.status);
  }
  return {name: project.name, pieces, authored, cutPlanDiagnostic, materialsDiagnostic, sizeSet, sizeSetDiagnostic, state};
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
        result = act(input);
        break;
      case "regenerate":
        if (wasm.sc_shell_regenerate_sizes() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "grade":
        if (wasm.sc_shell_grade_sizes() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "check_extremes":
        if (wasm.sc_shell_check_extreme_sizes() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "describe_profile_setup":
        if (wasm.sc_profile_setup_describe() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_profile_setup":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_setup_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "save_profile_setup":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_setup_save() !== 0) throw new Error(output());
        result = output();
        break;
      case "list_profile_editions":
        if (wasm.sc_profile_editions_list() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "read_profile_edition":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_edition_read() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "inspect_profile_uncertainty":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_uncertainty_inspect() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "inspect_profile_format_policy":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_format_policy_inspect() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "check_profile_release":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_production_check() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_release_manifest":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_production_manifest_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_quote_pack":
      case "export_quote_pack": {
        const preview = command === "preview_quote_pack";
        let status;
        if (input === undefined || input === null) {
          status = preview ? wasm.sc_quote_pack_preview() : wasm.sc_quote_pack_save();
        } else {
          if (typeof input !== "string") throw new Error("Quote settings must be JSON text.");
          send(encoder.encode(input));
          status = preview ? wasm.sc_quote_pack_preview_request() : wasm.sc_quote_pack_save_request();
        }
        if (status !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      }
      case "prepare_release":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_prepare_release_candidate() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "release_candidate_files":
        send(encoder.encode(input));
        if (wasm.sc_release_candidate_files() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "list_profile_evidence":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_evidence_list() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "describe_profile_parameters":
        if (wasm.sc_profile_parameters_describe() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_profile_parameter":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_parameter_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_profile_citations":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_citations_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_profile_observation":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_observation_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_profile_withdrawal":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_withdrawal_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "save_profile_withdrawal":
        send(encoder.encode(input));
        if (wasm.sc_profile_withdrawal_save() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "save_profile_observation":
        send(encoder.encode(input));
        if (wasm.sc_profile_observation_save() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_profile_targets":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_targets_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "preview_profile_rules":
        send(encoder.encode(JSON.stringify(input)));
        if (wasm.sc_profile_rules_preview() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "save_profile_parameter":
        send(encoder.encode(input));
        if (wasm.sc_profile_parameter_save() !== 0) throw new Error(output());
        result = JSON.parse(output());
        break;
      case "save":
        if (wasm.sc_shell_save_project() !== 0) throw new Error(output());
        result = output();
        break;
      case "snapshot":
        if (wasm.sc_shell_snapshot_project() !== 0) throw new Error(output());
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
