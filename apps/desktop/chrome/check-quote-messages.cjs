const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { FluentBundle, FluentResource } = require("@fluent/bundle");
const ts = require("typescript");

const root = process.argv[2] ?? ".";
const cataloguePath = "apps/desktop/chrome/src/locales/en.ftl";
const read = (file) => readFileSync(join(root, file), "utf8");
const resource = new FluentResource(read(cataloguePath));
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

const structuralAttributes = new Set(["id", "type", "role", "className", "aria-controls", "aria-labelledby"]);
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
    && ["request", "addEventListener", "setAttribute", "createElement"].includes(callee.name.text);
}

function useMessage(id, origin) {
  if (used.has(id)) return;
  const entry = messages.get(id);
  if (entry?.value == null) {
    problem(origin, `Missing quote message ${id}`);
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

function checkScope(scope) {
  if (!scope) return;
  walk(scope, (node) => {
    if (messageCall(node)) {
      const id = node.arguments[0];
      if (id && ts.isStringLiteral(id)) useMessage(id.text, id);
      else problem(node, "Quote messages require a literal catalogue ID");
    }
    if ((ts.isJsxText(node) && node.text.trim())
        || (ts.isStringLiteralLike(node) && node.text.trim() && !isStructuralLiteral(node))
        || (ts.isTemplateExpression(node)
            && (node.head.text.trim() || node.templateSpans.some(({ literal }) => literal.text.trim())))) {
      problem(node, "Inline quote text belongs in the Fluent catalogue");
    }
  });
}

checkScope(parse("crates/sc-viewer/shell/quote.js", ts.ScriptKind.JS));
checkScope(functionScope(parse("apps/desktop/chrome/src/main.tsx", ts.ScriptKind.TSX), "QuotePackControls"));
const browser = parse("apps/web/app.js", ts.ScriptKind.JS);
for (const name of ["configureQuoteControls", "showQuotePack", "quoteRows"]) {
  checkScope(functionScope(browser, name));
}
const handlers = new Map([["previewQuotePack", 0], ["saveQuotePack", 0]]);
walk(browser, (node) => {
  if (!ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression)) return;
  const { expression, name } = node.expression;
  if (name.text !== "addEventListener" || !ts.isIdentifier(expression) || !handlers.has(expression.text)) return;
  handlers.set(expression.text, handlers.get(expression.text) + 1);
  checkScope(node);
});
for (const [name, count] of handlers) {
  if (count !== 1) failures.push(`${browser.fileName} needs one ${name} handler to check, found ${count}`);
}

for (const id of messages.keys()) {
  if (id.startsWith("quote-") && !used.has(id)) console.warn(`Unused quote message ${id}`);
}
if (failures.length) {
  for (const failure of failures) console.error(failure);
  process.exitCode = 1;
} else {
  console.log(`Quote messages: ${used.size} catalogue IDs checked in both shells and the shared report.`);
}
