"use strict";

function quoteOrderSettings(values) {
  const counts = [];
  for (const [size, input] of values) {
    const value = input.trim();
    if (!value) continue;
    const quantity = value.replace(/^0+/, "");
    if (!/^[0-9]+$/.test(quantity)) return {invalidSize: size};
    counts.push(JSON.stringify(size) + ":" + quantity);
  }
  // Keep the whole-number digits as text until Rust parses the request.
  return {request: counts.length ? '{"order_quantities":{' + counts.join(",") + "}}" : undefined};
}

function quoteBlocker(field, message) {
  switch (field) {
    case "pieces": return message("quote-block-pieces");
    case "release_ease.mappings": return message("quote-block-targets");
    case "release_notions": return message("quote-block-notions");
    case "quote_issue": return message("quote-block-issue");
    case "reference_repairs": return message("quote-block-references");
  }
  const match = /^(.*?)\[(.*)\](.*)$/.exec(field);
  if (match) {
    const [, scope, name, suffix] = match;
    switch (scope + suffix) {
      case "release_materials.assignments": return message("quote-block-fabric", {name});
      case "release_ease.mappings.measurement": return message("quote-block-instructions", {name});
      case "pieces.quantity": return message("quote-block-quantity", {name});
      case "pieces.size": return message("quote-block-size", {name});
      case "seams.stitch": return message("quote-block-stitch", {name});
      case "seams.walk": return message("quote-block-walk", {name});
      case "seams": return message("quote-block-seam", {name});
      case "release_notions": return message("quote-block-notion", {name});
    }
  }
  return message("quote-block-draft", {field});
}

function quotePackDisplay(report, message) {
  const title = report.package_completeness === "passed"
    ? message("quote-ready") : message("quote-needs-input");
  const {style_id, version, issue_date} = report.quote_issue;
  const {revision} = report.design_revision;
  const identity = {style: style_id, version, date: issue_date, revision};
  let context;
  if (report.order_quantities) {
    context = style_id ? message("quote-context-order-issued", identity) : message("quote-context-order", {revision});
  } else {
    context = style_id ? message("quote-context-issued", identity) : message("quote-context", {revision});
  }
  const chart = report.points_of_measure;
  const sections = [
    [message("quote-pieces"), report.pieces.map(({name, size, cut_quantity, fabric}) => {
      const material = fabric.name ? message("quote-fabric", {name: fabric.name, revision: fabric.revision})
        : message("quote-fabric-open");
      return message("quote-piece", {name, size: size || message("quote-size-open"), quantity: cut_quantity, material});
    })],
    [message("quote-targets"), (chart.sizes ?? []).flatMap(({size, measurements_um}) =>
      Object.entries(measurements_um).map(([name, targetUm]) => message("quote-target", {size, name, targetUm})))],
    [message("quote-instructions"), Object.entries(chart.instructions ?? {})
      .filter(([, instruction]) => instruction.landmarks)
      .map(([name, {landmarks: [firstLandmark, secondLandmark], procedure, tolerance_um: toleranceUm}]) =>
        message("quote-instruction", {name, firstLandmark, secondLandmark, procedure, toleranceUm}))],
    [message("quote-sewing"), Object.entries(report.sewing.seams).map(([name, seam]) => {
      if (!seam.stitch) return message("quote-seam-open", {name});
      const {type, spi} = seam.stitch;
      const stitch = type ? message("quote-stitch", {type, spi}) : message("quote-stitch-open");
      return message("quote-seam", {name, sideA: seam.side_a, sideB: seam.side_b, stitch});
    })],
    [message("quote-allowances"), Object.entries(report.seam_allowances).flatMap(([piece, edges]) =>
      edges.map(({edge, segment, width_um: widthUm, corner}) => message("quote-allowance", {
        piece, edge: edge ?? message("quote-segment", {segment}), widthUm, corner: message("quote-corner", {corner}),
      })))],
    [message("quote-notions"), Object.entries(report.notions.items ?? {}).map(([name, notion]) => {
      const kind = message("quote-notion-kind", {kind: notion.kind});
      const count = notion.state === "known" ? message("quote-notion-count", {quantity: notion.quantity})
        : message("quote-notion-count-open");
      return message("quote-notion", {name, kind, count});
    })],
  ];
  if (report.order_quantities) {
    const {by_size, total_quantity} = report.order_quantities;
    sections.unshift([message("quote-order-heading"), [
      ...by_size.map(({size, quantity}) => message("quote-order-row", {size, quantity})),
      message("quote-order-total", {quantity: total_quantity}),
    ]]);
  }
  return {title, context, blockers: report.blocking_fields.map((field) => quoteBlocker(field, message)),
    sections: sections.filter(([, rows]) => rows.length)};
}
