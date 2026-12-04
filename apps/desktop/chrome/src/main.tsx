import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import { mountGtkAnnotations, mountViewport } from "./viewport";
import "./style.css";

type CheckedCut = {
  state: "known";
  cutting_side: "face" | "wrong_side";
  cut_on_fold: boolean;
  fold_edge: string | null;
  mirroring: "single" | "mirrored_pairs" | { handedness: "left" | "right"; companion: string };
  label: { fabric: string; colorway: string };
};
type MaterialAssignment =
  | { state: "known"; name: string; revision: string; source: string }
  | { state: "unknown"; reason?: string };
type DraftPiece = {
  name: string;
  size: string;
  quantity: number;
  layer_index: number | null;
  labels: string[];
  cut_instructions: CheckedCut | { state: "unknown" } | null;
  material_assignment: MaterialAssignment | null;
};
type Drawing =
  | {
      status: "ready";
      piece_count: number;
      piece_list: DraftPiece[];
      view: string;
      cut_plan_notice: string | null;
      material_notice: string | null;
      size_set: { sample: string; sizes: string[] } | null;
      size_set_notice: string | null;
    }
  | { status: "unavailable"; message: string };
type Project = { path: string; revision: string; drawing: Drawing | null };
type Navigation = "zoom_in" | "zoom_out" | "fit";
type PieceSelection = { view: string; piece: string | null };
type OpenState =
  | { kind: "idle" }
  | { kind: "opening" }
  | { kind: "failed"; message: string };
type RegenerationReport = {
  revision: string;
  sizes: {
    size: string;
    canonical_sha256: string;
    seams: { seam: string; finding: "matches" | "declared_ease" | "defect" }[];
  }[];
};
type Regeneration =
  | { kind: "idle" }
  | { kind: "running" }
  | { kind: "ready"; report: RegenerationReport }
  | { kind: "failed"; message: string };

const seamFindings = { matches: "Matches", declared_ease: "Declared ease", defect: "Defect" };

function errorMessage(error: unknown, fallback = "The saved project could not be opened.") {
  if (typeof error === "object" && error !== null && "message" in error
      && typeof error.message === "string") {
    return error.message;
  }
  return typeof error === "string" ? error : fallback;
}

function cutInstructionFields(cut: CheckedCut) {
  const pair = cut.mirroring;
  let mirroring = "Single";
  if (pair === "mirrored_pairs") mirroring = "Mirrored pairs";
  else if (typeof pair === "object") {
    const hand = pair.handedness === "left" ? "Left" : "Right";
    mirroring = `${hand} · paired with ${pair.companion}`;
  }
  return [
    ["Cutting side", cut.cutting_side === "face" ? "Face up" : "Wrong side up"],
    ["Fabric fold", cut.cut_on_fold ? `On ${cut.fold_edge}` : "Cut flat"],
    ["Mirroring", mirroring], ["Label fabric", cut.label.fabric], ["Colorway", cut.label.colorway],
  ];
}

function App() {
  const [path, setPath] = useState("");
  const [project, setProject] = useState<Project | null>(null);
  const [state, setState] = useState<OpenState>({ kind: "idle" });
  const [moving, setMoving] = useState(false);
  const [viewError, setViewError] = useState<string | null>(null);
  const [panel, setPanel] = useState<"pieces" | "grading" | null>(null);
  const [selection, setSelection] = useState<PieceSelection | null>(null);
  const [regeneration, setRegeneration] = useState<Regeneration>({ kind: "idle" });
  const opening = state.kind === "opening";
  const projectBusy = opening || regeneration.kind === "running";
  const drawing = project?.drawing;
  const viewportReady = drawing?.status === "ready" && drawing.piece_count > 0;
  const pieces = drawing?.status === "ready" ? drawing.piece_list : [];
  const showingPieces = panel === "pieces" && viewportReady;
  const showingGrading = panel === "grading" && viewportReady;
  const showingPanel = showingPieces || showingGrading;
  const currentPiece = drawing?.status === "ready" && selection?.view === drawing.view
    ? pieces.find(({ name }) => name === selection.piece) : undefined;
  const cut = currentPiece?.cut_instructions;
  const cutNotice = drawing?.status === "ready" ? drawing.cut_plan_notice : null;
  const material = currentPiece?.material_assignment;
  const materialNotice = drawing?.status === "ready" ? drawing.material_notice : null;
  const sizeSet = drawing?.status === "ready" ? drawing.size_set : null;
  const sizeSetNotice = drawing?.status === "ready" ? drawing.size_set_notice : null;

  useEffect(() => {
    function selectionChanged(event: Event) {
      setSelection((event as CustomEvent<PieceSelection>).detail);
    }
    window.addEventListener("stitchcad-piece-selection", selectionChanged);
    return () => window.removeEventListener("stitchcad-piece-selection", selectionChanged);
  }, []);

  async function openProject(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (projectBusy || moving) return;
    setViewError(null);
    setState({ kind: "opening" });
    try {
      const next = await invoke<Project>("inspect_project", { path });
      setProject(next);
      setRegeneration({ kind: "idle" });
      if (next.drawing?.status !== "ready" || next.drawing.piece_list.length === 0) {
        setPanel(null);
      }
      setState({ kind: "idle" });
    } catch (error) {
      setState({ kind: "failed", message: errorMessage(error) });
    }
  }

  async function changeView(operation: () => Promise<unknown>, fallback: string) {
    if (!viewportReady || projectBusy || moving) return;
    setMoving(true);
    setViewError(null);
    try {
      await operation();
    } catch (error) {
      setViewError(errorMessage(error, fallback));
    } finally {
      setMoving(false);
    }
  }

  function navigate(action: Navigation) {
    return changeView(() => invoke("navigate_viewport", { action }), "The viewport movement failed.");
  }

  function selectPiece(piece: string) {
    if (drawing?.status !== "ready") return;
    const { view } = drawing;
    return changeView(() => invoke("select_viewport_piece", { view, piece }), "The piece could not be selected.");
  }

  async function regenerateSizes() {
    if (projectBusy || moving || !sizeSet || drawing?.status !== "ready") return;
    setRegeneration({ kind: "running" });
    try {
      const report = await invoke<string>("regenerate_sizes", { view: drawing.view });
      setRegeneration({ kind: "ready", report: JSON.parse(report) as RegenerationReport });
    } catch (error) {
      setRegeneration({ kind: "failed", message: errorMessage(error, "The sizes could not be regenerated.") });
    }
  }

  return (
    <>
      <header className="bar">
        <span>StitchCAD</span>
        {drawing?.status === "ready" && (
          <fieldset className="view-controls" aria-label="Viewport controls" aria-busy={moving}
            disabled={!viewportReady || projectBusy}>
            <button type="button" aria-label="Zoom out" onClick={() => navigate("zoom_out")}>−</button>
            <button type="button" aria-label="Zoom in" onClick={() => navigate("zoom_in")}>+</button>
            <button type="button" onClick={() => navigate("fit")}>Fit pattern</button>
            {viewportReady && <>
              <button type="button" aria-controls="draft-piece-list" aria-expanded={showingPieces}
                onClick={() => setPanel(showingPieces ? null : "pieces")}>Piece list</button>
              <button type="button" aria-controls="grading-panel" aria-expanded={showingGrading}
                onClick={() => setPanel(showingGrading ? null : "grading")}>Grading</button>
            </>}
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
                autoComplete="off" spellCheck={false} required disabled={projectBusy} />
              <button type="submit" disabled={projectBusy || moving || !path.trim()}>Open</button>
            </div>
            <p className="hint" id="path-hint">Use a path relative to the StitchCAD checkout.</p>
          </form>
          {state.kind === "failed" && <p className="error" role="alert">{state.message}</p>}
        </section>
        <div className="project-panel">
          {project && pieces.length > 0 && (
            <section className="project-details piece-list" id="draft-piece-list" aria-labelledby="piece-list-title"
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
                      <th scope="row">
                        <button type="button" className="piece-choice" disabled={projectBusy}
                          aria-current={currentPiece?.name === piece.name ? "true" : undefined}
                          aria-controls="piece-layer piece-label-preview piece-cut-preview piece-material-preview"
                          onClick={() => selectPiece(piece.name)}>{piece.name}</button>
                      </th>
                      <td>{piece.size}</td>
                      <td>{piece.quantity}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <dl className="piece-layer" id="piece-layer" hidden={!currentPiece}>
                <dt>Assembly layer</dt><dd>{currentPiece?.layer_index ?? "Unspecified"}</dd>
              </dl>
              <section className="piece-label-preview" id="piece-label-preview"
                aria-labelledby="piece-label-title" hidden={!currentPiece}>
                <h2 id="piece-label-title">Draft label text</h2>
                {currentPiece && (currentPiece.labels.length > 0 ? (
                  <ul>{currentPiece.labels.map((text, index) => <li key={index}>{text}</li>)}</ul>
                ) : <p>This piece has no labels in the draft.</p>)}
              </section>
              <section className="piece-cut-preview" id="piece-cut-preview"
                aria-labelledby="piece-cut-title" hidden={!currentPiece}>
                <h2 id="piece-cut-title">Cut instructions</h2>
                {cut?.state === "known" ? (
                  <dl>{cutInstructionFields(cut).map(([label, value]) => (
                    <div key={label}><dt>{label}</dt><dd>{value}</dd></div>
                  ))}</dl>
                ) : <p>{cutNotice ?? "This piece has no declared cut instructions."}</p>}
              </section>
              <section className="piece-material-preview" id="piece-material-preview"
                aria-labelledby="piece-material-title" hidden={!currentPiece}>
                <h2 id="piece-material-title">Material assignment</h2>
                {material?.state === "known" ? (
                  <dl>
                    <div><dt>Material</dt><dd>{material.name}</dd></div>
                    <div><dt>Revision</dt><dd>{material.revision}</dd></div>
                    <div><dt>Source</dt><dd>{material.source}</dd></div>
                  </dl>
                ) : <p>{materialNotice ?? material?.reason ?? "No material is assigned to this piece."}</p>}
              </section>
            </section>
          )}
          {project && viewportReady && (
            <section className="project-details grading-panel" id="grading-panel" aria-labelledby="grading-title"
              hidden={!showingGrading} tabIndex={0}>
              <h2 id="grading-title">Grading <span>{project.path} · revision {project.revision}</span></h2>
              {sizeSet ? <>
                <dl><dt>Base size</dt><dd>{sizeSet.sample}</dd></dl>
                <ol aria-label="Declared size order" role="list">
                  {sizeSet.sizes.map((size) => <li key={size}>{size}</li>)}
                </ol>
                <button className="regenerate-sizes" type="button" disabled={projectBusy || moving}
                  onClick={regenerateSizes}>Regenerate from recipe</button>
                <div role="status" className="regeneration-status">
                  {regeneration.kind === "running" && <p>Regenerating each size from the recipe…</p>}
                  {regeneration.kind === "failed" && <p className="error">{regeneration.message}</p>}
                </div>
                {regeneration.kind === "ready" && <section className="regeneration-result" aria-labelledby="regeneration-title">
                  <h3 id="regeneration-title">Recipe results · revision {regeneration.report.revision}</h3>
                  {regeneration.report.sizes.map((size) => {
                    const defects = size.seams.filter(({ finding }) => finding === "defect").length;
                    return <details key={size.size}>
                      <summary>{size.size} · {defects ? `Seam defects ${defects}` : "Regenerated"}</summary>
                      <p>SHA-256 {size.canonical_sha256}</p>
                      {size.seams.length ? <ul>{size.seams.map(({ seam, finding }) => (
                        <li key={seam}>{seam} · {seamFindings[finding]}</li>
                      ))}</ul> : <p>No seams declared.</p>}
                    </details>;
                  })}
                </section>}
              </> : <p>{sizeSetNotice ?? "This draft has no declared size set."}</p>}
            </section>
          )}
          <div className="status" role="status">
            {opening && <p>Opening project…</p>}
            {project && !showingPanel && (
              <dl className="project">
                <dt>Project</dt><dd>{project.path}</dd>
                <dt>Saved revision</dt><dd>{project.revision}</dd>
                {drawing?.status === "ready" && <>
                  <dt>Pieces</dt><dd>{drawing.piece_count}</dd>
                </>}
              </dl>
            )}
            {drawing?.status === "ready" && !showingPanel && (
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
