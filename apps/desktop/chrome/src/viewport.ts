import { invoke } from "@tauri-apps/api/core";

type Point = { x: number; y: number };
type Move = Point & ({ kind: "pan" } | { kind: "zoom"; closer: boolean });
type Request = { project: string; action: Move };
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
  viewport.append(error);
  root.append(viewport);

  let project: string | null = null;
  let drag: { id: number; previous: Point } | null = null;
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
    endDrag();
    viewport.classList.toggle("ready", project !== null);
  }

  async function sendMoves() {
    sending = true;
    while (pending.length) {
      const request = pending.shift()!;
      try {
        await invoke("navigate_pointer", request);
        if (project === request.project) error.textContent = "";
      } catch (reason) {
        if (project === request.project) {
          error.textContent = typeof reason === "object" && reason !== null && "message" in reason
            && typeof reason.message === "string" ? reason.message : "The viewport movement failed.";
        }
      }
    }
    sending = false;
  }

  function move(action: Move) {
    if (project === null) return;
    const last = pending.at(-1);
    if (action.kind === "pan" && last?.action.kind === "pan") {
      last.action.x += action.x;
      last.action.y += action.y;
    } else {
      pending.push({ project, action });
    }
    if (!sending) void sendMoves();
  }

  native.__STITCHCAD_VIEWPORT_CHANGED__ = projectChanged;
  projectChanged();

  viewport.addEventListener("wheel", (event) => {
    if (project === null || event.deltaY === 0) return;
    event.preventDefault();
    move({ kind: "zoom", closer: event.deltaY < 0, ...pixel(event) });
  }, { passive: false });

  viewport.addEventListener("pointerdown", (event) => {
    if (project === null || !event.isPrimary || event.button !== 0 || drag) return;
    viewport.setPointerCapture(event.pointerId);
    drag = { id: event.pointerId, previous: pixel(event) };
    viewport.classList.add("panning");
  });

  function dragTo(event: PointerEvent) {
    if (drag?.id !== event.pointerId) return;
    const point = pixel(event);
    const x = drag.previous.x - point.x;
    const y = drag.previous.y - point.y;
    drag.previous = point;
    if (x || y) move({ kind: "pan", x, y });
  }

  viewport.addEventListener("pointermove", dragTo);
  viewport.addEventListener("pointerup", (event) => {
    if (drag?.id !== event.pointerId) return;
    dragTo(event);
    endDrag();
  });
  for (const name of ["pointercancel", "lostpointercapture"] as const) {
    viewport.addEventListener(name, (event) => {
      if (drag?.id === event.pointerId) endDrag();
    });
  }
}
