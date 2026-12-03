import { invoke } from "@tauri-apps/api/core";
import { useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import { mountGtkAnnotations, mountViewport } from "./viewport";
import "./style.css";

type DraftPiece = { name: string; size: string; quantity: number };
type Drawing =
  | { status: "ready"; piece_count: number; piece_list: DraftPiece[] }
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
  const [pieceListOpen, setPieceListOpen] = useState(false);
  const opening = state.kind === "opening";
  const drawing = project?.drawing;
  const viewportReady = drawing?.status === "ready" && drawing.piece_count > 0;
  const pieces = drawing?.status === "ready" ? drawing.piece_list : [];
  const showingPieces = pieceListOpen && pieces.length > 0;

  async function openProject(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (opening || moving) return;
    setViewError(null);
    setState({ kind: "opening" });
    try {
      const next = await invoke<Project>("inspect_project", { path });
      setProject(next);
      if (next.drawing?.status !== "ready" || next.drawing.piece_list.length === 0) {
        setPieceListOpen(false);
      }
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
        {drawing?.status === "ready" && (
          <fieldset className="view-controls" aria-label="Viewport controls" aria-busy={moving}
            disabled={!viewportReady || opening}>
            <button type="button" aria-label="Zoom out" onClick={() => navigate("zoom_out")}>−</button>
            <button type="button" aria-label="Zoom in" onClick={() => navigate("zoom_in")}>+</button>
            <button type="button" onClick={() => navigate("fit")}>Fit pattern</button>
            {pieces.length > 0 && (
              <button type="button" aria-controls="draft-piece-list" aria-expanded={showingPieces}
                onClick={() => setPieceListOpen((open) => !open)}>Piece list</button>
            )}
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
        <div className="project-panel">
          {project && pieces.length > 0 && (
            <section className="piece-list" id="draft-piece-list" aria-labelledby="piece-list-title"
              hidden={!showingPieces} tabIndex={0}>
              <table>
                <caption id="piece-list-title">
                  Draft pieces <span>{project.path} · revision {project.revision}</span>
                </caption>
                <thead>
                  <tr><th scope="col">Piece</th><th scope="col">Size</th><th scope="col">Cut</th></tr>
                </thead>
                <tbody>
                  {pieces.map((piece) => (
                    <tr key={piece.name}>
                      <th scope="row">{piece.name}</th>
                      <td>{piece.size}</td>
                      <td>{piece.quantity}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>
          )}
          <div className="status" role="status">
            {opening && <p>Opening project…</p>}
            {project && !showingPieces && (
              <dl className="project">
                <dt>Project</dt><dd>{project.path}</dd>
                <dt>Saved revision</dt><dd>{project.revision}</dd>
                {drawing?.status === "ready" && <>
                  <dt>Pieces</dt><dd>{drawing.piece_count}</dd>
                </>}
              </dl>
            )}
            {drawing?.status === "ready" && !showingPieces && (
              <ul className="legend" aria-label="Pattern lines">
                <li>Cut</li><li>Sew</li><li>Notch</li>
              </ul>
            )}
            {viewError && <p className="error">{viewError}</p>}
            {drawing?.status === "unavailable" && (
              <p className="error">Drawing unavailable. {drawing.message}</p>
            )}
          </div>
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
