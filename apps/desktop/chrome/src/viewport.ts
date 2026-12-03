import { invoke } from "@tauri-apps/api/core";

type Point = { x: number; y: number };
type ViewportAction = Point & (
  | { kind: "pan" }
  | { kind: "zoom"; closer: boolean }
  | { kind: "select"; reach: number; snap: boolean }
);
type Request = { project: string; action: ViewportAction };
type EdgeMeasurement = { piece: string; length: string | null };
type ViewportWindow = Window & {
  __STITCHCAD_VIEWPORT_PROJECT__?: string | null;
  __STITCHCAD_VIEWPORT_CHANGED__?: () => void;
};

function pixel(event: MouseEvent): Point {
  return {
    x: Math.round(event.clientX * window.devicePixelRatio),
    y: Math.round(event.clientY * window.devicePixelRatio),
  };
}

export function mountViewport(root: HTMLElement) {
  const native = window as ViewportWindow;
  const viewport = document.createElement("div");
  viewport.id = "viewport-input";
  viewport.setAttribute("role", "region");
  viewport.setAttribute("aria-label", "Pattern viewport");
  const error = document.createElement("p");
  error.className = "error";
  error.setAttribute("role", "status");
  const measurement = document.createElement("p");
  measurement.className = "measurement";
  measurement.setAttribute("role", "status");
  viewport.append(error, measurement);
  root.append(viewport);

  let project: string | null = null;
  let drag: { id: number; previous: Point; panning: boolean } | null = null;
  let sending = false;
  const pending: Request[] = [];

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
    measurement.textContent = "";
    endDrag();
    viewport.classList.toggle("ready", project !== null);
  }

  async function sendActions() {
    sending = true;
    while (pending.length) {
      const request = pending.shift()!;
      try {
        const edge = await invoke<EdgeMeasurement | null>("navigate_pointer", request);
        if (project === request.project) {
          error.textContent = "";
          if (request.action.kind === "select") {
            measurement.textContent = edge ? `${edge.piece} · ${edge.length ?? "Length unavailable"}` : "";
          }
        }
      } catch (reason) {
        if (project === request.project) {
          error.textContent = typeof reason === "object" && reason !== null && "message" in reason
            && typeof reason.message === "string" ? reason.message : "The viewport action failed.";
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
  projectChanged();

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
