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

async function createPatternViewport(stage, surface, overlay, reportBackend, forceCanvas = false) {
  // The Rust shell supplies the pattern geometry and annotation anchors. The renderer positions them on screen.
  const SHADER = `
  struct Size { size: vec2f }
  @group(0) @binding(0) var<uniform> viewport: Size;
  struct Out { @builtin(position) at: vec4f, @location(0) color: vec4f }
  @vertex fn vs(@location(0) at: vec2f, @location(1) color: vec4f) -> Out {
    return Out(vec4f(at.x / viewport.size.x * 2 - 1, 1 - at.y / viewport.size.y * 2, 0, 1), color);
  }
  @fragment fn fs(input: Out) -> @location(0) vec4f { return input.color; }`;
  const STYLE = {
    cut: {color: [0, 0, 0, 1], width: 1.5},
    sew: {color: [0.35, 0.35, 0.35, 1], width: 1, dash: [6, 4]},
    grain: {color: [0.05, 0.3, 0.75, 1], width: 1},
    internal: {color: [0.5, 0.1, 0.6, 1], width: 1},
    notch: {color: [0.8, 0.1, 0.1, 1], width: 2},
    selected: {color: [1, 0.45, 0, 1], width: 4},
  };
  const css = ([r, g, b, a]) => `rgba(${r * 255},${g * 255},${b * 255},${a})`;

  const labelContext = overlay?.getContext("2d");

  // The picture as stretches of a line, in device pixels: both renderers draw exactly these.
  function stretches(state, ratio) {
    const units = state.pixel_units, out = [];
    const add = (points, style) => {
      for (let at = 0; at + 3 < points.length; at += 2) {
        const x0 = points[at] / units * ratio, y0 = points[at + 1] / units * ratio, x1 = points[at + 2] / units * ratio, y1 = points[at + 3] / units * ratio;
        if (!style.dash) { out.push({x0, y0, x1, y1, style}); continue; }
        const length = Math.hypot(x1 - x0, y1 - y0), on = style.dash[0] * ratio, off = style.dash[1] * ratio;
        for (let t = 0; t < length; t += on + off) {
          const a = t / length, b = Math.min(1, (t + on) / length);
          out.push({x0: x0 + (x1 - x0) * a, y0: y0 + (y1 - y0) * a, x1: x0 + (x1 - x0) * b, y1: y0 + (y1 - y0) * b, style});
        }
      }
    };
    for (const line of state.lines) add(line.points, STYLE[line.kind]);
    const selected = state.selected;
    if (selected?.kind === "vertex") {
      if (selected.points.length >= 2) {
        const [x, y] = selected.points;
        const radius = 5 * units;
        add([x - radius, y, x, y - radius, x + radius, y, x, y + radius, x - radius, y], STYLE.selected);
      }
    } else if (selected) {
      add(selected.points, STYLE.selected);
    }
    return out;
  }

  class WebGpu {
    static async make() {
      if (!navigator.gpu) return null;
      const adapter = await navigator.gpu.requestAdapter();
      if (!adapter) return null;
      const device = await adapter.requestDevice();
      const lost = {now: false};
      device.lost.then(() => { lost.now = true; });
      // Before the canvas is claimed, because a canvas given to WebGPU can never be drawn in 2D afterwards.
      if (!(await WebGpu.works(device, navigator.gpu.getPreferredCanvasFormat()))) return null;
      const context = surface.getContext("webgpu");
      if (!context) return null;
      const shell = new WebGpu();
      shell.name = "WebGPU";
      shell.lost = lost;
      shell.device = device;
      shell.context = context;
      shell.format = navigator.gpu.getPreferredCanvasFormat();
      shell.uniforms = device.createBuffer({size: 16, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST});
      const module = device.createShaderModule({code: SHADER});
      shell.pipeline = device.createRenderPipeline({
        layout: "auto",
        vertex: {module, entryPoint: "vs", buffers: [{arrayStride: 24, attributes: [
          {shaderLocation: 0, offset: 0, format: "float32x2"}, {shaderLocation: 1, offset: 8, format: "float32x4"}]}]},
        fragment: {module, entryPoint: "fs", targets: [{format: shell.format}]},
        primitive: {topology: "triangle-list"},
        multisample: {count: 4},
      });
      shell.binding = device.createBindGroup({layout: shell.pipeline.getBindGroupLayout(0), entries: [{binding: 0, resource: {buffer: shell.uniforms}}]});
      return shell;
    }
    // A device that cannot clear one pixel and read it back is no renderer here, whatever it reports. A machine with no
    // GPU can offer WebGPU that draws nothing, and then the 2D canvas draws instead (D418).
    static async works(device, format) {
      try {
        const texture = device.createTexture({size: [1, 1], format, usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC});
        const buffer = device.createBuffer({size: 256, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ});
        const encoder = device.createCommandEncoder();
        encoder.beginRenderPass({colorAttachments: [{view: texture.createView(), clearValue: {r: 1, g: 0, b: 0, a: 1},
          loadOp: "clear", storeOp: "store"}]}).end();
        encoder.copyTextureToBuffer({texture}, {buffer, bytesPerRow: 256}, [1, 1]);
        device.queue.submit([encoder.finish()]);
        await buffer.mapAsync(GPUMapMode.READ);
        const pixel = new Uint8Array(buffer.getMappedRange().slice(0, 4));
        buffer.unmap(); buffer.destroy(); texture.destroy();
        return pixel[format.startsWith("bgra") ? 2 : 0] === 255 && pixel[1] === 0;
      } catch (error) {
        return false;
      }
    }
    prepare(width, height) {
      const {device, context} = this;
      if (surface.width !== width || surface.height !== height || !this.target) {
        surface.width = width; surface.height = height;
        context.configure({device, format: this.format, alphaMode: "opaque"});
        if (this.target) this.target.destroy();
        this.target = device.createTexture({size: [width, height], sampleCount: 4, format: this.format, usage: GPUTextureUsage.RENDER_ATTACHMENT});
      }
    }
    draw(lines, width, height) {
      this.prepare(width, height);
      this.render(lines, width, height, this.context.getCurrentTexture().createView());
    }
    // The picture as the GPU drew it, read back through a buffer, which every adapter supports. Copying a WebGPU canvas
    // into a 2D one gives transparent pixels on some, such as SwiftShader's, so a check could read nothing as ink (D418).
    async read(lines, width, height) {
      const {device} = this;
      this.prepare(width, height);
      const resolved = device.createTexture({size: [width, height], format: this.format,
        usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC});
      this.render(lines, width, height, resolved.createView());
      const row = Math.ceil(width * 4 / 256) * 256;
      const buffer = device.createBuffer({size: row * height, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ});
      const encoder = device.createCommandEncoder();
      encoder.copyTextureToBuffer({texture: resolved}, {buffer, bytesPerRow: row}, [width, height]);
      device.queue.submit([encoder.finish()]);
      await buffer.mapAsync(GPUMapMode.READ);
      const bytes = new Uint8Array(buffer.getMappedRange());
      const image = new ImageData(width, height);
      const red = this.format.startsWith("bgra") ? 2 : 0;
      for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
          const from = y * row + x * 4, to = (y * width + x) * 4;
          image.data[to] = bytes[from + red]; image.data[to + 1] = bytes[from + 1];
          image.data[to + 2] = bytes[from + 2 - red]; image.data[to + 3] = 255;
        }
      }
      buffer.unmap(); buffer.destroy(); resolved.destroy();
      const copy = document.createElement("canvas");
      copy.width = width; copy.height = height;
      copy.getContext("2d").putImageData(image, 0, 0);
      return copy;
    }
    render(lines, width, height, view) {
      const {device} = this;
      const data = new Float32Array(lines.length * 36);
      let at = 0;
      for (const {x0, y0, x1, y1, style} of lines) {
        const length = Math.hypot(x1 - x0, y1 - y0) || 1, half = style.width * (width / stage.clientWidth) / 2;
        const nx = -(y1 - y0) / length * half, ny = (x1 - x0) / length * half;
        for (const [x, y] of [[x0 + nx, y0 + ny], [x1 + nx, y1 + ny], [x1 - nx, y1 - ny], [x0 + nx, y0 + ny], [x1 - nx, y1 - ny], [x0 - nx, y0 - ny]]) {
          data[at++] = x; data[at++] = y;
          data[at++] = style.color[0]; data[at++] = style.color[1]; data[at++] = style.color[2]; data[at++] = style.color[3];
        }
      }
      device.queue.writeBuffer(this.uniforms, 0, new Float32Array([width, height, 0, 0]));
      if (!this.vertices || this.vertices.size < data.byteLength) {
        if (this.vertices) this.vertices.destroy();
        this.vertices = device.createBuffer({size: Math.max(data.byteLength, 1 << 16) * 2, usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST});
      }
      device.queue.writeBuffer(this.vertices, 0, data);
      const encoder = device.createCommandEncoder();
      const pass = encoder.beginRenderPass({colorAttachments: [{view: this.target.createView(), resolveTarget: view,
        clearValue: {r: 1, g: 1, b: 1, a: 1}, loadOp: "clear", storeOp: "discard"}]});
      pass.setPipeline(this.pipeline);
      pass.setBindGroup(0, this.binding);
      pass.setVertexBuffer(0, this.vertices);
      pass.draw(at / 6);
      pass.end();
      device.queue.submit([encoder.finish()]);
    }
  }

  // A browser with no WebGPU still gets the same picture, from the same lines.
  class Plain {
    constructor(name) { this.name = name || "2D canvas: this browser has no WebGPU that draws"; this.context = surface.getContext("2d"); }
    draw(lines, width, height) {
      surface.width = width; surface.height = height;
      const context = this.context;
      context.fillStyle = "#fff"; context.fillRect(0, 0, width, height);
      for (const {x0, y0, x1, y1, style} of lines) {
        context.strokeStyle = css(style.color);
        context.lineWidth = style.width * (width / stage.clientWidth);
        context.beginPath(); context.moveTo(x0, y0); context.lineTo(x1, y1); context.stroke();
      }
    }
    async read() {
      const copy = document.createElement("canvas");
      copy.width = surface.width; copy.height = surface.height;
      copy.getContext("2d").drawImage(surface, 0, 0);
      return copy;
    }
  }

  let renderer = (!forceCanvas && (await WebGpu.make().catch(() => null))) || new Plain(forceCanvas ? "2D canvas: asked for" : undefined);
  // WebGPU can stop after it started, when its device is lost. A canvas WebGPU has claimed cannot be drawn in 2D, so a
  // fresh one takes its place, and the drawing goes on in 2D and says so (D418).
  const fallBack = (reason) => {
    const fresh = document.createElement("canvas");
    fresh.id = "surface";
    surface.replaceWith(fresh);
    surface = fresh;
    renderer = new Plain("2D canvas: WebGPU stopped, " + reason);
    reportBackend(renderer.name);
  };
  reportBackend(renderer.name);

  function size() {
    const ratio = window.devicePixelRatio || 1;
    return [ratio, Math.max(1, Math.round(stage.clientWidth * ratio)), Math.max(1, Math.round(stage.clientHeight * ratio))];
  }
  function paint(state, reserved) {
    if (renderer.lost && renderer.lost.now) fallBack("its device was lost");
    const [ratio, width, height] = size();
    const lines = stretches(state, ratio);
    try {
      renderer.draw(lines, width, height);
    } catch (error) {
      if (renderer instanceof Plain) throw error;
      fallBack(String(error.message || error).slice(0, 80));
      renderer.draw(lines, width, height);
    }
    return paintAnnotations(state, reserved);
  }

  function paintAnnotations(state, reserved = []) {
    if (!labelContext) return 0;
    const [ratio, width, height] = size();
    if (overlay.width !== width || overlay.height !== height) {
      overlay.width = width;
      overlay.height = height;
    }
    labelContext.clearRect(0, 0, width, height);
    const description = ["Draft annotations", ...state.labels.map(({text}) => text)].join(". ");
    if (overlay.getAttribute("aria-label") !== description) overlay.setAttribute("aria-label", description);
    return drawAnnotations(labelContext, state.labels, state.pixel_units, ratio, width, height, reserved);
  }
  return {
    paint,
    paintAnnotations,
    drawing: () => renderer.name,
    snapshot: async (state) => {
      paint(state);
      let [ratio, width, height] = size();
      let copy;
      try {
        copy = await renderer.read(stretches(state, ratio), width, height);
      } catch (error) {
        if (renderer instanceof Plain) throw error;
        fallBack(String(error && error.message || error).slice(0, 80));
        paint(state);
        [ratio, width, height] = size();
        copy = await renderer.read(stretches(state, ratio), width, height);
      }
      if (overlay) copy.getContext("2d").drawImage(overlay, 0, 0);
      return copy;
    },
  };
}
