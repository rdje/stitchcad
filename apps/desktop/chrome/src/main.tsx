import { invoke } from "@tauri-apps/api/core";
import { useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import "./style.css";

type Project = { path: string; revision: string };
type OpenState =
  | { kind: "idle" }
  | { kind: "opening" }
  | { kind: "opened"; project: Project }
  | { kind: "failed"; message: string };

function errorMessage(error: unknown) {
  if (typeof error === "object" && error !== null && "message" in error
      && typeof error.message === "string") {
    return error.message;
  }
  return typeof error === "string" ? error : "The saved project could not be opened.";
}

function App() {
  const [path, setPath] = useState("");
  const [state, setState] = useState<OpenState>({ kind: "idle" });
  const opening = state.kind === "opening";

  async function openProject(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setState({ kind: "opening" });
    try {
      const project = await invoke<Project>("inspect_project", { path });
      setState({ kind: "opened", project });
    } catch (error) {
      setState({ kind: "failed", message: errorMessage(error) });
    }
  }

  return (
    <>
      <header className="bar">StitchCAD</header>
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
              <button type="submit" disabled={opening || !path.trim()}>Open</button>
            </div>
            <p className="hint" id="path-hint">Use a path relative to the StitchCAD checkout.</p>
          </form>
          <div className="status" role="status">
            {opening && <p>Opening project…</p>}
            {state.kind === "opened" && (
              <dl className="project">
                <dt>Project</dt><dd>{state.project.path}</dd>
                <dt>Saved revision</dt><dd>{state.project.revision}</dd>
              </dl>
            )}
          </div>
          {state.kind === "failed" && <p className="error" role="alert">{state.message}</p>}
        </section>
      </main>
    </>
  );
}

const root = document.getElementById("root");
if (root) createRoot(root).render(<App />);
