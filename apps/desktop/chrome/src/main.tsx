import { invoke } from "@tauri-apps/api/core";
import { useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import { mountGtkAnnotations, mountViewport } from "./viewport";
import "./style.css";

type Drawing =
  | { status: "ready"; piece_count: number }
  | { status: "unavailable"; message: string };
type Project = { path: string; revision: string; drawing: Drawing | null };
type Navigation = "zoom_in" | "zoom_out" | "fit";
type OpenState =
  | { kind: "idle" }
  | { kind: "opening" }
  | { kind: "failed"; message: string };

function errorMessage(error: unknown, fallback = "The saved project could not be opened.") {
  if (typeof error === "object" && error !== null && "message" in error
      && typeof error.message === "string") {
    return error.message;
  }
  return typeof error === "string" ? error : fallback;
}

function App() {
  const [path, setPath] = useState("");
  const [project, setProject] = useState<Project | null>(null);
  const [state, setState] = useState<OpenState>({ kind: "idle" });
  const [moving, setMoving] = useState(false);
  const [viewError, setViewError] = useState<string | null>(null);
  const opening = state.kind === "opening";
  const viewportReady = project?.drawing?.status === "ready" && project.drawing.piece_count > 0;

  async function openProject(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (opening || moving) return;
    setViewError(null);
    setState({ kind: "opening" });
    try {
      setProject(await invoke<Project>("inspect_project", { path }));
      setState({ kind: "idle" });
    } catch (error) {
      setState({ kind: "failed", message: errorMessage(error) });
    }
  }

  async function navigate(action: Navigation) {
    if (!viewportReady || opening || moving) return;
    setMoving(true);
    setViewError(null);
    try {
      await invoke("navigate_viewport", { action });
    } catch (error) {
      setViewError(errorMessage(error, "The viewport movement failed."));
    } finally {
      setMoving(false);
    }
  }

  return (
    <>
      <header className="bar">
        <span>StitchCAD</span>
        {project?.drawing?.status === "ready" && (
          <fieldset className="view-controls" aria-label="Viewport controls" aria-busy={moving}
            disabled={!viewportReady || opening}>
            <button type="button" aria-label="Zoom out" onClick={() => navigate("zoom_out")}>−</button>
            <button type="button" aria-label="Zoom in" onClick={() => navigate("zoom_in")}>+</button>
            <button type="button" onClick={() => navigate("fit")}>Fit pattern</button>
          </fieldset>
        )}
      </header>
      <main>
        <section aria-labelledby="open-title">
          <h1 id="open-title">Open a project</h1>
          <form onSubmit={openProject} aria-busy={opening}>
            <label htmlFor="project-path">Project folder</label>
            <div className="open-row">
              <input id="project-path" name="path" value={path}
                onChange={(event) => setPath(event.currentTarget.value)}
                placeholder="target/projects/skirt" aria-describedby="path-hint"
                autoComplete="off" spellCheck={false} required disabled={opening} />
              <button type="submit" disabled={opening || moving || !path.trim()}>Open</button>
            </div>
            <p className="hint" id="path-hint">Use a path relative to the StitchCAD checkout.</p>
          </form>
          {state.kind === "failed" && <p className="error" role="alert">{state.message}</p>}
        </section>
        <div className="status" role="status">
          {opening && <p>Opening project…</p>}
          {project && (
            <dl className="project">
              <dt>Project</dt><dd>{project.path}</dd>
              <dt>Saved revision</dt><dd>{project.revision}</dd>
              {project.drawing?.status === "ready" && <>
                <dt>Pieces</dt><dd>{project.drawing.piece_count}</dd>
              </>}
            </dl>
          )}
          {project?.drawing?.status === "ready" && (
            <>
              <ul className="legend" aria-label="Pattern lines">
                <li>Cut</li><li>Sew</li><li>Notch</li>
              </ul>
              {viewError && <p className="error">{viewError}</p>}
            </>
          )}
          {project?.drawing?.status === "unavailable" && (
            <p className="error">Drawing unavailable. {project.drawing.message}</p>
          )}
        </div>
      </main>
    </>
  );
}

const root = document.getElementById("root");
if (root) {
  if ("__STITCHCAD_VIEWPORT__" in window) mountViewport(root);
  else {
    const native = window as Window & { __STITCHCAD_GTK_CHROME_HEIGHT__?: number };
    if (native.__STITCHCAD_GTK_CHROME_HEIGHT__ !== undefined) {
      mountGtkAnnotations(root, native.__STITCHCAD_GTK_CHROME_HEIGHT__);
    }
    createRoot(root).render(<App />);
  }
}
