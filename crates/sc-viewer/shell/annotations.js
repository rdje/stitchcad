"use strict";

function wrapAnnotation(context, text, width, maxLines) {
  const lines = [];
  let line = "";
  for (const word of text.trim().split(/\s+/u)) {
    const joined = line ? `${line} ${word}` : word;
    if (context.measureText(joined).width <= width) {
      line = joined;
      continue;
    }
    if (line) lines.push(line);
    if (lines.length >= maxLines) return null;
    line = "";
    for (const character of word) {
      if (line && context.measureText(line + character).width > width) {
        lines.push(line);
        if (lines.length >= maxLines) return null;
        line = "";
      }
      line += character;
    }
  }
  if (line) lines.push(line);
  return lines;
}

function drawAnnotations(context, labels, units, ratio, width, height, reserved) {
  const margin = 5 * ratio;
  const padding = 4 * ratio;
  const gap = 3 * ratio;
  const lineHeight = 14 * ratio;
  const maxTextWidth = Math.min(205 * ratio, width - 2 * (margin + padding));
  const maxLines = Math.floor((height - 2 * (margin + padding)) / lineHeight);
  if (maxTextWidth <= 0 || maxLines <= 0) return labels.length;

  context.font = `${11 * ratio}px system-ui, sans-serif`;
  context.textBaseline = "top";
  context.lineWidth = ratio;
  const placed = [];
  const occupied = reserved.map(({left, top, right, bottom}) => ({
    left: left * ratio, top: top * ratio, right: right * ratio, bottom: bottom * ratio,
  }));
  let omitted = 0;
  for (const {at, text} of labels) {
    const [x, y] = at.map((coordinate) => coordinate / units * ratio);
    if (!Number.isFinite(x) || !Number.isFinite(y) || x < 0 || y < 0 || x > width || y > height) continue;
    const lines = wrapAnnotation(context, text, maxTextWidth, maxLines);
    if (!lines) { omitted += 1; continue; }
    if (!lines.length) continue;
    const textWidth = lines.reduce((widest, line) => Math.max(widest, context.measureText(line).width), 0);
    const labelWidth = Math.min(maxTextWidth, Math.ceil(textWidth)) + 2 * padding;
    const labelHeight = lines.length * lineHeight + 2 * padding;
    const maxTop = height - margin - labelHeight;
    if (maxTop < margin) { omitted += 1; continue; }

    const left = Math.max(margin, Math.min(x - labelWidth / 2, width - margin - labelWidth));
    const right = left + labelWidth;
    let box;
    for (const shift of [0, -1, 1, -2, 2, -3, 3]) {
      const top = Math.max(margin, Math.min(y - labelHeight / 2 + shift * (labelHeight + gap), maxTop));
      const bottom = top + labelHeight;
      if (occupied.every((other) => right + gap <= other.left || left >= other.right + gap ||
          bottom + gap <= other.top || top >= other.bottom + gap)) {
        box = {left, top, right, bottom};
        break;
      }
    }
    if (!box) { omitted += 1; continue; }
    occupied.push(box);
    placed.push({...box, x, y, lines});
  }

  for (const {left, top, right, bottom, x, y} of placed) {
    const attachX = Math.max(left, Math.min(x, right));
    const attachY = Math.max(top, Math.min(y, bottom));
    if (attachX !== x || attachY !== y) {
      context.strokeStyle = "#61796c";
      context.beginPath();
      context.moveTo(x, y);
      context.lineTo(attachX, attachY);
      context.stroke();
    }
  }

  for (const {left, top, right, bottom, lines} of placed) {
    context.fillStyle = "#f6f7f3";
    context.fillRect(left, top, right - left, bottom - top);
    context.strokeStyle = "#c3d6c9";
    context.strokeRect(left, top, right - left, bottom - top);
    context.fillStyle = "#25332e";
    lines.forEach((line, index) => {
      context.fillText(line, left + padding, top + padding + index * lineHeight, maxTextWidth);
    });
  }
  return omitted;
}
