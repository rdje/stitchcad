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
const pieceListButton = document.getElementById("show-piece-list");
const piecePanel = document.getElementById("piece-panel");
const pieceTitle = document.getElementById("piece-title");
const pieceProjectCaption = document.getElementById("piece-project-caption");
const pieceMirrorHeading = document.getElementById("piece-mirror-heading");
const pieceRows = document.getElementById("piece-rows");
const pieceLayer = document.getElementById("piece-layer");
const pieceLayerValue = document.getElementById("piece-layer-value");
const pieceLabelPreview = document.getElementById("piece-label-preview");
const pieceLabelLines = document.getElementById("piece-label-lines");
const pieceLabelEmpty = document.getElementById("piece-label-empty");
const pieceCutPreview = document.getElementById("piece-cut-preview");
const pieceCutFields = document.getElementById("piece-cut-fields");
const pieceCutNotice = document.getElementById("piece-cut-notice");
const pieceCutCopies = document.getElementById("piece-cut-copies");
const pieceCutCopyList = document.getElementById("piece-cut-copy-list");
const pieceMaterialPreview = document.getElementById("piece-material-preview");
const pieceMaterialFields = document.getElementById("piece-material-fields");
const pieceMaterialName = document.getElementById("piece-material-name");
const pieceMaterialRevision = document.getElementById("piece-material-revision");
const pieceMaterialSource = document.getElementById("piece-material-source");
const pieceMaterialNotice = document.getElementById("piece-material-notice");
const gradingButton = document.getElementById("show-grading");
const gradingPanel = document.getElementById("grading-panel");
const gradingDetails = document.getElementById("grading-details");
const gradingSample = document.getElementById("grading-sample");
const gradingSizes = document.getElementById("grading-sizes");
const gradingNotice = document.getElementById("grading-notice");
const regenerateSizes = document.getElementById("regenerate-sizes");
const gradeWithRules = document.getElementById("grade-with-rules");
const checkExtremeSizes = document.getElementById("check-extreme-sizes");
const gradedExportForm = document.getElementById("graded-export-form");
const gradedExportControls = document.getElementById("graded-export-controls");
const gradedExportMode = document.getElementById("graded-export-mode");
const gradedDownloads = document.getElementById("graded-downloads");
const regenerationResult = document.getElementById("regeneration-result");
const regenerationTitle = document.getElementById("regeneration-title");
const regenerationSizes = document.getElementById("regeneration-sizes");
const gradeComparison = document.getElementById("grade-comparison");
const gradeTableSource = document.getElementById("grade-table-source");
const gradeComparisonSummary = document.getElementById("grade-comparison-summary");
const gradeNotCompared = document.getElementById("grade-not-compared");
const gradeTolerances = document.getElementById("grade-tolerances");
const gradeFindings = document.getElementById("grade-findings");
const gradeFindingRows = document.getElementById("grade-finding-rows");
const extremeChecks = document.getElementById("extreme-checks");
const extremeCheckReader = document.getElementById("extreme-check-reader");
const extremeSizeResults = document.getElementById("extreme-size-results");
const profileButton = document.getElementById("show-profile-editor");
const profilePanel = document.getElementById("profile-editor");
const profileForm = document.getElementById("profile-form");
const profileControls = document.getElementById("profile-controls");
const profileIdentity = document.getElementById("profile-identity");
const profileQuestions = document.getElementById("profile-questions");
const profileDiagnostic = document.getElementById("profile-diagnostic");
const profilePreview = document.getElementById("profile-preview");
const profileEditionsButton = document.getElementById("show-profile-editions");
const profileEditions = document.getElementById("profile-editions");
const profileEditionForm = document.getElementById("profile-edition-form");
const profileEditionControls = document.getElementById("profile-edition-controls");
const profileEditionChoice = document.getElementById("profile-edition-choice");
const profileEditionEmpty = document.getElementById("profile-edition-empty");
const profileEditionDiagnostics = document.getElementById("profile-edition-diagnostics");
const savedProfilePreview = document.getElementById("profile-saved-preview");
const profileUncertaintyButton = document.getElementById("show-profile-uncertainty");
const profileUncertaintyPanel = document.getElementById("profile-uncertainty");
const profileUncertaintyFields = document.getElementById("profile-uncertainty-fields");
const profileFormatPolicy = document.getElementById("profile-format-policy");
const profileFormatPolicyEmpty = document.getElementById("profile-format-policy-empty");
const profileFormatPolicyForm = document.getElementById("profile-format-policy-form");
const profileFormatPolicyControls = document.getElementById("profile-format-policy-controls");
const profileFormatPolicyTarget = document.getElementById("profile-format-policy-target");
const profileFormatPolicyStage = document.getElementById("profile-format-policy-stage");
const profileFormatPolicyResult = document.getElementById("profile-format-policy-result");
const profileParameterButton = document.getElementById("edit-profile-parameter");
const profileParameterPanel = document.getElementById("profile-parameter-edit");
const profileParameterEmpty = document.getElementById("profile-parameter-empty");
const profileParameterForm = document.getElementById("profile-parameter-form");
const profileParameterControls = document.getElementById("profile-parameter-controls");
const profileParameterChoice = document.getElementById("profile-parameter-choice");
const profileParameterHint = document.getElementById("profile-parameter-hint");
const profileParameterVersion = document.getElementById("profile-parameter-version");
const profileParameterState = document.getElementById("profile-parameter-state");
const profileParameterSolverChoice = document.getElementById("profile-parameter-solver-choice");
const profileParameterOptionRow = document.getElementById("profile-parameter-option-row");
const profileParameterOptionLabel = document.getElementById("profile-parameter-option-label");
const profileParameterOption = document.getElementById("profile-parameter-option");
const profileParameterNumberRow = document.getElementById("profile-parameter-number-row");
const profileParameterNumberLabel = document.getElementById("profile-parameter-number-label");
const profileParameterNumber = document.getElementById("profile-parameter-number");
const profileParameterNotch = document.getElementById("profile-parameter-notch");
const profileParameterNotchLabel = document.getElementById("profile-parameter-notch-label");
const profileNotchControls = {
  code: document.getElementById("profile-parameter-notch-shape"),
  depth_mm: document.getElementById("profile-parameter-notch-depth"),
  width_mm: document.getElementById("profile-parameter-notch-width"),
  sample_mm: document.getElementById("profile-parameter-notch-sample"),
};
const profileParameterPair = document.getElementById("profile-parameter-pair");
const profileParameterPairLabel = document.getElementById("profile-parameter-pair-label");
const profilePairInputs = [
  document.getElementById("profile-parameter-pair-x"),
  document.getElementById("profile-parameter-pair-y"),
];
const profileParameterPens = document.getElementById("profile-parameter-pens");
const profileParameterPensLabel = document.getElementById("profile-parameter-pens-label");
const profileParameterPenFields = document.getElementById("profile-parameter-pen-fields");
const profileParameterDomain = document.getElementById("profile-parameter-domain");
const profileParameterDomainLimitRow = document.getElementById("profile-parameter-domain-limit-row");
const profileParameterDomainLimit = document.getElementById("profile-parameter-domain-limit");
const profileParameterDomainList = document.getElementById("profile-parameter-domain-list");
const profileParameterDomainAddRow = document.getElementById("profile-parameter-domain-add-row");
const profileParameterDomainChoice = document.getElementById("profile-parameter-domain-choice");
const profileParameterDomainNumber = document.getElementById("profile-parameter-domain-number");
const profileParameterDomainAdd = document.getElementById("profile-parameter-domain-add");
const profileParameterEffectRow = document.getElementById("profile-parameter-effect-row");
const profileParameterEffect = document.getElementById("profile-parameter-effect");
const profileParameterSourceRow = document.getElementById("profile-parameter-source-row");
const profileParameterSource = document.getElementById("profile-parameter-source");
const profileParameterEvidenceRow = document.getElementById("profile-parameter-evidence-row");
const profileParameterClearEvidence = document.getElementById("profile-parameter-clear-evidence");
const profileTargetButton = document.getElementById("edit-profile-targets");
const profileTargetPanel = document.getElementById("profile-target-edit");
const profileTargetForm = document.getElementById("profile-target-form");
const profileTargetControls = document.getElementById("profile-target-controls");
const profileTargetVersion = document.getElementById("profile-target-version");
const profileRuleButton = document.getElementById("edit-profile-rules");
const profileRulePanel = document.getElementById("profile-rule-edit");
const profileRuleForm = document.getElementById("profile-rule-form");
const profileRuleControls = document.getElementById("profile-rule-controls");
const profileRuleList = document.getElementById("profile-rule-list");
const profileRuleVersion = document.getElementById("profile-rule-version");
const profileRequirementButton = document.getElementById("add-profile-requirement");
const profileRequirementPanel = document.getElementById("profile-requirement-edit");
const profileRequirementForm = document.getElementById("profile-requirement-form");
const profileRequirementControls = document.getElementById("profile-requirement-controls");
const profileRequirementVersion = document.getElementById("profile-requirement-version");
const profileRequirementId = document.getElementById("profile-requirement-id");
const profileRequirementField = document.getElementById("profile-requirement-field");
const profileRequirementValue = document.getElementById("profile-requirement-value");
const profileRequirementChoiceRow = document.getElementById("profile-requirement-choice-row");
const profileRequirementRelationRow = document.getElementById("profile-requirement-relation-row");
const profileRequirementRelation = document.getElementById("profile-requirement-relation");
const profileRequirementLimitRow = document.getElementById("profile-requirement-limit-row");
const profileRequirementLimit = document.getElementById("profile-requirement-limit");
const profileRequirementTarget = document.getElementById("profile-requirement-target");
const profileRequirementSource = document.getElementById("profile-requirement-source");
const profileEvidenceButton = document.getElementById("edit-profile-evidence");
const profileEvidencePanel = document.getElementById("profile-evidence-edit");
const profileEvidenceForm = document.getElementById("profile-evidence-form");
const profileEvidenceControls = document.getElementById("profile-evidence-controls");
const profileEvidenceField = document.getElementById("profile-evidence-field");
const profileEvidenceEmpty = document.getElementById("profile-evidence-empty");
const profileEvidenceChange = document.getElementById("profile-evidence-change");
const profileEvidenceList = document.getElementById("profile-evidence-list");
const profileEvidenceVersion = document.getElementById("profile-evidence-version");
const profileObservationButton = document.getElementById("record-profile-observation");
const profileObservationPanel = document.getElementById("profile-observation-edit");
const profileObservationForm = document.getElementById("profile-observation-form");
const profileObservationControls = document.getElementById("profile-observation-controls");
const profileObservationField = document.getElementById("profile-observation-field");
const profileObservationChoiceRow = document.getElementById("profile-observation-choice-row");
const profileObservationChoice = document.getElementById("profile-observation-choice");
const profileObservationValueRow = document.getElementById("profile-observation-value-row");
const profileObservationValue = document.getElementById("profile-observation-value");
const profileObservationValueHint = document.getElementById("profile-observation-value-hint");
const profileObservationReceiver = document.getElementById("profile-observation-receiver");
const profileObservationTarget = document.getElementById("profile-observation-target");
const profileObservationPreview = document.getElementById("profile-observation-preview");
const saveProfileObservation = document.getElementById("save-profile-observation");
const profileWithdrawalButton = document.getElementById("withdraw-profile-observation");
const profileWithdrawalPanel = document.getElementById("profile-withdrawal-edit");
const profileWithdrawalForm = document.getElementById("profile-withdrawal-form");
const profileWithdrawalControls = document.getElementById("profile-withdrawal-controls");
const profileWithdrawalSubject = document.getElementById("profile-withdrawal-subject");
const profileWithdrawalPreview = document.getElementById("profile-withdrawal-preview");
const saveProfileWithdrawal = document.getElementById("save-profile-withdrawal");
const profileTargetFields = document.getElementById("profile-target-fields");
const profileChangePreview = document.getElementById("profile-parameter-preview");
const profileChangeChecks = document.getElementById("profile-parameter-checks");
const saveProfileChange = document.getElementById("save-profile-parameter");
const saveProfileEdition = document.getElementById("save-profile-edition");
const savedProfileEdition = document.getElementById("saved-profile-edition");
const cancelOpening = document.getElementById("cancel-opening");
const viewportControls = document.getElementById("viewport-controls");
const measurementUnits = document.getElementById("measurement-unit");
const status = document.getElementById("status");
const backend = document.getElementById("backend");
const empty = document.getElementById("empty");
const selectionDetails = document.getElementById("selection");
const annotationLayer = document.getElementById("draft-annotations");
const annotationStatus = document.getElementById("annotation-status");
const exportForm = document.getElementById("export-form");
const exportControls = document.getElementById("export-controls");
const exportFormat = document.getElementById("export-format");
const exportProfileSettings = document.getElementById("export-profile-settings");
const exportProfileEdition = document.getElementById("export-profile-edition");
const exportNotchContext = document.getElementById("export-notch-context");
const exportRollSettings = document.getElementById("export-roll-settings");
const exportRollWidth = document.getElementById("export-roll-width");
const exportPaperSettings = document.getElementById("export-paper-settings");
const exportPaperLayout = document.getElementById("export-paper-layout");
const exportProfileReplace = document.getElementById("export-profile-replace");
const exportProfileEmpty = document.getElementById("export-profile-empty");
const prepareExport = document.getElementById("prepare-export");
const previewQuotePack = document.getElementById("preview-quote-pack");
const quotePackResult = document.getElementById("quote-pack-result");
const saveQuotePack = document.getElementById("save-quote-pack");
const quotePackOrder = document.getElementById("quote-pack-order");
const quoteOrderFields = document.getElementById("quote-order-fields");
const quotePackDownloads = document.getElementById("quote-pack-downloads");
const quotePackJson = document.getElementById("quote-pack-json");
const quotePackHtml = document.getElementById("quote-pack-html");
const checkExportProduction = document.getElementById("check-export-production");
const previewExportManifest = document.getElementById("preview-export-manifest");
const prepareReleaseCandidate = document.getElementById("prepare-release-candidate");
const addReleaseTarget = document.getElementById("add-release-target");
const releaseTargetControls = document.getElementById("release-target-controls");
const releaseTargetList = document.getElementById("release-target-list");
const prepareReleaseTargets = document.getElementById("prepare-release-targets");
const cancelExportProduction = document.getElementById("cancel-export-production");
const exportProductionResult = document.getElementById("export-production-result");
const candidateDownloads = document.getElementById("release-candidate-downloads");
const exportFile = document.getElementById("export-file");
const exportRecord = document.getElementById("export-record");
const imageSuffix = ".stitchcad.json";
const formats = new Map([
  ["canonical", {format: "canonical", path: "exports/pattern.json", mime: "application/json"}],
  ["dxf", {format: "dxf", semantics: "cut_as_1", path: "exports/pattern.dxf", mime: "application/octet-stream"}],
  ["profile-dxf", {format: "profile_dxf_draft", target: "dxf-aama-named", extension: "dxf", mime: "application/octet-stream"}],
  ["profile-hpgl", {format: "profile_hpgl_draft", target: "plt", extension: "plt", mime: "application/octet-stream"}],
  ["profile-pdf", {format: "profile_pdf_preview", target: "pdf-a0", extension: "pdf", mime: "application/pdf"}],
  ["a0", {format: "pdf", layout: "a0", path: "exports/pattern-a0.pdf", mime: "application/pdf"}],
  ["a3", {format: "pdf", layout: "a3_tiled", path: "exports/pattern-a3.pdf", mime: "application/pdf"}],
  ["a4", {format: "pdf", layout: "a4_tiled", path: "exports/pattern-a4.pdf", mime: "application/pdf"}],
]);

function showStatus(message, failed = false) {
  status.textContent = message;
  status.dataset.error = String(failed);
}

function showProjectPanel(panel) {
  piecePanel.hidden = panel !== piecePanel;
  gradingPanel.hidden = panel !== gradingPanel;
  profilePanel.hidden = panel !== profilePanel;
  pieceListButton.setAttribute("aria-expanded", String(!piecePanel.hidden));
  gradingButton.setAttribute("aria-expanded", String(!gradingPanel.hidden));
  profileButton.setAttribute("aria-expanded", String(!profilePanel.hidden));
}

function showProfileFields(setup) {
  const inputs = new Map();
  for (const {field, label, hint} of setup.identity) {
    const row = document.createElement("label");
    const input = document.createElement("input");
    input.name = field;
    input.required = true;
    input.autocomplete = "off";
    if (field === "profile_id") {
      input.autocapitalize = "none";
      input.spellcheck = false;
    }
    row.textContent = label;
    row.append(input);
    if (hint) {
      const help = document.createElement("small");
      help.id = "profile-hint-" + field;
      help.textContent = hint;
      input.setAttribute("aria-describedby", help.id);
      row.append(help);
    }
    inputs.set(field, input);
    profileIdentity.append(row);
  }
  for (const {field, prompt, choices} of setup.questions) {
    const row = document.createElement("label");
    const select = document.createElement("select");
    select.name = field;
    select.required = true;
    const placeholder = document.createElement("option");
    placeholder.value = "";
    placeholder.textContent = setup.choose_answer;
    placeholder.disabled = true;
    placeholder.defaultSelected = true;
    select.append(placeholder);
    for (const [index, choice] of choices.entries()) {
      const option = document.createElement("option");
      option.value = String(index);
      option.textContent = choice.label;
      select.append(option);
    }
    row.textContent = prompt;
    row.append(select);
    inputs.set(field, select);
    profileQuestions.append(row);
  }
  return inputs;
}

function profileValueLabel(value, message) {
  if (typeof value === "boolean") return value ? message("profile-evidence-yes") : message("profile-evidence-no");
  if (Array.isArray(value)) return value.map((item) => profileValueLabel(item, message)).join(", ");
  if (value !== null && typeof value === "object") {
    return Object.entries(value).map(([field, item]) => field.replaceAll("_", " ") + " " + profileValueLabel(item, message)).join(", ");
  }
  return String(value);
}

function artifactEffectLabel(effect, message) {
  if (effect === "blocks_all") return message("profile-parameter-block-all");
  if (effect === "blocks_release") return message("profile-parameter-block-release");
  return undefined;
}

function ruleExplanation(explanations, id) {
  return explanations && Object.hasOwn(explanations, id) ? explanations[id] : "";
}

function showProfilePreview(message, setup, profile, preview = profilePreview, targetChoices = [], explanations = profile.rule_explanations) {
  const title = document.createElement("h3");
  title.textContent = message("draft-edition-choice", {profile: profile.profile_id, version: profile.content_version});
  const receiver = document.createElement("p");
  const {vendor, product, version_range: versions} = profile.system;
  receiver.textContent = message("profile-review-receiver", {vendor, product, versions: versions.join(", ")});
  const review = document.createElement("dl");
  const guided = preview === profilePreview;
  const states = {
    assumed: message("profile-review-assumed"),
    preference: message("profile-review-preference"),
    choice: message("profile-review-choice"),
  };
  for (const parameter of profile.parameters) {
    const question = setup?.questions.find(({field}) => field === parameter.name);
    const unknown = parameter.state === "unknown";
    const choice = question?.choices.find(({value}) => value === (unknown ? null : parameter.value));
    const field = document.createElement("dt");
    field.textContent = question?.label ?? parameter.name.replaceAll("_", " ");
    const answer = document.createElement("dd");
    const value = choice?.label ?? (unknown ? message("profile-review-unknown") : profileValueLabel(parameter.value ?? [], message));
    const effect = artifactEffectLabel(parameter.artifact_effect, message);
    const label = unknown ? effect : guided ? setup.required_value : states[parameter.state];
    const defaultChoice = question?.choices.find(({value}) => value === parameter.default);
    const fallback = parameter.default === undefined
      ? ""
      : message("profile-review-default", {value: defaultChoice?.label ?? profileValueLabel(parameter.default, message)});
    const allowed = !guided && parameter.domain?.length
      ? message("profile-review-allowed", {values: parameter.domain.map((item) =>
        question?.choices.find(({value}) => value === item)?.label ?? profileValueLabel(item, message)).join(", ")})
      : "";
    const source = parameter.provenance ? message("profile-review-source", {source: parameter.provenance}) : "";
    const evidence = parameter.evidence?.length ? message("profile-review-evidence", {ids: parameter.evidence.join(", ")}) : "";
    answer.textContent = [value, label, fallback, allowed, source, evidence].filter(Boolean).join(" · ");
    review.append(field, answer);
  }
  preview.replaceChildren(title, receiver, review);
  if (!guided) {
    if (explanations) {
      const ruleList = document.createElement("ol");
      ruleList.setAttribute("aria-label", message("profile-review-rules-region"));
      const ruleHeading = document.createElement("p");
      ruleHeading.textContent = profile.constraints_ast.length
        ? message("profile-review-rules-order") : message("profile-review-rules-empty");
      preview.append(ruleHeading);
      for (const {id} of profile.constraints_ast) {
        const row = document.createElement("li");
        row.textContent = [id, ruleExplanation(explanations, id)].filter(Boolean).join(" · ");
        ruleList.append(row);
      }
      if (profile.constraints_ast.length) preview.append(ruleList);
    }
    const accepted = document.createElement("p");
    const targets = (profile.accepts ?? []).map((value) =>
      targetChoices.find((choice) => choice.value === value)?.label ?? value);
    accepted.textContent = targets.length ? message("profile-review-targets", {targets: targets.join(", ")})
      : message("profile-review-no-targets");
    preview.append(accepted);
  }
  preview.hidden = false;
}

function addSelectOption(parent, value, label) {
  const option = document.createElement("option");
  option.value = value;
  option.textContent = label;
  parent.append(option);
  return option;
}

function showProfileConstraintChecks(message, checks) {
  profileChangeChecks.replaceChildren();
  for (const {target, outcome, explanation} of checks) {
    const row = document.createElement("li");
    row.textContent = message("profile-constraint-verdict", {target: target ?? "profile", outcome});
    if (outcome !== "satisfied" && explanation.length > 0) {
      const details = document.createElement("ul");
      for (const line of explanation) {
        const detail = document.createElement("li");
        detail.textContent = line;
        details.append(detail);
      }
      row.append(details);
    }
    profileChangeChecks.append(row);
  }
  profileChangeChecks.hidden = checks.length === 0;
}

function cutCopyItems(copies, message) {
  const items = document.createDocumentFragment();
  for (const {name, orientation} of copies) {
    const item = document.createElement("li");
    item.textContent = message("piece-cut-copy", {name, orientation: orientation === "authored"
      ? message("piece-copy-authored") : message("piece-copy-reflected")});
    items.append(item);
  }
  return items;
}

function showPieces({pieces, authored, name: path, state}, selectPiece, message) {
  const entries = authored?.pieces ?? pieces;
  pieceTitle.textContent = authored ? message("piece-authored-heading") : message("piece-heading");
  pieceProjectCaption.textContent = authored
    ? message("project-revision-caption", {path, revision: state.revision}) : "";
  pieceProjectCaption.hidden = !authored;
  pieceMirrorHeading.hidden = !authored;
  if (authored) piecePanel.setAttribute("tabindex", "0");
  else piecePanel.removeAttribute("tabindex");
  const rows = document.createDocumentFragment();
  const choices = new Map();
  for (const piece of entries) {
    const row = document.createElement("tr");
    const name = document.createElement("th");
    const size = document.createElement("td");
    const quantity = document.createElement("td");
    name.scope = "row";
    size.textContent = authored?.size ?? piece.size;
    quantity.textContent = piece.quantity;
    row.append(name, size);
    if (authored) {
      name.textContent = piece.name;
      const source = document.createElement("td");
      source.textContent = piece.mirror_of ?? "";
      row.append(source);
      if (piece.cut_copies?.length) {
        const copies = document.createElement("ul");
        copies.className = "piece-copy-list";
        copies.setAttribute("aria-label", message("piece-cut-copies"));
        copies.append(cutCopyItems(piece.cut_copies, message));
        quantity.append(copies);
      }
    } else {
      const choice = document.createElement("button");
      choice.type = "button";
      choice.className = "piece-choice";
      choice.textContent = piece.name;
      choice.setAttribute("aria-controls", "piece-layer piece-label-preview piece-cut-preview piece-material-preview");
      choice.addEventListener("click", () => selectPiece(piece.name));
      name.append(choice);
      choices.set(piece.name, {
        button: choice,
        layerIndex: piece.layer_index,
        labels: piece.labels,
        cutInstructions: piece.cut_instructions,
        cutCopies: piece.cut_copies,
        material: piece.material_assignment,
      });
    }
    row.append(quantity);
    rows.append(row);
  }
  pieceRows.replaceChildren(rows);
  pieceListButton.hidden = entries.length === 0;
  if (pieceListButton.hidden) showProjectPanel(null);
  return choices;
}

function showPieceLabels(choice) {
  const labels = choice?.labels ?? [];
  const lines = document.createDocumentFragment();
  for (const text of labels) {
    const line = document.createElement("li");
    line.textContent = text;
    lines.append(line);
  }
  pieceLabelLines.replaceChildren(lines);
  pieceLabelLines.hidden = labels.length === 0;
  pieceLabelEmpty.hidden = labels.length > 0;
  pieceLabelPreview.hidden = choice === undefined;
}

function showPieceCut(choice, diagnostic, message) {
  const cut = choice?.cutInstructions;
  const checked = cut?.state === "known";
  const fields = document.createDocumentFragment();
  if (checked) {
    const side = cut.cutting_side === "face" ? message("piece-face-up") : message("piece-wrong-side-up");
    const fold = cut.cut_on_fold ? message("piece-on-fold", {edge: cut.fold_edge}) : message("piece-cut-flat");
    const pair = cut.mirroring;
    let mirroring = message("piece-single");
    if (pair === "mirrored_pairs") mirroring = message("piece-mirrored-pairs");
    else if (typeof pair === "object") {
      const {companion} = pair;
      mirroring = pair.handedness === "left"
        ? message("piece-left-with", {companion}) : message("piece-right-with", {companion});
    }
    for (const [label, value] of [
      [message("piece-cutting-side"), side], [message("piece-fabric-fold"), fold],
      [message("piece-mirroring"), mirroring], [message("piece-label-fabric"), cut.label.fabric],
      [message("piece-colorway"), cut.label.colorway],
    ]) {
      const term = document.createElement("dt");
      const detail = document.createElement("dd");
      term.textContent = label;
      detail.textContent = value;
      fields.append(term, detail);
    }
  }
  pieceCutFields.replaceChildren(fields);
  pieceCutFields.hidden = !checked;
  pieceCutNotice.textContent = checked ? "" : diagnostic?.message ?? message("piece-cut-undeclared");
  pieceCutNotice.hidden = checked;
  const copies = choice?.cutCopies ?? [];
  pieceCutCopyList.replaceChildren(cutCopyItems(copies, message));
  pieceCutCopies.hidden = copies.length === 0;
  pieceCutPreview.hidden = choice === undefined;
}

function showPieceMaterial(choice, diagnostic, message) {
  const material = choice?.material;
  const assigned = material?.state === "known";
  pieceMaterialName.textContent = material?.name ?? "";
  pieceMaterialRevision.textContent = material?.revision ?? "";
  pieceMaterialSource.textContent = material?.source ?? "";
  pieceMaterialFields.hidden = !assigned;
  pieceMaterialNotice.textContent = assigned
    ? "" : diagnostic?.message ?? material?.reason ?? message("piece-material-unassigned");
  pieceMaterialNotice.hidden = assigned;
  pieceMaterialPreview.hidden = choice === undefined;
}

function showGrading(sizeSet, diagnostic, message) {
  const sizes = document.createDocumentFragment();
  for (const {name} of sizeSet?.declared_sizes ?? []) {
    const item = document.createElement("li");
    item.textContent = name;
    sizes.append(item);
  }
  gradingSample.textContent = sizeSet?.sample ?? "";
  gradingSizes.replaceChildren(sizes);
  gradingDetails.hidden = !sizeSet;
  gradingNotice.textContent = sizeSet ? "" : diagnostic?.message ?? message("grade-no-size-set");
  gradingNotice.hidden = Boolean(sizeSet);
}

function showGradeComparison(comparison, message) {
  gradeComparison.hidden = !comparison;
  gradeFindings.open = false;
  gradeTableSource.textContent = comparison?.provenance === "regenerations" ? message("grade-derived-rules") : "";
  gradeComparisonSummary.textContent = comparison ? message("grade-comparison-summary", {
    compared: String(comparison.compared), findings: String(comparison.findings.length),
  }) : "";
  const missing = comparison?.not_compared ?? [];
  gradeNotCompared.hidden = missing.length === 0;
  gradeNotCompared.textContent = missing.length ? message("grade-not-compared", {sizes: missing.join(", ")}) : "";
  const tolerances = document.createDocumentFragment();
  for (const bound of comparison?.classes ?? []) {
    const name = document.createElement("dt");
    name.textContent = bound.class;
    const value = document.createElement("dd");
    value.textContent = bound.bound_um === undefined
      ? message("grade-bound-open") : message("grade-bound", {bound: String(bound.bound_um)});
    tolerances.append(name, value);
  }
  gradeTolerances.replaceChildren(tolerances);
  const findings = document.createDocumentFragment();
  for (const finding of comparison?.findings ?? []) {
    const row = document.createElement("li");
    row.textContent = message("grade-finding-line", {
      size: finding.size, quantity: finding.quantity, difference: finding.difference_um,
      class: finding.class, owner: finding.owner,
    });
    findings.append(row);
  }
  gradeFindingRows.replaceChildren(findings);
  gradeFindings.hidden = !comparison?.findings.length;
}

function showExtremeChecks(report, message) {
  const grouped = new Map();
  for (const check of report?.checks ?? []) {
    if (!grouped.has(check.size)) grouped.set(check.size, []);
    grouped.get(check.size).push(check);
  }
  const sizes = document.createDocumentFragment();
  for (const [size, checks] of grouped) {
    const details = document.createElement("details");
    const summary = document.createElement("summary");
    const failed = checks.filter(({verdict}) => verdict === "fails").length;
    const open = checks.filter(({verdict}) => verdict === "no_limit").length;
    summary.textContent = message("grade-extremes-summary", {
      size, checks: String(checks.length), failed: String(failed), open: String(open),
    });
    const rows = document.createElement("dl");
    for (const check of checks) {
      const row = document.createElement("div");
      const name = document.createElement("dt");
      name.textContent = message("grade-check-line", {check: check.check, verdict: check.verdict});
      const detail = document.createElement("dd");
      detail.textContent = message("grade-check-detail", {class: check.class, detail: check.detail});
      row.append(name, detail);
      rows.append(row);
    }
    details.append(summary, rows);
    sizes.append(details);
  }
  extremeCheckReader.textContent = report?.through ? message("grade-reader", {reader: report.through}) : "";
  extremeSizeResults.replaceChildren(sizes);
  extremeChecks.hidden = !report?.through;
}

function showGradingResult(report, message) {
  const sizes = document.createDocumentFragment();
  for (const size of report?.sizes ?? []) {
    const details = document.createElement("details");
    const summary = document.createElement("summary");
    const defects = size.seams.filter(({finding}) => finding === "defect").length;
    const name = size.size;
    summary.textContent = report.equivalence
      ? message("grade-size-rebuilt", {size: name}) : message("grade-size-regenerated", {size: name});
    if (defects) summary.textContent = message("grade-size-defects", {size: name, count: String(defects)});
    if (size.conflicts?.length) summary.textContent = message("grade-size-conflicts", {
      size: name, count: String(size.conflicts.length),
    });
    const digest = document.createElement("p");
    digest.textContent = message("grade-size-digest", {digest: size.canonical_sha256});
    details.append(summary, digest);
    for (const conflict of size.conflicts ?? []) {
      const notice = document.createElement("p");
      notice.textContent = message("grade-conflict-line", {
        contour: conflict.contour, sample: conflict.at_sample, measured: conflict.here,
      });
      details.append(notice);
    }
    if (size.seams.length) {
      const findings = document.createElement("ul");
      for (const {seam, finding} of size.seams) {
        const row = document.createElement("li");
        row.textContent = message("grade-seam-line", {seam, finding});
        findings.append(row);
      }
      details.append(findings);
    } else {
      const noSeams = document.createElement("p");
      noSeams.textContent = message("grade-no-seams");
      details.append(noSeams);
    }
    sizes.append(details);
  }
  const revision = report?.revision;
  let title = "";
  if (report?.through) title = message("grade-extremes-result", {revision});
  else if (report?.equivalence) title = message("grade-rules-result", {revision});
  else if (report) title = message("grade-recipe-result", {revision});
  regenerationTitle.textContent = title;
  regenerationSizes.replaceChildren(sizes);
  regenerationResult.hidden = !report;
  showExtremeChecks(report, message);
  showGradeComparison(report?.equivalence, message);
}

pieceListButton.addEventListener("click", () => showProjectPanel(piecePanel.hidden ? piecePanel : null));
gradingButton.addEventListener("click", () => showProjectPanel(gradingPanel.hidden ? gradingPanel : null));

function clearDownload(link) {
  if (link.hidden) return;
  URL.revokeObjectURL(link.href);
  link.removeAttribute("href");
  link.hidden = true;
}

function clearExports() {
  clearDownload(exportFile);
  clearDownload(exportRecord);
  clearProductionCheck();
}

function clearQuotePack() {
  quotePackResult.hidden = true;
  quotePackResult.replaceChildren();
}

function clearQuoteDownloads() {
  clearDownload(quotePackJson);
  clearDownload(quotePackHtml);
  quotePackDownloads.hidden = true;
}

function configureProjectControls(message) {
  document.getElementById("open-project-folder-label").textContent = message("project-open-folder");
  document.getElementById("open-project-image-label").textContent = message("project-open-image");
  saveProject.textContent = message("project-save-image");
  openBrowserCopy.textContent = message("project-open-copy");
  saveBrowserCopy.textContent = message("project-save-copy");
  cancelOpening.textContent = message("project-cancel-opening");
  projectDownload.textContent = message("project-download-image");
  document.getElementById("project-name-label").textContent = message("project-name");
  document.getElementById("project-revision-label").textContent = message("project-revision");
  document.getElementById("piece-count-label").textContent = message("project-pieces");
}

function configurePieceControls(message) {
  pieceListButton.textContent = message("piece-list");
  document.getElementById("piece-name-heading").textContent = message("piece-name");
  document.getElementById("piece-size-heading").textContent = message("piece-size");
  pieceMirrorHeading.textContent = message("piece-mirror-source");
  document.getElementById("piece-cut-heading").textContent = message("piece-cut-quantity");
  document.getElementById("piece-layer-label").textContent = message("piece-layer");
  document.getElementById("piece-label-title").textContent = message("piece-draft-labels");
  pieceLabelEmpty.textContent = message("piece-labels-empty");
  document.getElementById("piece-cut-title").textContent = message("piece-cut-instructions");
  document.getElementById("piece-cut-copies-title").textContent = message("piece-cut-copies");
  document.getElementById("piece-material-title").textContent = message("piece-material-assignment");
  document.getElementById("piece-material-name-label").textContent = message("piece-material");
  document.getElementById("piece-material-revision-label").textContent = message("piece-material-revision");
  document.getElementById("piece-material-source-label").textContent = message("piece-material-source");
}

function configureGradingControls(message) {
  gradingButton.textContent = message("grade-heading");
  document.getElementById("grading-title").textContent = message("grade-heading");
  document.getElementById("grading-base-label").textContent = message("grade-base-size");
  gradingSizes.setAttribute("aria-label", message("grade-size-order"));
  regenerateSizes.textContent = message("grade-regenerate");
  gradeWithRules.textContent = message("grade-with-rules");
  checkExtremeSizes.textContent = message("grade-check-extremes");
  document.getElementById("graded-export-mode-label").textContent = message("grade-export-mode");
  document.getElementById("graded-mode-base-plus-rules").textContent = message("grade-mode-named");
  document.getElementById("graded-mode-embedded-rules").textContent = message("grade-mode-numbered");
  document.getElementById("graded-mode-all-contours").textContent = message("grade-mode-all");
  document.getElementById("prepare-graded-export").textContent = message("grade-prepare-export");
  document.getElementById("extreme-checks-title").textContent = message("grade-extremes-heading");
  document.getElementById("grade-comparison-title").textContent = message("grade-comparison-heading");
  document.getElementById("grade-tolerances-title").textContent = message("grade-tolerances-heading");
  document.getElementById("grade-findings-title").textContent = message("grade-findings-heading");
}

function configureProfileSetupControls(message) {
  profileButton.textContent = message("profile-heading");
  document.getElementById("profile-editor-title").textContent = message("profile-heading");
  document.getElementById("profile-setup-intro").textContent = message("profile-setup-intro");
  document.getElementById("preview-profile-setup").textContent = message("profile-setup-preview");
  saveProfileEdition.textContent = message("profile-setup-save");
  profileEditionsButton.textContent = message("profile-editions");
  document.getElementById("profile-edition-label").textContent = message("profile-editions-edition");
  document.getElementById("view-profile-edition").textContent = message("profile-editions-view");
  profileEditionEmpty.textContent = message("profile-editions-empty");
  profileEditionDiagnostics.setAttribute("aria-label", message("profile-editions-diagnostics"));
  savedProfilePreview.setAttribute("aria-label", message("profile-editions-saved"));
  profileUncertaintyButton.textContent = message("profile-uncertainty");
  profileUncertaintyPanel.setAttribute("aria-label", message("profile-uncertainty-region"));
  document.getElementById("profile-format-policy-title").textContent = message("profile-format-heading");
  profileFormatPolicyEmpty.textContent = message("profile-format-empty");
  document.getElementById("profile-format-policy-target-label").textContent = message("profile-format-target");
  document.getElementById("profile-format-policy-stage-label").textContent = message("profile-format-stage");
  document.getElementById("check-profile-format-policy").textContent = message("profile-format-check");
  profileFormatPolicyResult.setAttribute("aria-label", message("profile-format-result"));
}

function configureProfileParameterControls(message) {
  profileParameterButton.textContent = message("profile-parameter-edit");
  profileParameterPanel.setAttribute("aria-label", message("profile-parameter-region"));
  profileParameterEmpty.textContent = message("profile-parameter-empty");
  document.getElementById("profile-parameter-choice-label").textContent = message("profile-parameter-field");
  document.getElementById("profile-parameter-version-label").textContent = message("profile-change-edition");
  document.getElementById("profile-parameter-state-label").textContent = message("profile-parameter-state");
  document.getElementById("profile-parameter-known").textContent = message("profile-parameter-known");
  document.getElementById("profile-parameter-unknown").textContent = message("profile-review-unknown");
  document.getElementById("profile-parameter-assumed").textContent = message("profile-review-assumed");
  document.getElementById("profile-parameter-preference").textContent = message("profile-review-preference");
  profileParameterSolverChoice.textContent = message("profile-review-choice");
  document.getElementById("profile-parameter-domain-label").textContent = message("profile-uncertainty-allowed");
  document.getElementById("profile-parameter-domain-limit-label").textContent = message("profile-domain-limit");
  profileParameterDomainList.setAttribute("aria-label", message("profile-domain-order"));
  profileParameterDomainChoice.setAttribute("aria-label", message("profile-domain-value"));
  profileParameterDomainNumber.setAttribute("aria-label", message("profile-domain-number"));
  profileParameterDomainAdd.textContent = message("profile-domain-add");
  document.getElementById("profile-parameter-notch-shape-label").textContent = message("profile-notch-shape");
  document.getElementById("profile-parameter-notch-depth-label").textContent = message("profile-notch-depth");
  document.getElementById("profile-parameter-notch-width-label").textContent = message("profile-notch-width");
  document.getElementById("profile-parameter-notch-sample-label").textContent = message("profile-notch-sample");
  document.getElementById("profile-parameter-notch-sample-hint").textContent = message("profile-notch-sample-hint");
  document.getElementById("profile-parameter-pair-x-label").textContent = message("profile-shrinkage-x");
  document.getElementById("profile-parameter-pair-y-label").textContent = message("profile-shrinkage-y");
  document.getElementById("profile-parameter-effect-label").textContent = message("profile-uncertainty-effect");
  document.getElementById("profile-parameter-effect-project").textContent = message("profile-parameter-project-policy");
  document.getElementById("profile-parameter-effect-block-release").textContent = message("profile-parameter-block-release");
  document.getElementById("profile-parameter-effect-block-all").textContent = message("profile-parameter-block-all");
  document.getElementById("profile-parameter-source-label").textContent = message("profile-parameter-preference-source");
  document.getElementById("profile-parameter-clear-evidence-label").textContent = message("profile-parameter-clear-evidence");
  document.getElementById("preview-profile-parameter").textContent = message("profile-change-preview");
  profileChangePreview.setAttribute("aria-label", message("profile-change-proposed"));
  profileChangeChecks.setAttribute("aria-label", message("profile-change-checks"));
  saveProfileChange.textContent = message("profile-change-save");
}

function configureProfileTargetControls(message) {
  profileTargetButton.textContent = message("profile-target-edit");
  profileTargetPanel.setAttribute("aria-label", message("profile-target-region"));
  document.getElementById("profile-target-version-label").textContent = message("profile-change-edition");
  document.getElementById("profile-target-choices-label").textContent = message("profile-target-choices");
  document.getElementById("preview-profile-targets").textContent = message("profile-change-preview");
}

function configureProfileRuleControls(message) {
  profileRuleButton.textContent = message("profile-rule-order-edit");
  profileRulePanel.setAttribute("aria-label", message("profile-rule-order-region"));
  document.getElementById("profile-rule-version-label").textContent = message("profile-change-edition");
  document.getElementById("profile-rule-choices-label").textContent = message("profile-rule-order-keep");
  document.getElementById("preview-profile-rules").textContent = message("profile-change-preview");
}

function configureProfileRequirementControls(message) {
  profileRequirementButton.textContent = message("profile-requirement-add");
  profileRequirementPanel.setAttribute("aria-label", message("profile-requirement-region"));
  document.getElementById("profile-requirement-version-label").textContent = message("profile-change-edition");
  document.getElementById("profile-requirement-name-label").textContent = message("profile-requirement-name");
  document.getElementById("profile-requirement-field-label").textContent = message("profile-requirement-field");
  document.getElementById("profile-requirement-value-label").textContent = message("profile-requirement-value");
  document.getElementById("profile-requirement-comparison-label").textContent = message("profile-requirement-comparison");
  document.getElementById("profile-requirement-at-most").textContent = message("profile-requirement-at-most");
  document.getElementById("profile-requirement-at-least").textContent = message("profile-requirement-at-least");
  document.getElementById("profile-requirement-limit-label").textContent = message("profile-requirement-limit");
  document.getElementById("profile-requirement-scope-label").textContent = message("profile-requirement-scope");
  document.getElementById("profile-requirement-source-label").textContent = message("profile-requirement-source");
  document.getElementById("preview-profile-requirement").textContent = message("profile-change-preview");
}

function configureProfileCitationControls(message) {
  profileEvidenceButton.textContent = message("profile-citation-edit");
  profileEvidencePanel.setAttribute("aria-label", message("profile-citation-region"));
  document.getElementById("profile-evidence-field-label").textContent = message("profile-citation-field");
  profileEvidenceEmpty.textContent = message("profile-citation-empty");
  document.getElementById("profile-evidence-choices-label").textContent = message("profile-citation-choices");
  document.getElementById("profile-evidence-version-label").textContent = message("profile-change-edition");
  document.getElementById("preview-profile-citations").textContent = message("profile-change-preview");
}

function configureProfileObservationControls(message) {
  profileObservationButton.textContent = message("profile-observation-record");
  profileObservationPanel.setAttribute("aria-label", message("profile-observation-region"));
  document.getElementById("profile-observation-id-label").textContent = message("profile-observation-id");
  document.getElementById("profile-observation-field-label").textContent = message("profile-citation-field");
  document.getElementById("profile-observation-choice-label").textContent = message("profile-observation-value");
  document.getElementById("profile-observation-value-label").textContent = message("profile-observation-value");
  document.getElementById("profile-observation-receiver-label").textContent = message("profile-observation-receiver");
  document.getElementById("profile-observation-target-label").textContent = message("profile-evidence-target");
  document.getElementById("profile-observation-settings-label").textContent = message("profile-observation-settings");
  document.getElementById("profile-observation-artifacts-label").textContent = message("profile-observation-artifacts");
  document.getElementById("profile-observation-procedure-label").textContent = message("profile-evidence-procedure");
  document.getElementById("profile-observation-observer-label").textContent = message("profile-observation-observer");
  document.getElementById("profile-observation-date-label").textContent = message("profile-observation-date");
  document.getElementById("profile-observation-result-label").textContent = message("profile-observation-result");
  document.getElementById("profile-observation-result-placeholder").textContent = message("profile-observation-choose-result");
  document.getElementById("profile-observation-result-accepted").textContent = message("profile-evidence-accepted");
  document.getElementById("profile-observation-result-rejected").textContent = message("profile-evidence-rejected");
  document.getElementById("profile-observation-result-inconclusive").textContent = message("profile-evidence-inconclusive");
  document.getElementById("profile-observation-supersedes-label").textContent = message("profile-observation-supersedes-optional");
  document.getElementById("preview-profile-observation").textContent = message("profile-observation-preview");
  profileObservationPreview.setAttribute("aria-label", message("profile-observation-proposal"));
  saveProfileObservation.textContent = message("profile-observation-save");
}

function configureProfileWithdrawalControls(message) {
  profileWithdrawalButton.textContent = message("profile-withdrawal-record");
  profileWithdrawalPanel.setAttribute("aria-label", message("profile-withdrawal-region"));
  document.getElementById("profile-withdrawal-subject-label").textContent = message("profile-observation-id");
  document.getElementById("profile-withdrawal-id-label").textContent = message("profile-withdrawal-id");
  document.getElementById("profile-withdrawal-observer-label").textContent = message("profile-observation-observer");
  document.getElementById("profile-withdrawal-date-label").textContent = message("profile-observation-date");
  document.getElementById("profile-withdrawal-reason-label").textContent = message("profile-withdrawal-reason");
  document.getElementById("preview-profile-withdrawal").textContent = message("profile-withdrawal-preview");
  profileWithdrawalPreview.setAttribute("aria-label", message("profile-withdrawal-proposal"));
  saveProfileWithdrawal.textContent = message("profile-withdrawal-save");
}

function configureDraftExportControls(message) {
  document.getElementById("export-format-label").textContent = message("draft-export-format");
  document.getElementById("export-format-canonical").textContent = message("draft-pattern-json");
  document.getElementById("export-format-dxf").textContent = message("draft-dxf-cut");
  document.getElementById("export-format-profile-dxf").textContent = message("draft-profile-dxf");
  document.getElementById("export-format-profile-hpgl").textContent = message("draft-profile-hpgl");
  document.getElementById("export-format-profile-pdf").textContent = message("draft-profile-pdf");
  document.getElementById("export-format-a0").textContent = message("draft-pdf-a0");
  document.getElementById("export-format-a3").textContent = message("draft-pdf-a3");
  document.getElementById("export-format-a4").textContent = message("draft-pdf-a4");
  document.getElementById("export-profile-edition-label").textContent = message("draft-profile-edition");
  document.getElementById("export-notch-context-label").textContent = message("draft-notch-dimensions");
  document.getElementById("export-notch-none").textContent = message("draft-no-bound-notches");
  document.getElementById("export-notch-sample").textContent = message("draft-notch-sample");
  document.getElementById("export-notch-production").textContent = message("draft-notch-production");
  document.getElementById("export-roll-width-label").textContent = message("draft-roll-width");
  document.getElementById("export-paper-layout-label").textContent = message("draft-paper-layout");
  document.getElementById("export-paper-a0").textContent = message("draft-paper-a0");
  document.getElementById("export-paper-a0-tiled").textContent = message("draft-paper-a0-tiled");
  document.getElementById("export-paper-a3-tiled").textContent = message("draft-paper-a3-tiled");
  document.getElementById("export-paper-a4-tiled").textContent = message("draft-paper-a4-tiled");
  document.getElementById("export-profile-replace-label").textContent = message("draft-export-replace");
  exportProfileEmpty.textContent = message("draft-export-profile-empty");
  prepareExport.textContent = message("draft-prepare-export");
  exportRecord.textContent = message("draft-download-record");
  checkExportProduction.textContent = message("production-check");
  previewExportManifest.textContent = message("production-preview");
  prepareReleaseCandidate.textContent = message("candidate-prepare");
  releaseTargetControls.setAttribute("aria-label", message("candidate-targets"));
  prepareReleaseTargets.textContent = message("candidate-prepare-selected");
  candidateDownloads.setAttribute("aria-label", message("candidate-downloads"));
}

function configureViewportControls(message) {
  viewportControls.setAttribute("aria-label", message("viewport-controls"));
  document.getElementById("zoom-out").setAttribute("aria-label", message("viewport-zoom-out"));
  document.getElementById("zoom-in").setAttribute("aria-label", message("viewport-zoom-in"));
  document.getElementById("fit-pattern").textContent = message("viewport-fit");
  document.getElementById("measurement-unit-label").textContent = message("viewport-measure-in");
  stage.setAttribute("aria-label", message("viewport-region"));
  annotationLayer.setAttribute("aria-label", message("viewport-annotations"));
  backend.setAttribute("aria-label", message("viewport-backend"));
  empty.textContent = message("viewport-empty");
}

function viewportSelection(selected, message) {
  if (!selected) return "";
  const {piece} = selected;
  if (selected.kind === "piece") return message("viewport-cut-outline", {piece});
  if (selected.kind === "vertex") return message("viewport-cut-vertex", {piece});
  const length = selected.length_display;
  if (length == null) return message("viewport-cut-edge-unmeasured", {piece});
  return message("viewport-cut-edge", {piece, length});
}

function configureQuoteControls(message) {
  previewQuotePack.textContent = message("quote-preview");
  saveQuotePack.textContent = message("quote-save");
  document.getElementById("quote-order-heading").textContent = message("quote-order-heading");
  document.getElementById("quote-order-hint").textContent = message("quote-order-hint");
  quotePackResult.setAttribute("aria-label", message("quote-preview-region"));
  quotePackDownloads.setAttribute("aria-label", message("quote-download-region"));
  quotePackJson.textContent = message("quote-download-json");
  quotePackHtml.textContent = message("quote-download-html");
  previewQuotePack.hidden = false;
  saveQuotePack.hidden = false;
}

function quoteRows(rows) {
  const list = document.createElement("ul");
  for (const text of rows) {
    const row = document.createElement("li");
    row.textContent = text;
    list.append(row);
  }
  return list;
}

function showQuotePack(report, message) {
  const {title, context, blockers, sections} = quotePackDisplay(report, message);
  const heading = document.createElement("strong");
  heading.textContent = title;
  const issue = document.createElement("p");
  issue.textContent = context;
  quotePackResult.append(heading, issue);
  if (blockers.length) quotePackResult.append(quoteRows(blockers));
  for (const [label, rows] of sections) {
    const details = document.createElement("details");
    const summary = document.createElement("summary");
    summary.textContent = label;
    details.append(summary, quoteRows(rows));
    quotePackResult.append(details);
  }
  quotePackResult.hidden = false;
  quotePackResult.focus();
}

function clearProductionCheck() {
  exportProductionResult.hidden = true;
  exportProductionResult.replaceChildren();
  clearCandidateDownloads();
}

function clearCandidateDownloads() {
  for (const link of candidateDownloads.children) clearDownload(link);
  candidateDownloads.replaceChildren();
  candidateDownloads.hidden = true;
}

function clearGradedExports() {
  for (const link of gradedDownloads.children) clearDownload(link);
  gradedDownloads.replaceChildren();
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

function showCandidateDownloads(files, message) {
  try {
    for (const file of files) {
      const link = document.createElement("a");
      const relativePath = file.path.split("/").slice(2).join("/");
      const extension = relativePath.split(".").at(-1);
      const mime = {json: "application/json", pdf: "application/pdf"}[extension] ?? "application/octet-stream";
      link.textContent = message("download-file", {file: relativePath});
      offerExport(link, file, mime);
      candidateDownloads.append(link);
    }
  } catch (error) {
    clearCandidateDownloads();
    throw error;
  }
  candidateDownloads.hidden = false;
}

function createProjectWorker() {
  const worker = new Worker("engine.js");
  const requests = new Map();
  let nextId = 0;
  let stopped;

  function close(reason = "The project worker closed.") {
    stopped = new Error(reason);
    worker.terminate();
    for (const request of requests.values()) request.reject(stopped);
    requests.clear();
  }

  worker.onmessage = ({data}) => {
    const request = requests.get(data.id);
    if (!request) return;
    requests.delete(data.id);
    if (data.error !== undefined) request.reject(new Error(data.error));
    else request.resolve(data.result);
  };
  worker.onerror = () => close("The project worker could not run.");
  worker.onmessageerror = () => close("The project worker returned an unreadable response.");

  function request(command, input) {
    if (stopped) return Promise.reject(stopped);
    const id = ++nextId;
    return new Promise((resolve, reject) => {
      worker.postMessage({id, command, input});
      requests.set(id, {resolve, reject});
    });
  }

  return {close, request};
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

function openBrowserStorage(message) {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open("stitchcad-projects", 1);
    let blocked = false;
    request.onupgradeneeded = () => request.result.createObjectStore("images");
    request.onerror = () => reject(request.error);
    request.onblocked = () => {
      blocked = true;
      reject(new Error(message("project-storage-blocked")));
    };
    request.onsuccess = () => {
      if (blocked) request.result.close();
      else resolve(request.result);
    };
  });
}

async function browserImage(mode, command, message) {
  const database = await openBrowserStorage(message);
  try {
    return await new Promise((resolve, reject) => {
      const transaction = database.transaction("images", mode, {durability: "strict"});
      const request = command(transaction.objectStore("images"));
      transaction.oncomplete = () => resolve(request.result);
      transaction.onabort = () => reject(transaction.error ?? new Error(message("project-storage-aborted")));
    });
  } finally {
    database.close();
  }
}

async function start() {
  const [response, catalogue] = await Promise.all([fetch("sc_viewer.wasm"), fetch("en.ftl")]);
  if (!response.ok) throw new Error("The StitchCAD module could not be loaded.");
  if (!catalogue.ok) throw new Error("The English interface messages could not be loaded.");
  const pseudoPreview = document.documentElement.hasAttribute("data-pseudo-preview");
  const shellMessage = createShellMessage("en", globalThis.FluentBundle, await catalogue.text(), pseudoPreview);
  configureProjectControls(shellMessage);
  configurePieceControls(shellMessage);
  configureGradingControls(shellMessage);
  configureProfileSetupControls(shellMessage);
  configureProfileParameterControls(shellMessage);
  configureProfileTargetControls(shellMessage);
  configureProfileRuleControls(shellMessage);
  configureProfileRequirementControls(shellMessage);
  configureProfileCitationControls(shellMessage);
  configureProfileObservationControls(shellMessage);
  configureProfileWithdrawalControls(shellMessage);
  configureDraftExportControls(shellMessage);
  configureViewportControls(shellMessage);
  configureQuoteControls(shellMessage);
  const program = await WebAssembly.compileStreaming(response);
  const viewport = await createPatternViewport(stage, document.getElementById("surface"), annotationLayer,
    (name) => { backend.textContent = name; });
  const storageToken = new URLSearchParams(location.hash.slice(1)).get("storage");
  const browserStorage = await browserStorageAllowed(storageToken);
  let state = null;
  let active = null;
  let opening = null;
  let checkingProduction = null;
  let drag = null;
  let pieceChoices = new Map();
  let authoredPieceCount = null;
  const quoteOrderInputs = new Map();
  let currentPieceChoice;
  let cutPlanDiagnostic;
  let materialsDiagnostic;
  let profileSetup = null;
  let profileInputs = new Map();
  let invalidProfileInput = null;
  let reviewedProfile = null;
  let editionChoices = [];
  let exportEditions = [];
  const releaseTargets = new Map();
  let savedProfile = null;
  let parameterCatalog = null;
  const profileFormatOptions = new Map();
  let editableParameters = [];
  let parameterValueChoices = [];
  let parameterAllowedValues;
  let profilePenControls = [];
  let profileTargetInputs = [];
  let profileRuleRows = [];
  const requirementFields = new Map();
  let profileEvidenceRows = [];
  const observationFields = new Map();
  const observationResults = {
    accepted: shellMessage("profile-evidence-accepted"),
    rejected: shellMessage("profile-evidence-rejected"),
    inconclusive: shellMessage("profile-evidence-inconclusive"),
  };
  const observationStatuses = {
    active: shellMessage("profile-evidence-active"),
    superseded: shellMessage("profile-evidence-superseded"),
    revoked: shellMessage("profile-evidence-withdrawn"),
  };
  const observationBadges = {
    ...observationResults, conflicting: shellMessage("profile-evidence-conflicting"), revoked: observationStatuses.revoked,
  };
  let reviewedProfileChange = null;
  let reviewedObservation = null;
  let reviewedWithdrawal = null;

  function clearProfilePreview() {
    reviewedProfile = null;
    profilePreview.hidden = true;
    profilePreview.replaceChildren();
    saveProfileEdition.hidden = true;
    saveProfileEdition.disabled = true;
    savedProfileEdition.hidden = true;
    savedProfileEdition.textContent = "";
    profileDiagnostic.hidden = true;
    profileDiagnostic.textContent = "";
    invalidProfileInput?.removeAttribute("aria-invalid");
    invalidProfileInput?.removeAttribute("aria-errormessage");
    invalidProfileInput = null;
  }

  function clearSavedProfilePreview() {
    savedProfile = null;
    savedProfilePreview.hidden = true;
    savedProfilePreview.replaceChildren();
    profileUncertaintyButton.hidden = true;
    profileParameterButton.hidden = true;
    profileTargetButton.hidden = true;
    profileRuleButton.hidden = true;
    profileRequirementButton.hidden = true;
    profileEvidenceButton.hidden = true;
    profileObservationButton.hidden = true;
    profileWithdrawalButton.hidden = true;
    closeProfileEditors();
  }

  function closeProfileEditors() {
    closeProfileUncertainty();
    closeParameterEditor();
    closeTargetEditor();
    closeRuleEditor();
    closeRequirementEditor();
    closeEvidenceEditor();
    closeObservationEditor();
    closeWithdrawalEditor();
  }

  function closeProfileUncertainty() {
    profileUncertaintyButton.setAttribute("aria-expanded", "false");
    profileUncertaintyPanel.hidden = true;
    profileUncertaintyFields.replaceChildren();
    profileFormatOptions.clear();
    profileFormatPolicy.open = false;
    profileFormatPolicyForm.hidden = true;
    profileFormatPolicyControls.disabled = true;
    profileFormatPolicyEmpty.hidden = true;
    profileFormatPolicyTarget.replaceChildren();
    profileFormatPolicyStage.replaceChildren();
    clearProfileFormatPolicy();
  }

  function clearProfileFormatPolicy() {
    profileFormatPolicyResult.hidden = true;
    profileFormatPolicyResult.replaceChildren();
  }

  function chooseProfileFormatStage() {
    const available = profileFormatOptions.get(profileFormatPolicyTarget.value) ?? [];
    const selected = profileFormatPolicyStage.value;
    profileFormatPolicyStage.replaceChildren();
    for (const stage of available) {
      addSelectOption(profileFormatPolicyStage, stage, shellMessage("profile-format-stage-option", {stage}));
    }
    profileFormatPolicyStage.value = available.includes(selected) ? selected : available[0] ?? "";
    clearProfileFormatPolicy();
  }

  function showProfileFormatOptions(options) {
    for (const {target, stages} of options) {
      profileFormatOptions.set(target, stages);
      const label = parameterCatalog.artifact_targets.find(({value}) => value === target)?.label ?? target;
      addSelectOption(profileFormatPolicyTarget, target, label);
    }
    profileFormatPolicyForm.hidden = options.length === 0;
    profileFormatPolicyEmpty.hidden = options.length > 0;
    profileFormatPolicyTarget.value = options[0]?.target ?? "";
    chooseProfileFormatStage();
  }

  function showProfileFormatPolicy({format_fields: fields}) {
    const labels = new Map(parameterCatalog.parameters.map(({field, label}) => [field, label]));
    const list = document.createElement("ul");
    for (const {parameter, disposition, preference_badge: preferenceBadge, resolution} of fields) {
      const row = document.createElement("li");
      const title = document.createElement("strong");
      const label = labels.get(parameter.name) ?? parameter.name.replaceAll("_", " ");
      title.textContent = shellMessage("profile-format-field", {field: label, disposition});
      const details = [];
      if (Object.hasOwn(parameter, "value")) details.push([shellMessage("profile-uncertainty-value"), profileValueLabel(parameter.value, shellMessage)]);
      if (Object.hasOwn(parameter, "default")) details.push([shellMessage("profile-uncertainty-default"), profileValueLabel(parameter.default, shellMessage)]);
      if (resolution) details.push([shellMessage("profile-uncertainty-resolution"), shellMessage("profile-format-resolution", {resolution})]);
      const effect = artifactEffectLabel(parameter.artifact_effect, shellMessage);
      if (effect) details.push([shellMessage("profile-uncertainty-effect"), effect]);
      if (preferenceBadge) details.push([shellMessage("profile-review-preference"), shellMessage("profile-format-preference")]);
      row.append(title);
      if (details.length) row.append(evidenceDetails(details));
      const field = Array.from(profileUncertaintyFields.children).find(({dataset}) => dataset.field === parameter.name);
      if (field) {
        const inspect = document.createElement("button");
        inspect.type = "button";
        inspect.textContent = shellMessage("profile-format-inspect");
        inspect.setAttribute("aria-label", shellMessage("profile-format-inspect-field", {field: label}));
        inspect.addEventListener("click", () => {
          field.open = true;
          field.children[0].focus();
        });
        row.append(inspect);
      }
      list.append(row);
    }
    profileFormatPolicyResult.replaceChildren(list);
    profileFormatPolicyResult.hidden = false;
    profileFormatPolicyResult.focus();
  }

  function showProfileUncertainty({fields}) {
    const labels = new Map(parameterCatalog.parameters.map(({field, label}) => [field, label]));
    if (fields.length === 0) {
      const empty = document.createElement("p");
      empty.textContent = shellMessage("profile-uncertainty-empty");
      profileUncertaintyFields.append(empty);
    }
    for (const {parameter, evidence_scopes: scopes} of fields) {
      const details = document.createElement("details");
      details.className = "profile-uncertainty-field";
      details.dataset.field = parameter.name;
      details.open = parameter.state === "unknown";
      const summary = document.createElement("summary");
      const label = labels.get(parameter.name) ?? parameter.name.replaceAll("_", " ");
      summary.textContent = shellMessage("profile-uncertainty-field", {field: label, state: parameter.state});
      details.append(summary);
      const rows = [];
      if (Object.hasOwn(parameter, "value")) rows.push([shellMessage("profile-uncertainty-value"), profileValueLabel(parameter.value, shellMessage)]);
      if (Object.hasOwn(parameter, "default")) rows.push([shellMessage("profile-uncertainty-default"), profileValueLabel(parameter.default, shellMessage)]);
      if (parameter.domain?.length) rows.push([shellMessage("profile-uncertainty-allowed"), profileValueLabel(parameter.domain, shellMessage)]);
      if (parameter.resolve === "ask_human") rows.push([shellMessage("profile-uncertainty-resolution"), shellMessage("profile-uncertainty-ask")]);
      const effect = artifactEffectLabel(parameter.artifact_effect, shellMessage);
      if (effect) rows.push([shellMessage("profile-uncertainty-effect"), effect]);
      if (parameter.provenance) rows.push([shellMessage("profile-uncertainty-provenance"), parameter.provenance]);
      if (parameter.evidence?.length) rows.push([shellMessage("profile-uncertainty-citations"), parameter.evidence.join(", ")]);
      if (rows.length) details.append(evidenceDetails(rows));
      if (scopes.length === 0) {
        const empty = document.createElement("p");
        empty.textContent = shellMessage("profile-uncertainty-no-observations");
        details.append(empty);
      }
      for (const scope of scopes) details.append(showObservedClaim(scope));
      profileUncertaintyFields.append(details);
    }
  }

  function showObservedClaim({scope, badge, matches_value: matchesValue, observations}) {
    const {claim, system, target, import_settings: settings, artifact_hashes: hashes, procedure} = scope;
    const details = document.createElement("details");
    const summary = document.createElement("summary");
    summary.textContent = shellMessage("profile-evidence-claim", {
      badge: observationBadges[badge], value: profileValueLabel(claim.value, shellMessage),
      vendor: system.vendor, product: system.product, version: system.version,
    });
    const targetLabel = parameterCatalog.artifact_targets.find(({value}) => value === target)?.label ?? target;
    const rows = [
      [shellMessage("profile-evidence-edition"), claim.content_version],
      [shellMessage("profile-evidence-matches"), matchesValue ? shellMessage("profile-evidence-yes") : shellMessage("profile-evidence-no")],
      [shellMessage("profile-evidence-target"), targetLabel],
      [shellMessage("profile-evidence-import"), JSON.stringify(settings)],
      [shellMessage("production-artifact-digests"),
        Object.entries(hashes).map(([file, digest]) => file + " · " + digest).join("\n"), "profile-observation-digests"],
      [shellMessage("profile-evidence-procedure"), procedure],
    ];
    const records = document.createElement("ul");
    records.setAttribute("aria-label", shellMessage("profile-evidence-observations"));
    for (const {id, status, result, observer, date} of observations) {
      const row = document.createElement("li");
      row.textContent = [id, observationStatuses[status], observationResults[result], observer, date].join(" · ");
      records.append(row);
    }
    details.append(summary, evidenceDetails(rows), records);
    return details;
  }

  function clearProfileChange() {
    reviewedProfileChange = null;
    saveProfileChange.hidden = true;
    saveProfileChange.disabled = true;
    profileChangePreview.hidden = true;
    profileChangePreview.replaceChildren();
    profileChangeChecks.hidden = true;
    profileChangeChecks.replaceChildren();
  }

  function closeParameterEditor() {
    editableParameters = [];
    parameterValueChoices = [];
    parameterAllowedValues = undefined;
    profilePenControls = [];
    profileParameterPanel.hidden = true;
    profileParameterForm.hidden = true;
    profileParameterEmpty.hidden = true;
    profileParameterButton.setAttribute("aria-expanded", "false");
    profileParameterVersion.value = "";
    clearProfileChange();
  }

  function closeTargetEditor() {
    profileTargetInputs = [];
    profileTargetFields.replaceChildren();
    profileTargetControls.disabled = true;
    profileTargetPanel.hidden = true;
    profileTargetButton.setAttribute("aria-expanded", "false");
    profileTargetVersion.value = "";
    clearProfileChange();
  }

  function closeRuleEditor() {
    profileRuleRows = [];
    profileRuleList.replaceChildren();
    profileRuleControls.disabled = true;
    profileRulePanel.hidden = true;
    profileRuleButton.setAttribute("aria-expanded", "false");
    profileRuleVersion.value = "";
    clearProfileChange();
  }

  function closeRequirementEditor() {
    requirementFields.clear();
    profileRequirementControls.disabled = true;
    profileRequirementPanel.hidden = true;
    profileRequirementButton.setAttribute("aria-expanded", "false");
    profileRequirementVersion.value = "";
    profileRequirementId.value = "";
    profileRequirementSource.value = "";
    clearProfileChange();
  }

  function clearEvidenceChoices() {
    profileEvidenceRows = [];
    profileEvidenceList.replaceChildren();
    profileEvidenceEmpty.hidden = true;
    profileEvidenceChange.hidden = true;
    profileEvidenceChange.disabled = true;
    clearProfileChange();
  }

  function closeEvidenceEditor() {
    profileEvidenceControls.disabled = true;
    profileEvidencePanel.hidden = true;
    profileEvidenceButton.setAttribute("aria-expanded", "false");
    profileEvidenceField.replaceChildren();
    profileEvidenceVersion.value = "";
    clearEvidenceChoices();
  }

  function showEvidenceChoices(observations, citations) {
    const cited = new Set(citations);
    for (const [index, {observation, status}] of observations.entries()) {
      const {id, claim, system, target, observer, date, procedure, result} = observation;
      const row = document.createElement("li");
      const label = document.createElement("label");
      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.checked = cited.has(id);
      const description = document.createElement("small");
      description.id = "profile-observation-" + index;
      description.textContent = shellMessage("profile-citation-observation", {
        status, result, value: profileValueLabel(claim.value, shellMessage),
        receiver: [system.vendor, system.product, system.version].join(" "), target, observer, date, procedure,
      });
      checkbox.setAttribute("aria-describedby", description.id);
      const name = document.createElement("span");
      name.textContent = id;
      label.append(checkbox, name);
      row.append(label, description);
      if (status === "active") {
        const withdraw = document.createElement("button");
        withdraw.type = "button";
        withdraw.textContent = shellMessage("profile-citation-withdraw");
        withdraw.setAttribute("aria-label", shellMessage("profile-citation-withdraw-observation", {id}));
        withdraw.addEventListener("click", () => openWithdrawalEditor(id));
        row.append(withdraw);
      }
      profileEvidenceList.append(row);
      profileEvidenceRows.push({id, checkbox});
    }
    const empty = observations.length === 0;
    profileEvidenceEmpty.hidden = !empty;
    profileEvidenceChange.hidden = empty;
    profileEvidenceChange.disabled = empty;
  }

  function clearObservationPreview() {
    reviewedObservation = null;
    profileObservationPreview.hidden = true;
    profileObservationPreview.replaceChildren();
    saveProfileObservation.hidden = true;
    saveProfileObservation.disabled = true;
  }

  function showObservationValue() {
    const field = observationFields.get(profileObservationField.value);
    const choices = field?.choices ?? [];
    const useChoice = choices.length > 0;
    profileObservationChoiceRow.hidden = !useChoice;
    profileObservationChoice.disabled = !useChoice;
    profileObservationChoice.replaceChildren();
    addSelectOption(profileObservationChoice, "", shellMessage("profile-parameter-choose-value")).disabled = true;
    for (const [index, {label}] of choices.entries()) addSelectOption(profileObservationChoice, String(index), label);
    profileObservationChoice.value = "";
    const useText = field !== undefined && !useChoice;
    profileObservationValueRow.hidden = !useText;
    profileObservationValue.disabled = !useText;
    profileObservationValue.value = "";
    profileObservationValueHint.textContent = {
      f32: shellMessage("profile-observation-hint-length"),
      vec2f: shellMessage("profile-observation-hint-pair"),
      notch_spec: shellMessage("profile-observation-hint-notch"),
      pen_map: shellMessage("profile-observation-hint-pens"),
    }[field?.kind] ?? "";
    clearObservationPreview();
  }

  function closeObservationEditor() {
    observationFields.clear();
    profileObservationControls.disabled = true;
    profileObservationPanel.hidden = true;
    profileObservationButton.setAttribute("aria-expanded", "false");
    profileObservationForm.reset();
    profileObservationField.replaceChildren();
    profileObservationTarget.replaceChildren();
    showObservationValue();
  }

  function observationDetails(observation, field) {
    const {claim, system, target, observer, date, procedure, result, supersedes} = observation;
    const targetLabel = parameterCatalog?.artifact_targets.find(({value}) => value === target)?.label ?? target;
    const observed = field?.choices.find(({value}) => value === claim.value)?.label ?? profileValueLabel(claim.value, shellMessage);
    const rows = [
      [shellMessage("profile-editions-edition"), claim.profile_id + " · " + claim.content_version],
      [shellMessage("profile-citation-field"), field?.label ?? claim.parameter.replaceAll("_", " ")],
      [shellMessage("profile-observation-value"), observed],
      [shellMessage("profile-evidence-receiver"), [system.vendor, system.product, system.version].join(" ")],
      [shellMessage("profile-evidence-target"), targetLabel],
      [shellMessage("profile-evidence-import"), JSON.stringify(observation.import_settings)],
      [shellMessage("production-artifact-digests"),
        Object.entries(observation.artifact_hashes).map(([file, digest]) => file + " · " + digest).join("\n"), "profile-observation-digests"],
      [shellMessage("profile-evidence-procedure"), procedure],
      [shellMessage("profile-observation-observer"), observer],
      [shellMessage("profile-observation-date"), date],
      [shellMessage("profile-observation-result"), observationResults[result]],
    ];
    if (supersedes) rows.push([shellMessage("profile-observation-supersedes"), supersedes]);
    return rows;
  }

  function evidenceDetails(rows) {
    const details = document.createElement("dl");
    for (const [name, value, className] of rows) {
      const label = document.createElement("dt");
      label.textContent = name;
      const answer = document.createElement("dd");
      answer.textContent = value;
      if (className) answer.classList.add(className);
      details.append(label, answer);
    }
    return details;
  }

  function showEvidenceReview(panel, heading, rows) {
    const title = document.createElement("h3");
    title.textContent = heading;
    panel.replaceChildren(title, evidenceDetails(rows));
    panel.hidden = false;
  }

  function clearWithdrawalPreview() {
    reviewedWithdrawal = null;
    profileWithdrawalPreview.hidden = true;
    profileWithdrawalPreview.replaceChildren();
    saveProfileWithdrawal.hidden = true;
    saveProfileWithdrawal.disabled = true;
  }

  function closeWithdrawalEditor() {
    profileWithdrawalControls.disabled = true;
    profileWithdrawalPanel.hidden = true;
    profileWithdrawalButton.setAttribute("aria-expanded", "false");
    profileWithdrawalForm.reset();
    clearWithdrawalPreview();
  }

  function openWithdrawalEditor(subject = "") {
    if (profileWithdrawalButton.disabled || profileWithdrawalButton.hidden) return;
    closeProfileEditors();
    profileWithdrawalPanel.hidden = false;
    profileWithdrawalControls.disabled = false;
    profileWithdrawalButton.setAttribute("aria-expanded", "true");
    profileWithdrawalSubject.value = subject;
    profileWithdrawalSubject.focus();
  }

  function showRequirementValue() {
    const field = requirementFields.get(profileRequirementField.value);
    const length = field?.kind === "f32";
    profileRequirementChoiceRow.hidden = length;
    profileRequirementValue.disabled = length;
    profileRequirementRelationRow.hidden = !length;
    profileRequirementRelation.disabled = !length;
    profileRequirementLimitRow.hidden = !length;
    profileRequirementLimit.disabled = !length;
    profileRequirementRelation.value = "at_most";
    profileRequirementLimit.value = "";
    profileRequirementValue.replaceChildren();
    addSelectOption(profileRequirementValue, "", shellMessage("profile-parameter-choose-value"));
    for (const [index, {label}] of (field?.choices ?? []).entries()) {
      addSelectOption(profileRequirementValue, String(index), label);
    }
    profileRequirementValue.value = "";
    clearProfileChange();
  }

  function loadRequirementFields() {
    const savedFields = new Map(savedProfile.parameters.map((parameter) => [parameter.name, parameter]));
    profileRequirementField.replaceChildren();
    for (const {field, label, kind, choices} of parameterCatalog.parameters) {
      const parameter = savedFields.get(field);
      if (!parameter || (kind !== "f32" && choices.length === 0)) continue;
      const allowed = kind !== "f32" && parameter.domain?.length
        ? parameter.domain.map((value) => choices.find((choice) => choice.value === value)).filter(Boolean)
        : choices;
      requirementFields.set(field, {kind, choices: allowed});
      addSelectOption(profileRequirementField, field, label);
    }
    profileRequirementField.value = profileRequirementField.children[0]?.value ?? "";
    showRequirementValue();
    profileRequirementTarget.replaceChildren();
    addSelectOption(profileRequirementTarget, "", shellMessage("profile-requirement-whole"));
    for (const value of savedProfile.accepts) {
      const label = parameterCatalog.artifact_targets.find((target) => target.value === value)?.label;
      addSelectOption(profileRequirementTarget, value, label ?? value);
    }
    profileRequirementTarget.value = "";
  }

  function showRuleRows() {
    profileRuleRows.forEach(({earlier, later}, index) => {
      earlier.disabled = index === 0;
      later.disabled = index === profileRuleRows.length - 1;
    });
    profileRuleList.replaceChildren(...profileRuleRows.map(({row}) => row));
  }

  function loadRuleRows() {
    profileRuleRows = savedProfile.constraints_ast.map(({id}) => {
      const row = document.createElement("li");
      const label = document.createElement("label");
      const keep = document.createElement("input");
      const caption = document.createElement("span");
      keep.type = "checkbox";
      keep.checked = true;
      caption.textContent = id;
      label.append(keep, caption);
      row.append(label);
      const explanation = ruleExplanation(savedProfile.rule_explanations, id);
      if (explanation) {
        const text = document.createElement("small");
        text.textContent = explanation;
        row.append(text);
      }
      const actions = document.createElement("div");
      actions.className = "rule-actions";
      const move = (offset, caption, accessibleLabel) => {
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = caption;
        button.setAttribute("aria-label", accessibleLabel);
        button.addEventListener("click", () => {
          if (profileRuleControls.disabled || button.disabled) return;
          const index = profileRuleRows.indexOf(entry);
          const next = index + offset;
          [profileRuleRows[index], profileRuleRows[next]] = [profileRuleRows[next], entry];
          clearProfileChange();
          showRuleRows();
          (button.disabled ? (offset < 0 ? entry.later : entry.earlier) : button).focus();
        });
        return button;
      };
      const earlier = move(-1, shellMessage("profile-rule-order-earlier"),
        shellMessage("profile-rule-order-move-earlier", {rule: id}));
      const later = move(1, shellMessage("profile-rule-order-later"),
        shellMessage("profile-rule-order-move-later", {rule: id}));
      const entry = {id, row, keep, earlier, later};
      actions.append(entry.earlier, entry.later);
      row.append(actions);
      return entry;
    });
    showRuleRows();
  }

  function loadTargetFields() {
    const accepted = new Set(savedProfile.accepts);
    const labels = new Map(parameterCatalog.artifact_targets.map(({value, label}) => [value, label]));
    const choices = new Set([...accepted, ...labels.keys()]);
    const rows = document.createDocumentFragment();
    profileTargetInputs = Array.from(choices, (choice) => {
      const label = document.createElement("label");
      const input = document.createElement("input");
      const caption = document.createElement("span");
      input.type = "checkbox";
      input.checked = accepted.has(choice);
      caption.textContent = labels.get(choice) ?? choice;
      label.append(input, caption);
      rows.append(label);
      return [choice, input];
    });
    profileTargetFields.replaceChildren(rows);
  }

  function showNotchParameter(value, label, unknown) {
    profileParameterNotchLabel.textContent = label;
    profileNotchControls.code.replaceChildren();
    const emptyLabel = unknown ? shellMessage("profile-notch-choose-default") : shellMessage("profile-notch-choose");
    addSelectOption(profileNotchControls.code, "", emptyLabel).disabled = !unknown;
    for (const shape of parameterCatalog.notch_shapes) {
      addSelectOption(profileNotchControls.code, shape.value, shape.label);
    }
    for (const [field, control] of Object.entries(profileNotchControls)) {
      control.value = value?.[field] ?? "";
      control.required = !unknown && field !== "width_mm";
    }
  }

  function showPenParameter(value, label) {
    profileParameterPensLabel.textContent = label;
    const rows = document.createDocumentFragment();
    profilePenControls = parameterCatalog.pen_functions.map(({value: field, label: caption}) => {
      const row = document.createElement("label");
      row.textContent = caption;
      const input = document.createElement("input");
      input.inputMode = "numeric";
      input.autocomplete = "off";
      input.value = value?.[field] ?? "";
      row.append(input);
      rows.append(row);
      return [field, input];
    });
    profileParameterPenFields.replaceChildren(rows);
  }

  function showAllowedValues(spec) {
    const editable = spec.permits_domain;
    const numeric = spec.kind === "f32";
    profileParameterDomain.hidden = !editable;
    profileParameterDomain.disabled = !editable;
    if (!editable) return;
    profileParameterDomainLimitRow.hidden = spec.requires_domain;
    profileParameterDomainLimit.checked = parameterAllowedValues !== undefined;
    profileParameterDomainLimit.disabled = spec.requires_domain;
    profileParameterDomainList.replaceChildren();
    profileParameterDomainChoice.replaceChildren();
    profileParameterDomainList.hidden = parameterAllowedValues === undefined;
    profileParameterDomainAddRow.hidden = true;
    profileParameterDomainChoice.hidden = numeric;
    profileParameterDomainChoice.disabled = true;
    profileParameterDomainNumber.hidden = !numeric;
    profileParameterDomainNumber.disabled = true;
    profileParameterDomainAdd.disabled = true;
    if (parameterAllowedValues === undefined) return;

    for (const [index, value] of parameterAllowedValues.entries()) {
      const label = numeric ? profileValueLabel(value, shellMessage) : spec.choices.find((choice) => choice.value === value).label;
      const row = document.createElement("li");
      row.textContent = label;
      row.tabIndex = -1;
      const actions = document.createElement("span");
      for (const [caption, accessibleLabel, offset] of [
        [shellMessage("profile-domain-earlier"), shellMessage("profile-domain-move-earlier", {value: label}), -1],
        [shellMessage("profile-domain-later"), shellMessage("profile-domain-move-later", {value: label}), 1],
        [shellMessage("profile-domain-remove"), shellMessage("profile-domain-remove-value", {value: label}), 0],
      ]) {
        const destination = index + offset;
        const button = document.createElement("button");
        button.textContent = caption;
        button.type = "button";
        button.setAttribute("aria-label", accessibleLabel);
        button.disabled = offset === 0 ? !numeric && parameterAllowedValues.length === 1
          : destination < 0 || destination >= parameterAllowedValues.length;
        button.addEventListener("click", () => {
          if (button.disabled || profileParameterControls.disabled) return;
          const next = parameterAllowedValues.slice();
          next.splice(index, 1);
          if (offset !== 0) next.splice(destination, 0, value);
          updateAllowedValues(spec, next);
          const row = profileParameterDomainList.children[Math.min(destination, next.length - 1)];
          (row ?? profileParameterDomainNumber).focus();
        });
        actions.append(button);
      }
      row.append(actions);
      profileParameterDomainList.append(row);
    }

    if (numeric) {
      profileParameterDomainAddRow.hidden = false;
      profileParameterDomainNumber.disabled = false;
      profileParameterDomainAdd.disabled = false;
      return;
    }

    for (const [index, {value, label}] of spec.choices.entries()) {
      if (!parameterAllowedValues.includes(value)) {
        addSelectOption(profileParameterDomainChoice, String(index), label);
      }
    }
    const first = profileParameterDomainChoice.children[0];
    profileParameterDomainAddRow.hidden = first === undefined;
    profileParameterDomainChoice.disabled = first === undefined;
    profileParameterDomainAdd.disabled = first === undefined;
    if (first) profileParameterDomainChoice.value = first.value;
  }

  function updateAllowedValues(spec, next) {
    const selected = readProfileParameterValue();
    parameterAllowedValues = next;
    showAllowedValues(spec);
    showParameterValue(selected);
  }

  function showParameterOptions(spec, domain, unknown, value) {
    if (spec.kind === "f32") {
      parameterValueChoices = domain.map((value) => ({label: profileValueLabel(value, shellMessage), value}));
    } else {
      parameterValueChoices = domain.length === 0 ? spec.choices
        : domain.map((value) => spec.choices.find((choice) => choice.value === value));
    }
    profileParameterOption.replaceChildren();
    const emptyLabel = unknown ? shellMessage("profile-parameter-no-default") : shellMessage("profile-parameter-choose-value");
    addSelectOption(profileParameterOption, "", emptyLabel).disabled = !unknown;
    for (const [index, choice] of parameterValueChoices.entries()) {
      addSelectOption(profileParameterOption, String(index), choice.label);
    }
    const index = parameterValueChoices.findIndex((choice) => choice.value === value);
    profileParameterOption.value = index < 0 ? "" : String(index);
  }

  function showParameterValue(value) {
    const entry = editableParameters[profileParameterChoice.value];
    if (!entry) return;
    const { spec } = entry;
    const state = profileParameterState.value;
    const unknown = state === "unknown";
    const canEnterValue = state !== "choice";
    const domain = parameterAllowedValues ?? [];
    profileParameterSolverChoice.disabled = spec.kind !== "bool" && domain.length === 0;
    const numeric = spec.kind === "f32";
    const showNumber = canEnterValue && numeric && domain.length === 0;
    const showNotch = canEnterValue && spec.kind === "notch_spec";
    const showPair = canEnterValue && spec.kind === "vec2f";
    const showPens = canEnterValue && spec.kind === "pen_map";
    const showOption = canEnterValue && !showNumber && !showNotch && !showPair && !showPens;
    profileParameterOptionRow.hidden = !showOption;
    profileParameterOption.required = showOption && !unknown;
    profileParameterNumberRow.hidden = !showNumber;
    profileParameterNumber.required = showNumber && !unknown;
    const label = unknown ? shellMessage("profile-uncertainty-default") : shellMessage("profile-uncertainty-value");
    profileParameterOptionLabel.textContent = label;
    profileParameterNumberLabel.textContent = label;
    profileParameterNotch.hidden = !showNotch;
    profileParameterNotch.disabled = !showNotch;
    if (showNotch) showNotchParameter(value, label, unknown);
    profileParameterPair.hidden = !showPair;
    profileParameterPair.disabled = !showPair;
    if (showPair) {
      profileParameterPairLabel.textContent = label;
      for (const [index, input] of profilePairInputs.entries()) {
        input.value = value?.[index] ?? "";
        input.required = !unknown;
      }
    }
    profileParameterPens.hidden = !showPens;
    profileParameterPens.disabled = !showPens;
    if (showPens) showPenParameter(value, label);
    profileParameterNumber.value = showNumber && value !== undefined ? profileValueLabel(value, shellMessage) : "";
    showParameterOptions(spec, domain, unknown, value);
    profileParameterEffectRow.hidden = !unknown;
    profileParameterSourceRow.hidden = state !== "preference";
    profileParameterSource.required = state === "preference";
    clearProfileChange();
  }

  function showSavedParameterAnswer() {
    const entry = editableParameters[profileParameterChoice.value];
    if (!entry) return;
    const { default: offered, value } = entry.parameter;
    showParameterValue(profileParameterState.value === "unknown" ? offered : value);
  }

  function selectEditableParameter() {
    const entry = editableParameters[profileParameterChoice.value];
    if (!entry) return;
    const { parameter, spec } = entry;
    parameterAllowedValues = spec.permits_domain ? parameter.domain : undefined;
    profileParameterDomainNumber.value = "";
    showAllowedValues(spec);
    profileParameterHint.textContent = spec.hint;
    profileParameterState.value = parameter.state;
    profileParameterEffect.value = parameter.artifact_effect ?? "";
    profileParameterSource.value = parameter.provenance ?? "";
    profileParameterEvidenceRow.hidden = !(parameter.evidence?.length);
    profileParameterClearEvidence.checked = false;
    showSavedParameterAnswer();
  }

  function loadEditableParameters() {
    const saved = new Map(savedProfile.parameters.map((parameter) => [parameter.name, parameter]));
    const existing = [];
    const additions = [];
    for (const spec of parameterCatalog.parameters) {
      const parameter = saved.get(spec.field);
      if (parameter) {
        existing.push({parameter, spec});
      } else {
        const draft = {name: spec.field, type: spec.kind, state: "unknown"};
        if (spec.requires_domain) draft.domain = spec.choices.map(({value}) => value);
        if (spec.transformation_stage) draft.transformation_stage = spec.transformation_stage;
        additions.push({parameter: draft, spec});
      }
    }
    editableParameters = [];
    profileParameterChoice.replaceChildren();
    for (const [label, entries] of [
      [shellMessage("profile-parameter-saved"), existing], [shellMessage("profile-parameter-add"), additions],
    ]) {
      if (entries.length === 0) continue;
      const group = document.createElement("optgroup");
      group.label = label;
      for (const entry of entries) {
        addSelectOption(group, String(editableParameters.length), entry.spec.label);
        editableParameters.push(entry);
      }
      profileParameterChoice.append(group);
    }
    profileParameterForm.hidden = editableParameters.length === 0;
    profileParameterEmpty.hidden = editableParameters.length > 0;
    if (editableParameters.length > 0) {
      profileParameterChoice.value = "0";
      selectEditableParameter();
    }
  }

  function readParameterFields(controls) {
    const entries = controls.map(([field, control]) => [field, control.value.trim()])
      .filter(([, value]) => value !== "");
    return entries.length === 0 ? undefined : Object.fromEntries(entries);
  }

  function readProfileParameterValue() {
    if (!profileParameterPair.hidden) {
      const pair = profilePairInputs.map((input) => input.value.trim());
      return pair.some((value) => value !== "") ? pair : undefined;
    }
    if (!profileParameterNotch.hidden) {
      return readParameterFields(Object.entries(profileNotchControls));
    }
    if (!profileParameterPens.hidden) return readParameterFields(profilePenControls);
    if (!profileParameterNumberRow.hidden) return profileParameterNumber.value.trim() || undefined;
    return parameterValueChoices[profileParameterOption.value]?.value;
  }

  function clearProfileEditions() {
    editionChoices = [];
    profileEditionChoice.replaceChildren();
    profileEditionEmpty.hidden = true;
    profileEditionForm.hidden = true;
    profileEditionDiagnostics.hidden = true;
    profileEditionDiagnostics.replaceChildren();
    clearSavedProfilePreview();
  }

  async function loadProfileEditions() {
    clearProfileEditions();
    clearProductionCheck();
    const {editions, diagnostics} = await active.request("list_profile_editions");
    if (!exportProfileSettings.hidden) showExportEditions(editions);
    editionChoices = editions;
    if (editions.length > 0) {
      const choose = document.createElement("option");
      choose.value = "";
      choose.disabled = true;
      choose.textContent = shellMessage("draft-choose-edition");
      profileEditionChoice.append(choose);
      for (const [index, edition] of editions.entries()) {
        const option = document.createElement("option");
        option.value = String(index);
        option.textContent = shellMessage("draft-edition-choice", {profile: edition.profile_id, version: edition.content_version});
        profileEditionChoice.append(option);
      }
      profileEditionChoice.value = "";
      profileEditionForm.hidden = false;
    }
    for (const {path, message} of diagnostics) {
      const issue = document.createElement("li");
      issue.textContent = path + " · " + message;
      profileEditionDiagnostics.append(issue);
    }
    profileEditionDiagnostics.hidden = diagnostics.length === 0;
    profileEditionEmpty.hidden = editions.length > 0;
  }

  function showExportEditions(editions) {
    const previous = exportProfileEdition.value;
    exportEditions = editions;
    exportProfileEdition.replaceChildren();
    addSelectOption(exportProfileEdition, "", shellMessage("draft-choose-edition"));
    for (const edition of editions) {
      addSelectOption(exportProfileEdition, edition.path, shellMessage("draft-edition-choice", {
        profile: edition.profile_id, version: edition.content_version,
      }));
    }
    exportProfileEdition.value = editions.some(({path}) => path === previous) ? previous : "";
    exportProfileEmpty.hidden = editions.length > 0;
  }

  function resetExportProfileSettings() {
    exportProfileSettings.hidden = !formats.get(exportFormat.value)?.target;
    exportProfileSettings.disabled = exportProfileSettings.hidden;
    setProductionButtons(true);
    exportRollSettings.hidden = exportFormat.value !== "profile-hpgl";
    exportRollWidth.disabled = exportRollSettings.hidden;
    exportPaperSettings.hidden = exportFormat.value !== "profile-pdf";
    exportPaperLayout.disabled = exportPaperSettings.hidden;
    showExportEditions([]);
    exportProfileEmpty.hidden = true;
    exportNotchContext.value = "";
    exportPaperLayout.value = "a0";
    exportRollWidth.value = "";
    exportRollWidth.removeAttribute("aria-invalid");
    exportProfileReplace.checked = false;
  }

  function setProductionButtons(disabled) {
    for (const button of [checkExportProduction, previewExportManifest, prepareReleaseCandidate, addReleaseTarget]) {
      button.hidden = exportProfileSettings.hidden;
      button.disabled = button.hidden || disabled;
    }
    const target = formats.get(exportFormat.value)?.target;
    addReleaseTarget.textContent = releaseTargets.has(target) ? shellMessage("candidate-update") : shellMessage("candidate-add");
  }

  function showReleaseTargets() {
    releaseTargetList.replaceChildren();
    for (const [target, {label, description}] of releaseTargets) {
      const row = document.createElement("li");
      const text = document.createElement("span");
      text.textContent = description;
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = shellMessage("candidate-remove");
      remove.setAttribute("aria-label", shellMessage("candidate-remove-target", {format: label}));
      remove.addEventListener("click", () => {
        if (releaseTargetControls.disabled) return;
        releaseTargets.delete(target);
        clearProductionCheck();
        showReleaseTargets();
        setProductionButtons(prepareExport.disabled);
        if (releaseTargetControls.hidden) (addReleaseTarget.hidden ? exportFormat : addReleaseTarget).focus();
        else prepareReleaseTargets.focus();
      });
      row.append(text, remove);
      releaseTargetList.append(row);
    }
    releaseTargetControls.hidden = releaseTargets.size === 0;
    releaseTargetControls.disabled = releaseTargetControls.hidden;
  }

  function profileExportSettings(format) {
    const edition = exportEditions.find(({path}) => path === exportProfileEdition.value);
    if (!edition) return null;
    const settings = {factory_profile: edition};
    if (format === "profile_hpgl_draft") {
      const millimetres = /^(\d*)(?:\.(\d{1,3}))?$/.exec(exportRollWidth.value.trim());
      const micrometres = millimetres && Number(millimetres[1] + (millimetres[2] ?? "").padEnd(3, "0"));
      if (!Number.isSafeInteger(micrometres) || micrometres <= 0) {
        exportRollWidth.setAttribute("aria-invalid", "true");
        showStatus(shellMessage("draft-roll-width-invalid"), true);
        exportRollWidth.focus();
        return null;
      }
      settings.roll_width_um = micrometres;
    }
    if (format === "profile_pdf_preview") {
      const layout = exportPaperLayout.value;
      if (!layout) return null;
      settings.layout = layout;
    }
    return settings;
  }

  function showProductionReview({report, diagnostic}, edition, preview) {
    const title = document.createElement("strong");
    title.textContent = preview
      ? (diagnostic ? shellMessage("production-preview-blocked") : shellMessage("production-previewed"))
      : (diagnostic ? shellMessage("production-check-blocked") : shellMessage("production-checked"));
    exportProductionResult.append(title);
    if (diagnostic) {
      showProductionDiagnostic(diagnostic);
    } else if (preview) {
      showManifestDetails(report, edition);
    } else {
      const choices = Object.entries(report.factory_candidate_fields ?? {})
        .filter(([, parameter]) => Object.hasOwn(parameter, "value"))
        .map(([name, parameter]) => [name.replaceAll("_", " "), profileValueLabel(parameter.value, shellMessage)]);
      exportProductionResult.append(evidenceDetails([
        [shellMessage("production-profile"), shellMessage("draft-edition-choice", {
          profile: edition.profile_id, version: edition.content_version,
        })],
        ...choices,
      ]));
      showArtifactDigests(report.artifact_hashes, report.profile_content_sha256);
    }
    revealProductionResult(preview ? shellMessage("production-preview-region") : shellMessage("production-check-region"));
  }

  function showProductionDiagnostic(diagnostic) {
    const message = document.createElement("p");
    message.textContent = diagnostic.message;
    exportProductionResult.append(message);
    if (diagnostic.field) exportProductionResult.append(evidenceDetails([[shellMessage("production-field"), diagnostic.field]]));
  }

  function revealProductionResult(label) {
    exportProductionResult.setAttribute("aria-label", label);
    exportProductionResult.hidden = false;
    exportProductionResult.focus();
  }

  function showArtifactDigests(hashes, profileDigest) {
    const files = document.createElement("details");
    const summary = document.createElement("summary");
    summary.textContent = shellMessage("production-artifact-digests");
    const artifacts = Object.entries(hashes).map(([path, file]) =>
      [path, shellMessage("production-artifact-digest", {bytes: file.byte_length, digest: file.sha256})]);
    files.append(summary, evidenceDetails([[shellMessage("production-profile-digest"), profileDigest], ...artifacts]));
    exportProductionResult.append(files);
  }

  function showManifestDetails(manifest, edition) {
    const design = manifest.design_revision;
    const completeness = manifest.validation_results.package_completeness;
    exportProductionResult.append(evidenceDetails([
      [shellMessage("production-profile"), shellMessage("draft-edition-choice", {
        profile: edition.profile_id, version: edition.content_version,
      })],
      [shellMessage("production-design-revision"), design.revision],
      [shellMessage("production-package-completeness"),
        completeness === "pending" ? shellMessage("production-package-pending") : completeness],
    ]));
    if (manifest.unresolved_assumptions.length > 0) {
      const heading = document.createElement("h3");
      heading.textContent = shellMessage("production-dependencies");
      const dependencies = document.createElement("ul");
      for (const assumption of manifest.unresolved_assumptions) {
        const {field, owner} = assumption;
        const {state, disposition} = assumption.decision ?? assumption;
        const item = document.createElement("li");
        const source = owner.kind === "design"
          ? shellMessage("production-design-source", {id: owner.id, revision: owner.revision})
          : shellMessage("production-profile-source", {profile: owner.profile_id, version: owner.content_version});
        const outcome = shellMessage("production-disposition", {disposition});
        item.textContent = [field, state, outcome, source].join(" · ");
        dependencies.append(item);
      }
      exportProductionResult.append(heading, dependencies);
    }
    showArtifactDigests(manifest.artifact_hashes, manifest.resolved_profile_versions[0].profile_content_sha256);
    const allFields = document.createElement("details");
    const label = document.createElement("summary");
    label.textContent = shellMessage("production-all-manifest-fields");
    const fields = document.createElement("pre");
    fields.tabIndex = 0;
    fields.textContent = JSON.stringify(manifest, null, 2);
    allFields.append(label, fields);
    exportProductionResult.append(allFields);
  }

  function viewportBounds(element) {
    const stageBounds = stage.getBoundingClientRect();
    const bounds = element.getBoundingClientRect();
    return {
      left: bounds.left - stageBounds.left, top: bounds.top - stageBounds.top,
      right: bounds.right - stageBounds.left, bottom: bounds.bottom - stageBounds.top,
    };
  }

  function paint() {
    revision.textContent = state.revision;
    pieceCount.textContent = authoredPieceCount ?? state.piece_count;
    empty.hidden = true;
    const selected = state.selected;
    const choice = pieceChoices.get(selected?.piece);
    if (choice !== currentPieceChoice) {
      currentPieceChoice?.button.removeAttribute("aria-current");
      choice?.button.setAttribute("aria-current", "true");
      pieceLayer.hidden = choice === undefined;
      pieceLayerValue.textContent = choice?.layerIndex?.toString() ?? shellMessage("piece-layer-open");
      showPieceLabels(choice);
      showPieceCut(choice, cutPlanDiagnostic, shellMessage);
      showPieceMaterial(choice, materialsDiagnostic, shellMessage);
      currentPieceChoice = choice;
    }
    const description = viewportSelection(selected, shellMessage);
    if (selectionDetails.textContent !== description) selectionDetails.textContent = description;
    const reserved = description ? [viewportBounds(selectionDetails)] : [];
    const omitted = viewport.paint(state, reserved);
    const notice = omitted ? shellMessage("viewport-labels-omitted") : "";
    if (annotationStatus.textContent !== notice) annotationStatus.textContent = notice;
    annotationStatus.hidden = !notice;
    if (omitted) viewport.paintAnnotations(state, [...reserved, viewportBounds(annotationStatus)]);
  }

  function showQuoteOrder({sizeSet, sizeSetDiagnostic, pieces}) {
    quoteOrderInputs.clear();
    quoteOrderFields.replaceChildren();
    quotePackOrder.open = false;
    const sizes = sizeSet?.declared_sizes.map(({name}) => name) ?? [];
    const sample = pieces[0]?.size;
    if (!sizeSet && !sizeSetDiagnostic && sample) sizes.push(sample);
    for (const name of sizes) {
      if (!name.trim()) continue;
      const label = document.createElement("label");
      const nameLabel = document.createElement("span");
      nameLabel.textContent = shellMessage("quote-order-field", {size: name});
      const count = document.createElement("input");
      count.type = "text";
      count.inputMode = "numeric";
      count.autocomplete = "off";
      count.addEventListener("input", () => {
        count.removeAttribute("aria-invalid");
        clearQuotePack();
        clearQuoteDownloads();
      });
      label.append(nameLabel, count);
      quoteOrderFields.append(label);
      quoteOrderInputs.set(name, count);
    }
    quotePackOrder.hidden = quoteOrderInputs.size === 0;
  }

  function readQuoteOrder() {
    const {request, invalidSize} = quoteOrderSettings(Array.from(quoteOrderInputs, ([size, input]) => [size, input.value]));
    if (invalidSize === undefined) return request;
    const input = quoteOrderInputs.get(invalidSize);
    quotePackOrder.open = true;
    input.setAttribute("aria-invalid", "true");
    input.focus();
    showStatus(shellMessage("quote-order-invalid", {size: invalidSize}), true);
    return null;
  }

  async function openProject(message, read) {
    let next;
    try {
      next = createProjectWorker();
    } catch (error) {
      showStatus(error.message, true);
      return;
    }
    opening = next;
    const measurementUnit = measurementUnits.value;
    setBusy(true);
    showStatus(message);
    try {
      const source = await read();
      if (opening !== next) return;
      const width = Math.max(1, stage.clientWidth);
      const height = Math.max(1, stage.clientHeight);
      const opened = await next.request("open", {source, program, width, height, measurementUnit});
      if (opening !== next) return;
      const previous = active;
      active = next;
      previous?.close();
      state = opened.state;
      clearExports();
      clearQuotePack();
      clearQuoteDownloads();
      showQuoteOrder(opened);
      releaseTargets.clear();
      showReleaseTargets();
      if (formats.get(exportFormat.value)?.target) exportFormat.value = "canonical";
      resetExportProfileSettings();
      clearGradedExports();
      clearDownload(projectDownload);
      projectName.textContent = opened.name;
      project.hidden = false;
      cutPlanDiagnostic = opened.cutPlanDiagnostic;
      materialsDiagnostic = opened.materialsDiagnostic;
      authoredPieceCount = opened.authored?.pieces.length ?? null;
      pieceChoices = showPieces(opened, (piece) => moveView({do: "select_piece", piece}), shellMessage);
      gradingButton.hidden = opened.pieces.length === 0;
      profileButton.hidden = false;
      profileForm.reset();
      clearProfilePreview();
      profileEditions.hidden = true;
      profileEditionsButton.setAttribute("aria-expanded", "false");
      clearProfileEditions();
      showGrading(opened.sizeSet, opened.sizeSetDiagnostic, shellMessage);
      showGradingResult(null, shellMessage);
      paint();
      showStatus(state.failed ? state.status : "", state.failed);
      if (stage.clientWidth !== width || stage.clientHeight !== height) refit();
    } catch (error) {
      if (opening === next) showStatus(error.message, true);
    } finally {
      if (opening === next) {
        opening = null;
        if (active !== next) next.close();
        setBusy(false);
      }
    }
  }

  function setBusy(busy) {
    if (busy) releaseDrag();
    folder.disabled = busy;
    imageFile.disabled = busy;
    saveProject.disabled = busy || state === null;
    regenerateSizes.disabled = busy || gradingDetails.hidden;
    gradeWithRules.disabled = regenerateSizes.disabled;
    checkExtremeSizes.disabled = regenerateSizes.disabled;
    gradedExportControls.disabled = regenerateSizes.disabled;
    profileButton.disabled = busy || active === null;
    profileControls.disabled = busy || profileSetup === null;
    saveProfileEdition.disabled = busy || reviewedProfile === null;
    profileEditionsButton.disabled = busy || active === null;
    profileEditionControls.disabled = busy || editionChoices.length === 0;
    profileUncertaintyButton.disabled = busy || savedProfile === null;
    profileFormatPolicyControls.disabled = busy || profileUncertaintyPanel.hidden || profileFormatOptions.size === 0;
    profileParameterButton.disabled = busy || savedProfile === null;
    profileParameterControls.disabled = busy || editableParameters.length === 0;
    profileTargetButton.disabled = busy || savedProfile === null;
    profileTargetControls.disabled = busy || profileTargetInputs.length === 0;
    profileRuleButton.disabled = busy || savedProfile === null;
    profileRuleControls.disabled = busy || profileRuleRows.length === 0;
    profileRequirementButton.disabled = busy || savedProfile === null;
    profileRequirementControls.disabled = busy || requirementFields.size === 0;
    profileEvidenceButton.disabled = busy || savedProfile === null;
    profileEvidenceControls.disabled = busy || profileEvidencePanel.hidden;
    profileObservationButton.disabled = busy || savedProfile === null;
    profileObservationControls.disabled = busy || observationFields.size === 0;
    saveProfileObservation.disabled = busy || reviewedObservation === null;
    profileWithdrawalButton.disabled = busy || savedProfile === null;
    profileWithdrawalControls.disabled = busy || profileWithdrawalPanel.hidden;
    saveProfileWithdrawal.disabled = busy || reviewedWithdrawal === null;
    saveProfileChange.disabled = busy || reviewedProfileChange === null;
    exportControls.disabled = busy || !state?.piece_count;
    previewQuotePack.disabled = exportControls.disabled;
    saveQuotePack.disabled = exportControls.disabled;
    quoteOrderFields.disabled = exportControls.disabled;
    prepareExport.disabled = exportControls.disabled ||
      (!exportProfileSettings.hidden && !exportProfileEdition.value);
    setProductionButtons(prepareExport.disabled);
    releaseTargetControls.disabled = busy || releaseTargetControls.hidden;
    openBrowserCopy.disabled = busy || !browserStorage;
    saveBrowserCopy.disabled = busy || !browserStorage || state === null;
    cancelOpening.hidden = opening === null;
    cancelExportProduction.hidden = checkingProduction === null;
    viewportControls.disabled = busy || !state?.piece_count;
    for (const {button} of pieceChoices.values()) button.disabled = busy;
    stage.tabIndex = viewportControls.disabled ? -1 : 0;
    stage.dataset.navigable = String(!viewportControls.disabled);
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

  previewQuotePack.addEventListener("click", async () => {
    if (previewQuotePack.disabled) return;
    clearQuotePack();
    const order = readQuoteOrder();
    if (order === null) return;
    await projectOperation(shellMessage("quote-checking"), async () => {
      const {report, diagnostic} = await active.request("preview_quote_pack", order);
      if (diagnostic) throw new Error(diagnostic.message);
      showQuotePack(report, shellMessage);
      showStatus("");
    });
  });

  saveQuotePack.addEventListener("click", async () => {
    if (saveQuotePack.disabled) return;
    clearQuoteDownloads();
    const order = readQuoteOrder();
    if (order === null) return;
    await projectOperation(shellMessage("quote-saving"), async () => {
      const {files, diagnostic} = await active.request("export_quote_pack", order);
      if (diagnostic) {
        const message = diagnostic.failed === "quote_pack_blocked"
          ? shellMessage("quote-save-blocked") : diagnostic.message;
        throw new Error(message);
      }
      clearDownload(projectDownload);
      const [json, html] = files;
      try {
        offerExport(quotePackJson, json, "application/json");
        offerExport(quotePackHtml, html, "text/html;charset=utf-8");
      } catch (error) {
        clearQuoteDownloads();
        throw error;
      }
      quotePackDownloads.hidden = false;
      quotePackJson.focus();
      showStatus(shellMessage("quote-saved-image"));
    });
  });

  async function previewProfileChange(command, nextEdition, change) {
    clearProfileChange();
    const {profile_id, content_version} = savedProfile;
    await projectOperation(shellMessage("profile-change-checking"), async () => {
      const proposal = await active.request(command, {
        profile_id, content_version, next_content_version: nextEdition.trim(), ...change,
      });
      showProfilePreview(shellMessage, profileSetup, proposal.profile, profileChangePreview,
        parameterCatalog?.artifact_targets, proposal.rule_explanations);
      showProfileConstraintChecks(shellMessage, proposal.constraint_checks);
      reviewedProfileChange = proposal.review;
      saveProfileChange.hidden = false;
      showStatus(shellMessage("profile-change-ready"));
    });
  }

  function openFrom(picker, read) {
    picker.addEventListener("change", async () => {
      const files = Array.from(picker.files);
      if (files.length === 0) return;
      picker.value = "";
      await openProject(shellMessage("project-opening"), () => read(files));
    });
  }

  openFrom(folder, (files) => ({files: files.map((file) => ({file, relativePath: file.webkitRelativePath}))}));
  openFrom(imageFile, ([file]) => ({file}));

  cancelOpening.addEventListener("click", () => {
    if (opening === null) return;
    opening.close();
    opening = null;
    setBusy(false);
    showStatus(shellMessage("project-opening-canceled"));
  });

  async function runGrading(button, method, running, complete) {
    if (button.disabled) return;
    await projectOperation(running, async () => {
      showGradingResult(null, shellMessage);
      const report = await active.request(method);
      showGradingResult(report, shellMessage);
      showStatus(complete);
    });
  }

  regenerateSizes.addEventListener("click", () => runGrading(
    regenerateSizes, "regenerate", shellMessage("grade-regenerating"), shellMessage("grade-regenerated"),
  ));
  gradeWithRules.addEventListener("click", () => runGrading(
    gradeWithRules, "grade", shellMessage("grade-rebuilding"), shellMessage("grade-rebuilt"),
  ));
  checkExtremeSizes.addEventListener("click", () => runGrading(
    checkExtremeSizes, "check_extremes", shellMessage("grade-checking-extremes"), shellMessage("grade-extremes-ready"),
  ));

  profileButton.addEventListener("click", async () => {
    if (profileButton.disabled) return;
    showProjectPanel(profilePanel.hidden ? profilePanel : null);
    if (profilePanel.hidden || profileSetup !== null) return;
    await projectOperation(shellMessage("profile-setup-loading"), async () => {
      const setup = await active.request("describe_profile_setup");
      profileInputs = showProfileFields(setup);
      profileSetup = setup;
      showStatus("");
    });
    if (!profilePanel.hidden) profileInputs.get("profile_id")?.focus();
  });

  profileEditionsButton.addEventListener("click", async () => {
    if (profileEditionsButton.disabled) return;
    profileEditions.hidden = !profileEditions.hidden;
    profileEditionsButton.setAttribute("aria-expanded", String(!profileEditions.hidden));
    if (profileEditions.hidden) return;
    await projectOperation(shellMessage("draft-load-editions"), async () => {
      await loadProfileEditions();
      showStatus("");
    });
  });

  profileEditionChoice.addEventListener("change", clearSavedProfilePreview);
  profileEditionForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    const edition = editionChoices[profileEditionChoice.value];
    if (profileEditionControls.disabled || !edition) return;
    clearSavedProfilePreview();
    const {profile_id, content_version} = edition;
    await projectOperation(shellMessage("profile-editions-reading"), async () => {
      const saved = await active.request("read_profile_edition", {profile_id, content_version});
      savedProfile = saved;
      showProfilePreview(shellMessage, profileSetup, saved, savedProfilePreview, parameterCatalog?.artifact_targets);
      profileUncertaintyButton.hidden = false;
      profileParameterButton.hidden = false;
      profileTargetButton.hidden = false;
      profileRuleButton.hidden = saved.constraints_ast.length === 0;
      profileRequirementButton.hidden = !saved.parameters.some(({type}) =>
        type === "enum" || type === "bool" || type === "f32");
      profileEvidenceButton.hidden = saved.parameters.length === 0;
      profileObservationButton.hidden = saved.parameters.length === 0 || saved.accepts.length === 0;
      profileWithdrawalButton.hidden = false;
      showStatus(shellMessage("profile-editions-ready"));
    });
  });

  profileUncertaintyButton.addEventListener("click", async () => {
    if (profileUncertaintyButton.disabled || profileUncertaintyButton.hidden) return;
    if (!profileUncertaintyPanel.hidden) {
      closeProfileUncertainty();
      return;
    }
    closeProfileEditors();
    const {profile_id, content_version} = savedProfile;
    await projectOperation(shellMessage("profile-uncertainty-reading"), async () => {
      parameterCatalog ??= await active.request("describe_profile_parameters");
      const report = await active.request("inspect_profile_uncertainty", {profile_id, content_version});
      showProfileUncertainty(report);
      showProfileFormatOptions(report.format_options ?? []);
      profileUncertaintyButton.setAttribute("aria-expanded", "true");
      profileUncertaintyPanel.hidden = false;
      profileUncertaintyPanel.focus();
      showStatus("");
    });
  });

  profileFormatPolicyTarget.addEventListener("change", chooseProfileFormatStage);
  profileFormatPolicyStage.addEventListener("change", clearProfileFormatPolicy);
  profileFormatPolicyForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (profileFormatPolicyControls.disabled || savedProfile === null) return;
    const {profile_id, content_version} = savedProfile;
    const target = profileFormatPolicyTarget.value;
    const stage = profileFormatPolicyStage.value;
    if (!profileFormatOptions.get(target)?.includes(stage)) return;
    clearProfileFormatPolicy();
    await projectOperation(shellMessage("profile-format-checking"), async () => {
      showProfileFormatPolicy(await active.request("inspect_profile_format_policy", {profile_id, content_version, target, stage}));
      showStatus("");
    });
  });

  profileParameterButton.addEventListener("click", async () => {
    if (profileParameterButton.disabled || savedProfile === null) return;
    if (!profileParameterPanel.hidden) {
      closeParameterEditor();
      return;
    }
    closeProfileEditors();
    profileParameterPanel.hidden = false;
    profileParameterButton.setAttribute("aria-expanded", "true");
    await projectOperation(shellMessage("profile-parameter-loading"), async () => {
      parameterCatalog ??= await active.request("describe_profile_parameters");
      loadEditableParameters();
      showStatus("");
    });
  });

  profileTargetButton.addEventListener("click", async () => {
    if (profileTargetButton.disabled || savedProfile === null) return;
    if (!profileTargetPanel.hidden) {
      closeTargetEditor();
      return;
    }
    closeProfileEditors();
    profileTargetPanel.hidden = false;
    profileTargetButton.setAttribute("aria-expanded", "true");
    await projectOperation(shellMessage("profile-target-loading"), async () => {
      parameterCatalog ??= await active.request("describe_profile_parameters");
      loadTargetFields();
      showProfilePreview(shellMessage, profileSetup, savedProfile, savedProfilePreview, parameterCatalog.artifact_targets);
      showStatus("");
    });
    if (!profileTargetControls.disabled) profileTargetVersion.focus();
  });

  profileTargetForm.addEventListener("input", clearProfileChange);
  profileTargetForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (profileTargetControls.disabled || savedProfile === null) return;
    const accepts = profileTargetInputs.filter(([, input]) => input.checked).map(([target]) => target);
    await previewProfileChange("preview_profile_targets", profileTargetVersion.value, {accepts});
  });

  profileRuleButton.addEventListener("click", () => {
    if (profileRuleButton.disabled || profileRuleButton.hidden) return;
    if (!profileRulePanel.hidden) {
      closeRuleEditor();
      return;
    }
    closeProfileEditors();
    profileRulePanel.hidden = false;
    profileRuleButton.setAttribute("aria-expanded", "true");
    loadRuleRows();
    profileRuleControls.disabled = false;
    profileRuleVersion.focus();
  });

  profileRuleForm.addEventListener("input", clearProfileChange);
  profileRuleForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (profileRuleControls.disabled || savedProfile === null) return;
    const rule_ids = profileRuleRows.filter(({keep}) => keep.checked).map(({id}) => id);
    await previewProfileChange("preview_profile_rules", profileRuleVersion.value, {rule_ids});
  });

  profileRequirementButton.addEventListener("click", async () => {
    if (profileRequirementButton.disabled || profileRequirementButton.hidden) return;
    if (!profileRequirementPanel.hidden) {
      closeRequirementEditor();
      return;
    }
    closeProfileEditors();
    profileRequirementPanel.hidden = false;
    profileRequirementButton.setAttribute("aria-expanded", "true");
    await projectOperation(shellMessage("profile-requirement-loading"), async () => {
      parameterCatalog ??= await active.request("describe_profile_parameters");
      loadRequirementFields();
      showStatus("");
    });
    if (!profileRequirementControls.disabled) profileRequirementVersion.focus();
  });

  profileRequirementField.addEventListener("change", showRequirementValue);
  profileRequirementForm.addEventListener("input", clearProfileChange);
  profileRequirementForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    const field = requirementFields.get(profileRequirementField.value);
    if (profileRequirementControls.disabled || savedProfile === null || !field) return;
    const requirement = {
      id: profileRequirementId.value.trim(),
      parameter: profileRequirementField.value,
      source: profileRequirementSource.value.trim(),
    };
    if (field.kind === "f32") {
      requirement.relation = profileRequirementRelation.value;
      requirement.value = profileRequirementLimit.value.trim();
    } else {
      const choice = field.choices[profileRequirementValue.value];
      if (!choice) return;
      requirement.value = choice.value;
    }
    if (profileRequirementTarget.value) requirement.artifact = profileRequirementTarget.value;
    await previewProfileChange("preview_profile_rules", profileRequirementVersion.value, {requirement});
  });

  profileEvidenceButton.addEventListener("click", async () => {
    if (profileEvidenceButton.disabled || profileEvidenceButton.hidden) return;
    if (!profileEvidencePanel.hidden) {
      closeEvidenceEditor();
      return;
    }
    closeProfileEditors();
    profileEvidencePanel.hidden = false;
    profileEvidenceButton.setAttribute("aria-expanded", "true");
    await projectOperation(shellMessage("profile-parameter-loading"), async () => {
      parameterCatalog ??= await active.request("describe_profile_parameters");
      const labels = new Map(parameterCatalog.parameters.map(({field, label}) => [field, label]));
      addSelectOption(profileEvidenceField, "", shellMessage("profile-citation-choose-field")).disabled = true;
      for (const {name} of savedProfile.parameters) {
        addSelectOption(profileEvidenceField, name, labels.get(name) ?? name.replaceAll("_", " "));
      }
      profileEvidenceField.value = "";
      showStatus("");
    });
    profileEvidenceField.focus();
  });

  profileEvidenceField.addEventListener("change", async () => {
    clearEvidenceChoices();
    const parameter = savedProfile?.parameters.find(({name}) => name === profileEvidenceField.value);
    if (!parameter || profileEvidenceControls.disabled) return;
    const {profile_id, content_version} = savedProfile;
    await projectOperation(shellMessage("profile-citation-reading"), async () => {
      const {observations} = await active.request("list_profile_evidence", {
        profile_id, content_version, parameter: parameter.name,
      });
      showEvidenceChoices(observations, parameter.evidence);
      showStatus("");
    });
  });

  profileEvidenceForm.addEventListener("input", clearProfileChange);
  profileEvidenceForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    const parameter = savedProfile?.parameters.find(({name}) => name === profileEvidenceField.value);
    if (!parameter || profileEvidenceControls.disabled || profileEvidenceChange.disabled) return;
    const selected = new Set(profileEvidenceRows.filter(({checkbox}) => checkbox.checked).map(({id}) => id));
    const prior = parameter.evidence ?? [];
    const priorIds = new Set(prior);
    const evidence = prior.filter((id) => selected.has(id));
    evidence.push(...[...selected].filter((id) => !priorIds.has(id)));
    await previewProfileChange("preview_profile_citations", profileEvidenceVersion.value, {
      citations: {parameter: parameter.name, evidence},
    });
  });

  profileObservationButton.addEventListener("click", async () => {
    if (profileObservationButton.disabled || profileObservationButton.hidden) return;
    if (!profileObservationPanel.hidden) {
      closeObservationEditor();
      return;
    }
    closeProfileEditors();
    profileObservationPanel.hidden = false;
    profileObservationButton.setAttribute("aria-expanded", "true");
    await projectOperation(shellMessage("profile-observation-loading"), async () => {
      parameterCatalog ??= await active.request("describe_profile_parameters");
      const catalog = new Map(parameterCatalog.parameters.map((spec) => [spec.field, spec]));
      addSelectOption(profileObservationField, "", shellMessage("profile-citation-choose-field")).disabled = true;
      for (const {name} of savedProfile.parameters) {
        const field = catalog.get(name);
        if (!field) continue;
        observationFields.set(name, field);
        addSelectOption(profileObservationField, name, field.label);
      }
      const targetLabels = new Map(parameterCatalog.artifact_targets.map(({value, label}) => [value, label]));
      for (const target of savedProfile.accepts) addSelectOption(profileObservationTarget, target, targetLabels.get(target) ?? target);
      profileObservationTarget.value = savedProfile.accepts[0];
      profileObservationField.value = "";
      profileObservationReceiver.value = savedProfile.system.version_range.find((version) => !version.endsWith(".x")) ?? "";
      showStatus("");
    });
    if (!profileObservationControls.disabled) profileObservationField.focus();
  });

  profileObservationField.addEventListener("change", showObservationValue);
  profileObservationForm.addEventListener("input", clearObservationPreview);
  profileObservationForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    const field = observationFields.get(profileObservationField.value);
    if (!field || profileObservationControls.disabled || savedProfile === null) return;
    clearObservationPreview();
    const value = field.choices.length === 0
      ? profileObservationValue.value.trim()
      : field.choices[profileObservationChoice.value]?.value;
    if (value === undefined) return;
    const data = new FormData(profileObservationForm);
    const read = (name) => String(data.get(name) ?? "").trim();
    const {profile_id, content_version, system: {vendor, product}} = savedProfile;
    const observation = {
      schema_version: 1,
      id: read("id"),
      claim: {profile_id, content_version, parameter: field.field, value},
      system: {vendor, product, version: read("receiver")},
      target: read("target"),
      import_settings: read("settings"),
      artifact_hashes: read("artifacts"),
      procedure: read("procedure"),
      observer: read("observer"),
      date: read("date"),
      result: read("result"),
    };
    const supersedes = read("supersedes");
    if (supersedes) observation.supersedes = supersedes;
    await projectOperation(shellMessage("profile-observation-checking"), async () => {
      const proposal = await active.request("preview_profile_observation", {observation});
      if (typeof proposal.review !== "string") throw new Error(shellMessage("profile-observation-review-missing"));
      showEvidenceReview(profileObservationPreview, shellMessage("profile-observation-proposed", {id: proposal.observation.id}),
        [...observationDetails(proposal.observation, field), [shellMessage("profile-evidence-ledger"), proposal.path]]);
      reviewedObservation = proposal.review;
      saveProfileObservation.hidden = false;
      showStatus(shellMessage("profile-observation-ready"));
    });
  });

  saveProfileObservation.addEventListener("click", async () => {
    if (saveProfileObservation.disabled || reviewedObservation === null) return;
    await projectOperation(shellMessage("profile-observation-saving"), async () => {
      const path = await active.request("save_profile_observation", reviewedObservation);
      clearDownload(projectDownload);
      await loadProfileEditions();
      profileEditionChoice.focus();
      showStatus(shellMessage("profile-observation-saved", {path}));
    });
  });

  profileWithdrawalButton.addEventListener("click", () => {
    if (profileWithdrawalPanel.hidden) openWithdrawalEditor();
    else closeWithdrawalEditor();
  });

  profileWithdrawalForm.addEventListener("input", clearWithdrawalPreview);
  profileWithdrawalForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (profileWithdrawalControls.disabled) return;
    clearWithdrawalPreview();
    const data = new FormData(profileWithdrawalForm);
    const revocation = Object.fromEntries(["id", "revokes", "observer", "date", "reason"]
      .map((name) => [name, String(data.get(name) ?? "").trim()]));
    await projectOperation(shellMessage("profile-withdrawal-checking"), async () => {
      const {revocation: checked, observation, path, review} = await active.request("preview_profile_withdrawal", {revocation});
      if (typeof review !== "string") throw new Error(shellMessage("profile-withdrawal-review-missing"));
      const field = parameterCatalog?.parameters.find(({field}) => field === observation.claim.parameter);
      showEvidenceReview(profileWithdrawalPreview, shellMessage("profile-withdrawal-proposed", {id: checked.id}), [
        [shellMessage("profile-withdrawal-subject"), checked.revokes],
        [shellMessage("profile-withdrawal-requester"), checked.observer],
        [shellMessage("profile-withdrawal-date"), checked.date],
        [shellMessage("profile-withdrawal-reason"), checked.reason],
        ...observationDetails(observation, field), [shellMessage("profile-evidence-ledger"), path],
      ]);
      reviewedWithdrawal = review;
      saveProfileWithdrawal.hidden = false;
      showStatus(shellMessage("profile-withdrawal-ready"));
    });
  });

  saveProfileWithdrawal.addEventListener("click", async () => {
    if (saveProfileWithdrawal.disabled || reviewedWithdrawal === null) return;
    await projectOperation(shellMessage("profile-withdrawal-saving"), async () => {
      const path = await active.request("save_profile_withdrawal", reviewedWithdrawal);
      clearDownload(projectDownload);
      await loadProfileEditions();
      profileEditionChoice.focus();
      showStatus(shellMessage("profile-withdrawal-saved", {path}));
    });
  });

  profileParameterChoice.addEventListener("change", selectEditableParameter);
  profileParameterState.addEventListener("change", showSavedParameterAnswer);
  profileParameterDomainLimit.addEventListener("change", () => {
    const spec = editableParameters[profileParameterChoice.value]?.spec;
    if (!spec || profileParameterDomainLimit.disabled || profileParameterControls.disabled) return;
    let domain;
    if (profileParameterDomainLimit.checked) {
      domain = spec.choices.map(({value}) => value);
      if (spec.kind === "f32") {
        const answer = readProfileParameterValue();
        if (answer !== undefined) domain.push(answer);
      }
    }
    updateAllowedValues(spec, domain);
  });
  profileParameterDomainAdd.addEventListener("click", () => {
    const spec = editableParameters[profileParameterChoice.value]?.spec;
    if (!spec || profileParameterDomainAdd.disabled || profileParameterControls.disabled) return;
    const numeric = spec.kind === "f32";
    const choice = numeric ? profileParameterDomainNumber.value.trim()
      : spec.choices[profileParameterDomainChoice.value]?.value;
    if (choice === undefined || choice === "") return;
    profileParameterDomainNumber.value = "";
    const next = [...parameterAllowedValues, choice];
    updateAllowedValues(spec, next);
    (numeric ? profileParameterDomainNumber : profileParameterDomainList.children[next.length - 1]).focus();
  });
  profileParameterForm.addEventListener("input", clearProfileChange);
  profileParameterForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    const entry = editableParameters[profileParameterChoice.value];
    if (!entry || profileParameterControls.disabled || savedProfile === null) return;
    const parameter = {...entry.parameter, state: profileParameterState.value};
    if (entry.spec.permits_domain) {
      if (parameterAllowedValues === undefined) delete parameter.domain;
      else parameter.domain = parameterAllowedValues;
    }
    delete parameter.value;
    delete parameter.default;
    delete parameter.resolve;
    delete parameter.artifact_effect;
    delete parameter.provenance;
    if (profileParameterClearEvidence.checked) delete parameter.evidence;
    const value = readProfileParameterValue();
    if (parameter.state === "unknown") {
      parameter.resolve = "ask_human";
      if (value !== undefined) parameter.default = value;
      if (profileParameterEffect.value) parameter.artifact_effect = profileParameterEffect.value;
    } else if (parameter.state !== "choice") {
      parameter.value = value;
    }
    if (parameter.state === "preference") parameter.provenance = profileParameterSource.value.trim();
    await previewProfileChange("preview_profile_parameter", profileParameterVersion.value, {parameter});
  });

  saveProfileChange.addEventListener("click", async () => {
    if (saveProfileChange.disabled || reviewedProfileChange === null) return;
    await projectOperation(shellMessage("profile-change-saving"), async () => {
      const path = await active.request("save_profile_parameter", reviewedProfileChange);
      clearDownload(projectDownload);
      await loadProfileEditions();
      profileEditionChoice.focus();
      showStatus(shellMessage("profile-setup-saved-image", {path}));
    });
  });

  profileForm.addEventListener("input", clearProfilePreview);
  profileForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (profileControls.disabled || profileSetup === null) return;
    clearProfilePreview();
    const identity = Object.fromEntries(profileSetup.identity.map(({field}) => [field, profileInputs.get(field).value]));
    const answers = Object.fromEntries(profileSetup.questions.map(({field, choices}) => [
      field, choices[profileInputs.get(field).value]?.value,
    ]));
    await projectOperation(shellMessage("profile-setup-previewing"), async () => {
      const {profile, diagnostic} = await active.request("preview_profile_setup", {...identity, answers});
      if (diagnostic) {
        profileDiagnostic.textContent = diagnostic.message;
        profileDiagnostic.hidden = false;
        invalidProfileInput = profileInputs.get(diagnostic.field);
        invalidProfileInput?.setAttribute("aria-invalid", "true");
        invalidProfileInput?.setAttribute("aria-errormessage", profileDiagnostic.id);
        showStatus("");
        return;
      }
      showProfilePreview(shellMessage, profileSetup, profile);
      reviewedProfile = profile;
      saveProfileEdition.hidden = false;
      showStatus(shellMessage("profile-setup-preview-ready"));
    });
    if (!profilePanel.hidden) invalidProfileInput?.focus();
  });

  saveProfileEdition.addEventListener("click", async () => {
    if (saveProfileEdition.disabled || reviewedProfile === null) return;
    await projectOperation(shellMessage("profile-setup-saving"), async () => {
      const path = await active.request("save_profile_setup", reviewedProfile);
      clearDownload(projectDownload);
      reviewedProfile = null;
      savedProfileEdition.textContent = shellMessage("profile-setup-saved-image", {path});
      savedProfileEdition.hidden = false;
      if (!profileEditions.hidden) await loadProfileEditions();
      else if (!exportProfileSettings.hidden) {
        const {editions} = await active.request("list_profile_editions");
        showExportEditions(editions);
      }
      showStatus("");
    });
  });

  gradedExportMode.addEventListener("change", clearGradedExports);
  gradedExportForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (gradedExportControls.disabled) return;
    const mode = gradedExportMode.value;
    await projectOperation(shellMessage("grade-export-preparing"), async () => {
      clearGradedExports();
      const result = await active.request("act", {
        do: "export_graded", mode, semantics: "sew_as_1", path: "exports/graded-" + mode,
      });
      if (result.failed) throw new Error(result.status);
      if (!result.files?.length) throw new Error(shellMessage("grade-export-empty"));
      clearDownload(projectDownload);
      try {
        for (const file of result.files) {
          const link = document.createElement("a");
          const mime = file.path.endsWith(".json") ? "application/json" : "application/octet-stream";
          offerExport(link, file, mime);
          link.textContent = shellMessage("download-file", {file: link.download});
          gradedDownloads.append(link);
        }
      } catch (error) {
        clearGradedExports();
        throw error;
      }
      showStatus(result.status);
    });
  });

  saveProject.addEventListener("click", () => projectOperation(shellMessage("project-preparing-image"), async () => {
    clearDownload(projectDownload);
    const name = projectName.textContent;
    const filename = name.endsWith(imageSuffix) ? name : name + imageSuffix;
    const image = await active.request("save");
    offerDownload(projectDownload, filename, image, "application/json");
    showStatus(shellMessage("project-image-ready"));
  }));

  if (browserStorage) {
    openBrowserCopy.hidden = false;
    saveBrowserCopy.hidden = false;
    openBrowserCopy.addEventListener("click", () => openProject(shellMessage("project-opening-copy"), async () => {
      const saved = await browserImage("readonly", (images) => images.get("project"), shellMessage);
      if (saved === undefined) throw new Error(shellMessage("project-copy-empty"));
      return saved;
    }));
    saveBrowserCopy.addEventListener("click", () => projectOperation(shellMessage("project-saving-copy"), async () => {
      const copy = {name: projectName.textContent, image: await active.request("save")};
      await browserImage("readwrite", (images) => images.put(copy, "project"), shellMessage);
      showStatus(shellMessage("project-copy-saved"));
    }));
  }

  exportFormat.addEventListener("change", async () => {
    clearExports();
    resetExportProfileSettings();
    if (exportProfileSettings.hidden || exportControls.disabled) {
      prepareExport.disabled = exportControls.disabled;
      return;
    }
    await projectOperation(shellMessage("draft-load-editions"), async () => {
      const {editions} = await active.request("list_profile_editions");
      showExportEditions(editions);
      showStatus("");
    });
  });
  exportProfileEdition.addEventListener("change", () => {
    clearExports();
    exportProfileReplace.checked = false;
    prepareExport.disabled = exportControls.disabled || !exportProfileEdition.value;
    setProductionButtons(prepareExport.disabled);
  });
  for (const setting of [exportNotchContext, exportPaperLayout]) {
    setting.addEventListener("change", () => {
      clearExports();
      exportProfileReplace.checked = false;
    });
  }
  exportRollWidth.addEventListener("input", () => {
    clearExports();
    exportRollWidth.removeAttribute("aria-invalid");
    exportProfileReplace.checked = false;
  });
  exportForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    const selection = formats.get(exportFormat.value);
    if (exportControls.disabled || !selection) return;
    const {mime, extension, target, ...request} = selection;
    if (target) {
      const settings = profileExportSettings(request.format);
      if (!settings) return;
      const edition = settings.factory_profile;
      const context = exportNotchContext.value;
      const notchContext = context === "sample" || context === "production" ? context : undefined;
      const suffixes = [edition.content_version];
      if (notchContext) suffixes.push(notchContext);
      if (settings.roll_width_um) suffixes.push(settings.roll_width_um + "um");
      if (settings.layout) suffixes.push(settings.layout.replaceAll("_", "-"));
      Object.assign(request, settings);
      request.path = `exports/factory/${edition.profile_id}/${suffixes.join("-")}.${extension}`;
      request.factory_profile = notchContext ? {...edition, notch_context: notchContext} : edition;
      request.replace = exportProfileReplace.checked;
    }
    await projectOperation(shellMessage("draft-export-preparing"), async () => {
      clearExports();
      const result = await active.request("act", {do: "export_pattern", ...request});
      if (result.failed) throw new Error(result.status);
      if (!result.file) throw new Error(shellMessage("draft-export-empty"));
      clearDownload(projectDownload);
      try {
        offerExport(exportFile, result.file, mime);
        exportFile.textContent = shellMessage("download-file", {file: exportFile.download});
        if (result.file.record) offerExport(exportRecord, result.file.record, "application/json");
      } catch (error) {
        clearExports();
        throw error;
      }
      showStatus(result.status);
    });
  });

  function finishProductionCheck(job) {
    if (checkingProduction !== job) return;
    checkingProduction = null;
    job.worker.close();
    setBusy(false);
  }

  cancelExportProduction.addEventListener("click", () => {
    if (checkingProduction === null) return;
    const job = checkingProduction;
    finishProductionCheck(job);
    job.button.focus();
    showStatus(job.preview ? shellMessage("production-preview-canceled") : shellMessage("production-check-canceled"));
  });

  async function runProductionReview(preview) {
    const button = preview ? previewExportManifest : checkExportProduction;
    if (button.disabled) return;
    const selection = formats.get(exportFormat.value);
    if (!selection?.target) return;
    const settings = profileExportSettings(selection.format);
    if (!settings) return;
    clearProductionCheck();
    let worker;
    try {
      worker = createProjectWorker();
    } catch (error) {
      showStatus(error.message, true);
      return;
    }
    const job = {worker, button, preview};
    checkingProduction = job;
    setBusy(true);
    cancelExportProduction.textContent = preview ? shellMessage("production-cancel-preview") : shellMessage("production-cancel-check");
    cancelExportProduction.focus();
    showStatus(preview ? shellMessage("production-previewing") : shellMessage("production-checking"));
    try {
      const image = await active.request("snapshot");
      if (checkingProduction !== job) return;
      await worker.request("open", {
        program, source: {name: projectName.textContent, image},
        width: Math.max(1, stage.clientWidth), height: Math.max(1, stage.clientHeight),
      });
      const command = preview ? "preview_release_manifest" : "check_profile_release";
      const result = await worker.request(command, {target: selection.target, ...settings});
      if (checkingProduction !== job) return;
      showProductionReview(result, settings.factory_profile, preview);
      showStatus("");
    } catch (error) {
      if (checkingProduction === job) {
        finishProductionCheck(job);
        button.focus();
        showStatus(error.message, true);
      }
    } finally {
      finishProductionCheck(job);
    }
  }
  checkExportProduction.addEventListener("click", () => runProductionReview(false));
  previewExportManifest.addEventListener("click", () => runProductionReview(true));

  async function prepareCandidate(request) {
    clearProductionCheck();
    await projectOperation(shellMessage("candidate-preparing"), async () => {
      const {report, diagnostic} = await active.request("prepare_release", request);
      const title = document.createElement("strong");
      title.textContent = diagnostic ? shellMessage("candidate-blocked") : shellMessage("candidate-prepared");
      exportProductionResult.append(title);
      if (diagnostic) {
        showProductionDiagnostic(diagnostic);
      } else {
        clearDownload(projectDownload);
        exportProductionResult.append(evidenceDetails([
          [shellMessage("candidate-digest"), report.package_identity.digest],
          [shellMessage("candidate-manifest-path"), report.manifest_path],
        ]));
      }
      revealProductionResult(shellMessage("candidate-region"));
      if (!diagnostic) {
        const files = await active.request("release_candidate_files", report.package_identity.digest);
        showCandidateDownloads(files, shellMessage);
      }
      showStatus("");
    });
  }

  prepareReleaseCandidate.addEventListener("click", () => {
    if (prepareReleaseCandidate.disabled) return;
    const selection = formats.get(exportFormat.value);
    if (!selection?.target) return;
    const settings = profileExportSettings(selection.format);
    if (settings) return prepareCandidate({target: selection.target, ...settings});
  });

  addReleaseTarget.addEventListener("click", () => {
    if (addReleaseTarget.disabled) return;
    const selection = formats.get(exportFormat.value);
    if (!selection?.target) return;
    const settings = profileExportSettings(selection.format);
    if (!settings) return;
    const {target} = selection;
    const label = {
      "dxf-aama-named": shellMessage("candidate-format-named-dxf"),
      plt: shellMessage("draft-format-hpgl"),
      "pdf-a0": shellMessage("candidate-format-pdf"),
    }[target];
    const edition = settings.factory_profile;
    const details = [label, shellMessage("draft-edition-choice", {profile: edition.profile_id, version: edition.content_version})];
    if (settings.roll_width_um) details.push(shellMessage("candidate-usable-width", {width: exportRollWidth.value.trim()}));
    if (settings.layout) details.push(exportPaperLayout.selectedOptions[0].textContent);
    releaseTargets.set(target, {request: {target, ...settings}, label, description: details.join(" · ")});
    clearProductionCheck();
    showReleaseTargets();
    setProductionButtons(prepareExport.disabled);
  });

  prepareReleaseTargets.addEventListener("click", () => {
    if (releaseTargetControls.disabled || releaseTargets.size === 0) return;
    return prepareCandidate({artifacts: Array.from(releaseTargets.values(), ({request}) => request)});
  });

  async function moveView(action) {
    const worker = active;
    if (worker === null) return;
    try {
      const moved = await worker.request("act", action);
      if (worker !== active) return;
      state = moved;
      paint();
      if (action.do === "pick" || action.do === "snap") {
        const missing = action.do === "snap"
          ? shellMessage("viewport-no-cut-vertex") : shellMessage("viewport-no-cut-edge");
        const description = moved.selected ? "" : missing;
        showStatus(moved.failed ? moved.status : description, moved.failed);
      }
      if (action.do === "select_piece") showStatus(moved.status, moved.failed);
      if (action.do === "set_measurement_unit" && moved.measurement_unit !== action.unit) {
        if (measurementUnits.value === action.unit) measurementUnits.value = moved.measurement_unit;
        showStatus(moved.status, true);
      }
    } catch (error) {
      if (worker === active) showStatus(error.message, true);
    }
  }

  function refit() {
    const {clientWidth: width, clientHeight: height} = stage;
    if (width > 0 && height > 0) moveView({do: "resize", width, height});
  }
  new ResizeObserver(refit).observe(stage);

  function zoomAtCenter(closer) {
    const x = Math.round(stage.clientWidth / 2);
    const y = Math.round(stage.clientHeight / 2);
    moveView({do: "zoom", closer, x, y});
  }

  function fit() {
    moveView({do: "fit"});
  }

  function stagePoint(event) {
    const box = stage.getBoundingClientRect();
    return {x: Math.round(event.clientX - box.left), y: Math.round(event.clientY - box.top)};
  }

  function selectAt(x, y, snapVertex) {
    moveView({do: snapVertex ? "snap" : "pick", x, y});
  }

  document.getElementById("zoom-in").addEventListener("click", () => zoomAtCenter(true));
  document.getElementById("zoom-out").addEventListener("click", () => zoomAtCenter(false));
  document.getElementById("fit-pattern").addEventListener("click", fit);
  measurementUnits.addEventListener("change", () => {
    moveView({do: "set_measurement_unit", unit: measurementUnits.value});
  });

  stage.addEventListener("wheel", (event) => {
    if (viewportControls.disabled || event.deltaY === 0) return;
    event.preventDefault();
    moveView({do: "zoom", closer: event.deltaY < 0, ...stagePoint(event)});
  }, {passive: false});

  function releaseDrag() {
    if (!drag) return;
    const {id} = drag;
    drag = null;
    stage.classList.remove("panning");
    if (stage.hasPointerCapture(id)) stage.releasePointerCapture(id);
  }

  stage.addEventListener("pointerdown", (event) => {
    if (viewportControls.disabled || drag || event.button !== 0) return;
    stage.focus({preventScroll: true});
    stage.setPointerCapture(event.pointerId);
    drag = {id: event.pointerId, ...stagePoint(event), panning: false};
  });

  function panDrag(event) {
    if (drag?.id !== event.pointerId) return;
    const {x, y} = stagePoint(event);
    if (x === drag.x && y === drag.y) return;
    if (!drag.panning && Math.hypot(x - drag.x, y - drag.y) < 3) return;
    drag.panning = true;
    stage.classList.add("panning");
    moveView({do: "pan", x: drag.x - x, y: drag.y - y});
    drag.x = x;
    drag.y = y;
  }

  stage.addEventListener("pointermove", panDrag);
  stage.addEventListener("pointerup", (event) => {
    if (drag?.id !== event.pointerId) return;
    panDrag(event);
    const panning = drag.panning;
    releaseDrag();
    if (panning) return;
    const {x, y} = stagePoint(event);
    if (x >= 0 && x < stage.clientWidth && y >= 0 && y < stage.clientHeight) {
      selectAt(x, y, event.shiftKey);
    }
  });
  for (const event of ["pointercancel", "lostpointercapture"]) {
    stage.addEventListener(event, ({pointerId}) => {
      if (drag?.id === pointerId) releaseDrag();
    });
  }

  const arrowPans = new Map([
    ["ArrowLeft", {x: -32, y: 0}], ["ArrowRight", {x: 32, y: 0}],
    ["ArrowUp", {x: 0, y: -32}], ["ArrowDown", {x: 0, y: 32}],
  ]);
  stage.addEventListener("keydown", (event) => {
    if (viewportControls.disabled || event.ctrlKey || event.metaKey || event.altKey) return;
    const pan = arrowPans.get(event.key);
    if (pan) moveView({do: "pan", ...pan});
    else if (event.key === "+" || event.key === "-") zoomAtCenter(event.key === "+");
    else if (event.key === "Home" || event.key === "0") fit();
    else if (event.key === "Enter") {
      selectAt(Math.round(stage.clientWidth / 2), Math.round(stage.clientHeight / 2), event.shiftKey);
    } else return;
    event.preventDefault();
  });

  setBusy(false);
  const storageRefused = Boolean(storageToken) && !browserStorage;
  showStatus(storageRefused ? shellMessage("project-storage-unavailable") : "", storageRefused);
}

start().catch((error) => showStatus(error.message, true));
