import { invoke } from "@tauri-apps/api/core";
import { shellMessage } from "./i18n";

type Point = { x: number; y: number };
type ViewportAction = (Point & (
  | { kind: "pan" }
  | { kind: "zoom"; closer: boolean }
  | { kind: "select"; reach: number; snap: boolean }
)) | { kind: "measure" };
type Request = { project: string; action: ViewportAction };
type EdgeMeasurement = { piece: string; length: string | null };
type ViewportLabel = { at: [number, number]; text: string };
type LabelBounds = Pick<DOMRect, "left" | "top" | "right" | "bottom">;
declare function drawAnnotations(
  context: CanvasRenderingContext2D,
  labels: ViewportLabel[],
  units: number,
  ratio: number,
  width: number,
  height: number,
  reserved: LabelBounds[],
): number;
type ViewportWindow = Window & {
  __STITCHCAD_VIEWPORT_PROJECT__?: string | null;
  __STITCHCAD_VIEWPORT_CHANGED__?: () => void;
  __STITCHCAD_VIEWPORT_MEASUREMENT_CHANGED__?: () => void;
  __STITCHCAD_VIEWPORT_LABELS__?: ViewportLabel[];
  __STITCHCAD_LABELS_CHANGED__?: () => void;
  __STITCHCAD_GTK_CHROME_CHANGED__?: (height: number) => void;
  __STITCHCAD_GTK_MEASUREMENT__?: [number, number, number];
};

function pixel(event: MouseEvent): Point {
  return {
    x: Math.round(event.clientX * window.devicePixelRatio),
    y: Math.round(event.clientY * window.devicePixelRatio),
  };
}

function mountAnnotations(
  viewport: HTMLElement,
  available: () => boolean,
  reserved: () => LabelBounds[],
) {
  const native = window as ViewportWindow;
  const annotations = document.createElement("canvas");
  annotations.className = "draft-annotations";
  annotations.dir = "ltr";
  annotations.setAttribute("role", "img");
  const context = annotations.getContext("2d");
  const notice = document.createElement("p");
  notice.className = "annotation-notice";
  notice.setAttribute("role", "status");
  notice.textContent = shellMessage("viewport-labels-omitted");
  notice.hidden = true;
  viewport.prepend(annotations, notice);

  let paintScheduled = false;
  function paintLabels() {
    paintScheduled = false;
    if (!context) return;
    const labels = available() ? native.__STITCHCAD_VIEWPORT_LABELS__ ?? [] : [];
    const ratio = window.devicePixelRatio;
    const width = Math.round(viewport.clientWidth * ratio);
    const height = Math.round(viewport.clientHeight * ratio);
    if (annotations.width !== width) annotations.width = width;
    if (annotations.height !== height) annotations.height = height;
    annotations.hidden = labels.length === 0;
    context.clearRect(0, 0, width, height);
    const title = labels.length
      ? shellMessage("viewport-annotations-with-labels", { labels: labels.map(({text}) => text).join(". ") })
      : shellMessage("viewport-annotations");
    if (annotations.getAttribute("aria-label") !== title) annotations.setAttribute("aria-label", title);
    const occupied = reserved();
    if (!notice.hidden) {
      const { left, top } = viewport.getBoundingClientRect();
      const box = notice.getBoundingClientRect();
      occupied.push({ left: box.left - left, top: box.top - top,
        right: box.right - left, bottom: box.bottom - top });
    }
    const omitted = drawAnnotations(context, labels, ratio, ratio, width, height, occupied);
    notice.hidden = omitted === 0;
  }

  function scheduleLabels() {
    if (paintScheduled) return;
    paintScheduled = true;
    requestAnimationFrame(paintLabels);
  }
  native.__STITCHCAD_LABELS_CHANGED__ = scheduleLabels;
  const layout = new ResizeObserver(scheduleLabels);
  layout.observe(viewport);
  layout.observe(notice);
  return scheduleLabels;
}

export function mountGtkAnnotations(root: HTMLElement, chromeHeight: number) {
  const native = window as ViewportWindow;
  const viewport = document.createElement("div");
  viewport.id = "viewport-input";
  viewport.className = "gtk-annotations";
  const resizeChrome = (height: number) => {
    viewport.style.top = `${height}px`;
    root.style.height = `${height}px`;
  };
  resizeChrome(chromeHeight);
  native.__STITCHCAD_GTK_CHROME_CHANGED__ = resizeChrome;
  root.after(viewport);
  mountAnnotations(viewport, () => true, () => {
    const [width, height, margin] = native.__STITCHCAD_GTK_MEASUREMENT__ ?? [0, 0, 0];
    if (width <= 0 || height <= 0) return [];
    const bottom = viewport.clientHeight - margin;
    return [{ left: margin, top: bottom - height, right: margin + width, bottom }];
  });
}

export function mountViewport(root: HTMLElement) {
  const native = window as ViewportWindow;
  const viewport = document.createElement("div");
  viewport.id = "viewport-input";
  viewport.setAttribute("role", "region");
  viewport.setAttribute("aria-label", shellMessage("viewport-region"));
  const error = document.createElement("p");
  error.className = "error";
  error.setAttribute("role", "status");
  const readout = document.createElement("div");
  readout.className = "viewport-readout";
  const label = document.createElement("label");
  label.append(shellMessage("viewport-measure-in"));
  const unitInput = document.createElement("select");
  for (const symbol of ["mm", "cm", "in"]) unitInput.add(new Option(symbol, symbol));
  label.append(unitInput);
  const measurement = document.createElement("p");
  measurement.className = "measurement";
  measurement.setAttribute("role", "status");
  const pieceName = document.createElement("span");
  const edgeLength = document.createElement("span");
  measurement.append(pieceName, edgeLength);
  readout.append(label, measurement);
  viewport.append(error, readout);
  root.append(viewport);

  let project: string | null = null;
  let drag: { id: number; previous: Point; panning: boolean } | null = null;
  let sending = false;
  const pending: Request[] = [];
  const scheduleLabels = mountAnnotations(viewport, () => project !== null, () =>
    [readout, error].map((element) => element.getBoundingClientRect())
      .filter(({ width, height }) => width > 0 && height > 0));

  function showMeasurement(edge: EdgeMeasurement | null) {
    pieceName.textContent = edge?.piece ?? "";
    edgeLength.textContent = edge ? ` · ${edge.length ?? shellMessage("viewport-length-unavailable")}` : "";
    measurement.hidden = edge === null;
  }

  function endDrag() {
    const active = drag;
    drag = null;
    viewport.classList.remove("panning");
    if (active && viewport.hasPointerCapture(active.id)) viewport.releasePointerCapture(active.id);
  }

  function projectChanged() {
    project = native.__STITCHCAD_VIEWPORT_PROJECT__ ?? null;
    pending.length = 0;
    error.textContent = "";
    showMeasurement(null);
    endDrag();
    viewport.classList.toggle("ready", project !== null);
    scheduleLabels();
  }

  async function sendActions() {
    sending = true;
    while (pending.length) {
      const request = pending.shift()!;
      const unit = unitInput.value;
      try {
        const edge = await invoke<EdgeMeasurement | null>("navigate_pointer", { ...request, unit });
        if (project === request.project) {
          error.textContent = "";
          if (unit === unitInput.value && (request.action.kind === "select" || request.action.kind === "measure")) {
            showMeasurement(edge);
          }
        }
      } catch (reason) {
        if (project === request.project) {
          error.textContent = typeof reason === "object" && reason !== null && "message" in reason
            && typeof reason.message === "string" ? reason.message : shellMessage("viewport-action-failed");
        }
      }
    }
    sending = false;
  }

  function enqueue(action: ViewportAction) {
    if (project === null) return;
    const last = pending.at(-1);
    if (action.kind === "pan" && last?.action.kind === "pan") {
      last.action.x += action.x;
      last.action.y += action.y;
    } else {
      pending.push({ project, action });
    }
    if (!sending) void sendActions();
  }

  native.__STITCHCAD_VIEWPORT_CHANGED__ = projectChanged;
  native.__STITCHCAD_VIEWPORT_MEASUREMENT_CHANGED__ = () => enqueue({ kind: "measure" });
  const layout = new ResizeObserver(scheduleLabels);
  for (const element of [readout, error]) layout.observe(element);
  projectChanged();
  label.addEventListener("pointerdown", (event) => event.stopPropagation());
  label.addEventListener("wheel", (event) => event.stopPropagation());
  unitInput.addEventListener("change", () => {
    showMeasurement(null);
    enqueue({ kind: "measure" });
  });

  viewport.addEventListener("wheel", (event) => {
    if (project === null || event.deltaY === 0) return;
    event.preventDefault();
    enqueue({ kind: "zoom", closer: event.deltaY < 0, ...pixel(event) });
  }, { passive: false });

  viewport.addEventListener("pointerdown", (event) => {
    if (project === null || !event.isPrimary || event.button !== 0 || drag) return;
    viewport.setPointerCapture(event.pointerId);
    drag = { id: event.pointerId, previous: pixel(event), panning: false };
  });

  function dragTo(event: PointerEvent) {
    if (drag?.id !== event.pointerId) return;
    const point = pixel(event);
    const x = drag.previous.x - point.x;
    const y = drag.previous.y - point.y;
    if (!x && !y) return;
    if (!drag.panning && Math.hypot(x, y) < 3 * window.devicePixelRatio) return;
    drag.panning = true;
    viewport.classList.add("panning");
    drag.previous = point;
    enqueue({ kind: "pan", x, y });
  }

  viewport.addEventListener("pointermove", dragTo);
  viewport.addEventListener("pointerup", (event) => {
    if (drag?.id !== event.pointerId) return;
    dragTo(event);
    const panning = drag.panning;
    endDrag();
    if (!panning && event.clientX >= 0 && event.clientX < viewport.clientWidth
        && event.clientY >= 0 && event.clientY < viewport.clientHeight) {
      enqueue({
        kind: "select",
        ...pixel(event),
        reach: Math.round(8 * window.devicePixelRatio),
        snap: event.shiftKey,
      });
    }
  });
  for (const name of ["pointercancel", "lostpointercapture"] as const) {
    viewport.addEventListener(name, (event) => {
      if (drag?.id === event.pointerId) endDrag();
    });
  }
}
