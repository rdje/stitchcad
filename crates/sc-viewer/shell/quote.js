"use strict";

function quoteBlocker(field) {
  switch (field) {
    case "pieces": return "Add draft pieces.";
    case "release_ease.mappings": return "Declare garment points of measure.";
    case "release_notions": return "Declare placed notions.";
    case "quote_issue": return "Set the style ID, issue version and date.";
    case "reference_repairs": return "Resolve the open geometry references in the draft.";
  }
  const match = /^(.*?)\[(.*)\](.*)$/.exec(field);
  if (match) {
    const [, scope, name, suffix] = match;
    switch (scope + suffix) {
      case "release_materials.assignments": return `Assign fabric to ${name}.`;
      case "release_ease.mappings.measurement": return `Add measurement instructions for ${name}.`;
      case "pieces.quantity": return `Set a positive cut quantity for ${name}.`;
      case "pieces.size": return `Set the size for ${name}.`;
      case "seams.stitch": return `Specify the stitch type and density for ${name}.`;
      case "seams.walk": return `Resolve the seam walk for ${name}.`;
      case "seams": return `Resolve the draft seam ${name}.`;
      case "release_notions": return `Check the notion and quantity for ${name}.`;
    }
  }
  return `Review the draft declaration for ${field}.`;
}

function quotePackDisplay(report) {
  const title = report.package_completeness === "passed"
    ? "Quote ready for review" : "Quote pack needs input";
  const {style_id, version, issue_date} = report.quote_issue;
  const issue = style_id ? `${style_id} · ${version} · ${issue_date} · ` : "";
  const context = `${issue}Design revision ${report.design_revision.revision} · Per garment · Unapproved`;
  const chart = report.points_of_measure;
  const sections = [
    ["Piece inventory", report.pieces.map(({name, size, cut_quantity, fabric}) => {
      const material = fabric.name ? `${fabric.name} · Revision ${fabric.revision}` : "Fabric open";
      return `${name} · ${size || "Size open"} · Cut ${cut_quantity} · ${material}`;
    })],
    ["Garment targets by size", (chart.sizes ?? []).flatMap(({size, measurements_um}) =>
      Object.entries(measurements_um).map(([name, value]) => `${size} · ${name} · ${value} µm`))],
    ["Measurement instructions", Object.entries(chart.instructions ?? {})
      .filter(([, instruction]) => instruction.landmarks)
      .map(([name, {landmarks, procedure, tolerance_um}]) =>
        `${name} · ${landmarks.join(" → ")} · ${procedure} · ±${tolerance_um} µm`)],
    ["Sewing", Object.entries(report.sewing.seams).map(([name, seam]) => {
      if (!seam.stitch) return `${name} · Seam references open`;
      const {type, spi} = seam.stitch;
      const stitch = type ? `${type} · ${spi} stitches per inch` : "Stitch settings open";
      return `${name} · ${seam.side_a} to ${seam.side_b} · ${stitch}`;
    })],
    ["Seam allowances", Object.entries(report.seam_allowances).flatMap(([piece, edges]) =>
      edges.map(({edge, segment, width_um, corner}) =>
        `${piece} · ${edge ?? `Segment ${segment}`} · ${width_um} µm · ${corner}`))],
    ["Notions", Object.entries(report.notions.items ?? {}).map(([name, notion]) => {
      const count = notion.state === "known" ? `${notion.quantity} placed` : "Quantity open";
      return `${name} · ${notion.kind.replaceAll("_", " ")} · ${count}`;
    })],
  ];
  return {title, context, blockers: report.blocking_fields.map(quoteBlocker),
    sections: sections.filter(([, rows]) => rows.length)};
}
