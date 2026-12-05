const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const fluent = require("@fluent/bundle");
const { FluentBundle, FluentResource } = fluent;
const ts = require("typescript");

const root = process.argv[2] ?? ".";
const cataloguePath = "apps/desktop/chrome/src/locales/en.ftl";
const read = (file) => readFileSync(join(root, file), "utf8");
const catalogue = read(cataloguePath);
const resource = new FluentResource(catalogue);
const messages = new Map(resource.body.map((entry) => [entry.id, entry]));
const used = new Set();
const failures = new FluentBundle("en").addResource(resource).map((error) => String(error));

function parse(file, kind) {
  return ts.createSourceFile(file, read(file), ts.ScriptTarget.Latest, true, kind);
}

function walk(node, visit) {
  visit(node);
  ts.forEachChild(node, (child) => walk(child, visit));
}

function problem(node, message) {
  const file = node.getSourceFile();
  const { line } = file.getLineAndCharacterOfPosition(node.getStart());
  failures.push(`${file.fileName}:${line + 1} ${message}`);
}

function functionScope(file, name) {
  const body = file.statements.find((node) => ts.isFunctionDeclaration(node) && node.name?.text === name)?.body;
  if (!body) failures.push(`${file.fileName} has no ${name} function to check`);
  return body;
}

function messageCall(node) {
  return ts.isCallExpression(node) && ts.isIdentifier(node.expression)
    && ["message", "shellMessage"].includes(node.expression.text);
}

const structuralAttributes = new Set(["id", "type", "role", "className", "aria-controls", "aria-labelledby",
  "aria-describedby", "inputMode", "autoComplete"]);
const machineComparisons = new Set([ts.SyntaxKind.EqualsEqualsEqualsToken,
  ts.SyntaxKind.ExclamationEqualsEqualsToken, ts.SyntaxKind.InKeyword]);

function isStructuralLiteral(node) {
  const parent = node.parent;
  if (ts.isExpressionStatement(parent) && ts.isSourceFile(parent.parent) && node.text === "use strict") return true;
  if (ts.isCaseClause(parent) && parent.expression === node) return true;
  if (ts.isBinaryExpression(parent) && machineComparisons.has(parent.operatorToken.kind)) return true;
  if (ts.isPropertyAssignment(parent) && parent.name.getText() === "kind" && parent.initializer === node) return true;
  const attribute = ts.isJsxExpression(parent) ? parent.parent : parent;
  if (ts.isJsxAttribute(attribute)) return structuralAttributes.has(attribute.name.getText());
  if (!ts.isCallExpression(parent)) return false;
  const argument = parent.arguments.indexOf(node);
  if (messageCall(parent)) return argument === 0;
  const callee = parent.expression;
  if (ts.isIdentifier(callee)) {
    return (callee.text === "invoke" && argument === 0) || (callee.text === "offerExport" && argument === 2);
  }
  return ts.isPropertyAccessExpression(callee) && argument === 0
    && (["request", "addEventListener", "setAttribute", "createElement", "getElementById"].includes(callee.name.text)
      || (callee.name.text === "join" && node.text === ", ")
      || (callee.name.text === "replaceAll" && node.text === "_"));
}

function useMessage(id, origin) {
  if (used.has(id)) return;
  const entry = messages.get(id);
  if (entry?.value == null) {
    problem(origin, `Missing shell message ${id}`);
    return;
  }
  used.add(id);
  followReferences(entry.value, origin);
}

function followReferences(value, origin) {
  if (value === null || typeof value !== "object") return;
  if (value.type === "mesg") useMessage(value.name, origin);
  if (value.type === "term") useMessage(`-${value.name}`, origin);
  for (const child of Object.values(value)) followReferences(child, origin);
}

function messageArguments(id) {
  const names = new Set();
  const visited = new Set();
  function collect(value) {
    if (value === null || typeof value !== "object" || visited.has(value)) return;
    visited.add(value);
    if (value.type === "var") names.add(value.name);
    if (value.type === "mesg") collect(messages.get(value.name)?.value);
    for (const child of Object.values(value)) collect(child);
  }
  collect(messages.get(id)?.value);
  return names;
}

function checkArguments(id, call) {
  const args = call.arguments[1];
  if (args && !ts.isObjectLiteralExpression(args)) return;
  const fields = args?.properties ?? [];
  if (fields.some((field) => ts.isSpreadAssignment(field) || ts.isComputedPropertyName(field.name))) return;
  const supplied = new Set(fields.map((field) => field.name.getText().replace(/^['"]|['"]$/g, "")));
  for (const name of messageArguments(id)) {
    if (!supplied.has(name)) problem(call, `Missing argument ${name} for ${id}`);
  }
}

function checkMessages(file) {
  walk(file, (node) => {
    if (!messageCall(node)) return;
    const id = node.arguments[0];
    if (!id || !ts.isStringLiteral(id)) {
      problem(node, "Shell messages require a literal catalogue ID");
      return;
    }
    useMessage(id.text, id);
    checkArguments(id.text, node);
  });
}

function checkInlineCopy(scope) {
  if (!scope) return;
  walk(scope, (node) => {
    if ((ts.isJsxText(node) && node.text.trim())
        || (ts.isStringLiteralLike(node) && node.text.trim() && !isStructuralLiteral(node))
        || (ts.isTemplateExpression(node)
            && (node.head.text.trim() || node.templateSpans.some(({ literal }) => literal.text.trim())))) {
      problem(node, "Inline interface text belongs in the Fluent catalogue");
    }
  });
}

function checkRendering() {
  const formatter = read("crates/sc-viewer/shell/i18n.js");
  const createMessage = runInNewContext(`${formatter}\ncreateShellMessage`);
  const ordinary = createMessage("en", fluent, catalogue);
  const expanded = createMessage("en", fluent, catalogue, true);
  const exact = "9007199254740993";
  for (const id of used) {
    if (id.startsWith("-")) continue;
    const args = Object.fromEntries([...messageArguments(id)].map((name) => [name, exact]));
    try {
      const plain = ordinary(id, args);
      const preview = expanded(id, args);
      if (!plain.trim() || !preview.startsWith("⟦") || !preview.endsWith("⟧")) {
        failures.push(`${cataloguePath} ${id} did not render in both preview modes`);
      }
    } catch (error) {
      failures.push(`${cataloguePath} ${id} could not render: ${error.message}`);
    }
  }
  if (failures.length) return;
  if (expanded("quote-preview").length <= ordinary("quote-preview").length + 2) {
    failures.push(`${cataloguePath} quote-preview did not expand its text`);
  }
  const target = { size: "M", name: "Waist", targetUm: exact };
  if (!ordinary("quote-target", target).includes(exact) || !expanded("quote-target", target).includes(`‹${exact}›`)) {
    failures.push(`${cataloguePath} quote-target lost the exact value or its preview markers`);
  }
  const edge = { piece: "skirt_front", length: "660.000 mm" };
  const edgePreview = expanded("viewport-cut-edge", edge);
  if (!ordinary("viewport-cut-edge", edge).includes(edge.length)
      || !edgePreview.includes(`‹${edge.length}›`) || !edgePreview.includes(`‹${edge.piece}›`)) {
    failures.push(`${cataloguePath} viewport-cut-edge lost the measured length or piece name`);
  }
}

const quote = parse("crates/sc-viewer/shell/quote.js", ts.ScriptKind.JS);
const desktop = parse("apps/desktop/chrome/src/main.tsx", ts.ScriptKind.TSX);
const desktopViewport = parse("apps/desktop/chrome/src/viewport.ts", ts.ScriptKind.TS);
const browser = parse("apps/web/app.js", ts.ScriptKind.JS);
for (const file of [quote, desktop, desktopViewport, browser]) checkMessages(file);
for (const name of ["quoteBlocker", "quotePackDisplay"]) {
  checkInlineCopy(functionScope(quote, name));
}
for (const name of ["QuotePackControls", "cutInstructionFields", "ExtremeSizeChecks", "GradingResults",
  "profileArtifactEffect", "profileValueLabel"]) {
  checkInlineCopy(functionScope(desktop, name));
}
for (const name of ["configureQuoteControls", "showQuotePack", "quoteRows",
  "configureProjectControls", "configureViewportControls", "viewportSelection",
  "configurePieceControls", "showPieceCut", "showPieceMaterial",
  "configureProfileSetupControls", "configureProfileParameterControls", "configureProfileTargetControls",
  "configureProfileRuleControls", "configureProfileRequirementControls", "configureProfileCitationControls",
  "configureProfileObservationControls", "configureProfileWithdrawalControls", "artifactEffectLabel", "profileValueLabel",
  "configureDraftExportControls",
  "configureGradingControls", "showGrading", "showGradeComparison", "showExtremeChecks", "showGradingResult"]) {
  checkInlineCopy(functionScope(browser, name));
}
const handlers = new Map([["previewQuotePack", 0], ["saveQuotePack", 0]]);
walk(browser, (node) => {
  if (!ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression)) return;
  const { expression, name } = node.expression;
  if (name.text !== "addEventListener" || !ts.isIdentifier(expression) || !handlers.has(expression.text)) return;
  handlers.set(expression.text, handlers.get(expression.text) + 1);
  checkInlineCopy(node);
});
for (const [name, count] of handlers) {
  if (count !== 1) failures.push(`${browser.fileName} needs one ${name} handler to check, found ${count}`);
}

for (const id of messages.keys()) {
  if (!used.has(id)) console.warn(`Unused shell message ${id}`);
}
if (!failures.length) checkRendering();
if (failures.length) {
  for (const failure of failures) console.error(failure);
  process.exitCode = 1;
} else {
  console.log(`Shell messages: ${used.size} catalogue IDs checked and rendered in normal and expanded modes.`);
}
