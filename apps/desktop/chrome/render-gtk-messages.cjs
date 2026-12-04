const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const fluent = require("@fluent/bundle");

const root = process.argv[2] ?? ".";
const pseudoPreview = process.argv[3] === "--pseudo-preview";
const formatter = readFileSync(join(root, "crates/sc-viewer/shell/i18n.js"), "utf8");
const createMessage = runInNewContext(`${formatter}\ncreateShellMessage`);
const catalogue = readFileSync(join(__dirname, "src/locales/en.ftl"), "utf8");
const message = createMessage("en", fluent, catalogue, pseudoPreview);
const labels = {
  measure_in: message("viewport-measure-in"),
  length_unavailable: message("viewport-length-unavailable"),
};
if (Object.values(labels).some((label) => !label.trim() || label.includes("\0"))) {
  throw new Error("GTK measurement labels must be nonempty text without NUL characters.");
}
process.stdout.write(`${JSON.stringify(labels)}\n`);
