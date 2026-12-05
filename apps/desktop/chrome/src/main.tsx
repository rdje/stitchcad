import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import { shellMessage } from "./i18n";
import { mountGtkAnnotations, mountViewport } from "./viewport";
import "./style.css";

type CheckedCut = {
  state: "known";
  cutting_side: "face" | "wrong_side";
  mirroring: "single" | "mirrored_pairs" | { handedness: "left" | "right"; companion: string };
  label: { fabric: string; colorway: string };
} & ({ cut_on_fold: true; fold_edge: string } | { cut_on_fold: false; fold_edge: null });
type MaterialAssignment =
  | { state: "known"; name: string; revision: string; source: string }
  | { state: "unknown"; reason?: string };
type CutCopy = { id: string; name: string; orientation: "authored" | "reflected" };
type DraftPiece = {
  name: string;
  size: string;
  quantity: number;
  layer_index: number | null;
  labels: string[];
  cut_instructions: CheckedCut | { state: "unknown" } | null;
  cut_copies?: CutCopy[];
  material_assignment: MaterialAssignment | null;
};
type AuthoredDraft = {
  size: string;
  pieces: { name: string; quantity: number; mirror_of: string | null; cut_copies?: CutCopy[] }[];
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
  | { status: "unavailable"; message: string; authored?: AuthoredDraft };
type Project = { path: string; revision: string; session: string | null; drawing: Drawing | null };
type Navigation = "zoom_in" | "zoom_out" | "fit";
type PieceSelection = { view: string; piece: string | null };
type OpenState =
  | { kind: "idle" }
  | { kind: "opening" }
  | { kind: "failed"; message: string };
type GradeComparison = {
  provenance: "regenerations" | "received";
  compared: number;
  not_compared?: string[];
  classes: { class: string; bound_um?: number }[];
  findings: { size: string; quantity: string; difference_um: string; class: string; owner: string }[];
};
type GradeFamily = {
  sizes: {
    size: string;
    canonical_sha256: string;
    seams: { seam: string; finding: "matches" | "declared_ease" | "defect" }[];
    conflicts?: { contour: string; at_sample: string; here: string }[];
  }[];
};
type ExtremeCheck = {
  size: string;
  check: string;
  verdict: "holds" | "fails" | "no_limit";
  class: string;
  detail: string;
};
type ExtremeReport = { through: string; checks: ExtremeCheck[] };
type GradingReport = { revision: string; equivalence?: GradeComparison } & (GradeFamily | ExtremeReport);
type Grading =
  | { kind: "idle" }
  | { kind: "running"; message: string }
  | { kind: "ready"; report: GradingReport }
  | { kind: "failed"; message: string };
type ExportState =
  | { kind: "idle" }
  | { kind: "running" }
  | { kind: "saved"; files: string[] }
  | { kind: "failed"; message: string; field?: string };
type DraftExportArtifact =
  | { format: "dxf" }
  | { format: "hpgl"; rollWidthUm: number }
  | { format: "pdf"; layout: string };
type DraftExportRequest = {
  profileId: string;
  contentVersion: string;
  artifact: DraftExportArtifact;
  notchContext: string | null;
  replace: boolean;
};
const draftFormatLabels = {
  dxf: shellMessage("draft-format-named-dxf"),
  hpgl: shellMessage("draft-format-hpgl"),
  pdf: shellMessage("draft-format-pdf-preview"),
};
const draftPaperLabels = new Map([
  ["a0", shellMessage("draft-paper-a0")],
  ["a0_tiled", shellMessage("draft-paper-a0-tiled")],
  ["a3_tiled", shellMessage("draft-paper-a3-tiled")],
  ["a4_tiled", shellMessage("draft-paper-a4-tiled")],
]);
type ProductionReport = {
  profile_content_sha256: string;
  factory_candidate_fields?: Record<string, { value?: ProfileValue }>;
  artifact_hashes: Record<string, { byte_length: string; sha256: string }>;
};
type ProductionDependency = {
  field: string;
  owner: { kind: "design"; id: string; revision: string }
    | { kind: "factory_profile"; profile_id: string; content_version: string };
} & (
  { state: string; disposition: string }
  | { decision: { state: string; disposition: string } }
);
type ProductionManifest = {
  design_revision: { revision: string };
  validation_results: { package_completeness: string };
  resolved_profile_versions: { profile_content_sha256: string }[];
  artifact_hashes: ProductionReport["artifact_hashes"];
  unresolved_assumptions: ProductionDependency[];
};
type ProductionReview = "check" | "manifest";
type ReleaseCandidate = {
  manifest_path: string;
  package_identity: { digest: string };
};
type QuotePackDisplay = {
  title: string;
  context: string;
  blockers: string[];
  sections: [label: string, rows: string[]][];
};
declare function quotePackDisplay(report: unknown, message: typeof shellMessage): QuotePackDisplay;
declare function quoteOrderSettings(values: Iterable<readonly [size: string, value: string]>): {
  request?: string;
  invalidSize?: string;
};
type QuotePreview =
  | { kind: "idle" }
  | { kind: "running" }
  | { kind: "ready"; display: QuotePackDisplay }
  | { kind: "failed"; message: string };
type DraftExportResult = ExportState
  | { kind: "checking"; review: ProductionReview; job?: string; canceling?: boolean; cancelError?: string }
  | { kind: "canceled"; review: ProductionReview }
  | { kind: "preparing" }
  | { kind: "candidate"; receipt: ReleaseCandidate }
  | { kind: "manifest"; manifest: ProductionManifest }
  | { kind: "checked"; report: ProductionReport };
type ProfileChoice = { label: string; value: string | boolean | null };
type ProfileSetup = {
  identity: { field: string; label: string; hint?: string }[];
  questions: { field: string; label: string; prompt: string; choices: ProfileChoice[] }[];
  choose_answer: string;
  required_value: string;
};
type ProfileValue = string | boolean | ProfileValue[] | { [field: string]: ProfileValue };
type ProfileParameterState = "known" | "unknown" | "assumed" | "preference" | "choice";
type ProfileParameter = {
  name: string;
  type: string;
  state: ProfileParameterState;
  value?: ProfileValue;
  domain?: ProfileValue[];
  default?: ProfileValue;
  artifact_effect?: "blocks_release" | "blocks_all";
  resolve?: "ask_human";
  evidence?: string[];
  provenance?: string;
  transformation_stage?: "post_grade_pre_export";
};
type ProfileEdition = {
  profile_id: string;
  content_version: string;
  system: { vendor: string; product: string; version_range: string[] };
  accepts: string[];
  parameters: ProfileParameter[];
  constraints_ast: { id: string }[];
  rule_explanations?: Record<string, string>;
};
type ProfileObservation = {
  id: string;
  claim: { profile_id: string; content_version: string; parameter: string; value: ProfileValue };
  system: { vendor: string; product: string; version: string };
  target: string;
  import_settings: Record<string, unknown>;
  artifact_hashes: Record<string, string>;
  observer: string;
  date: string;
  procedure: string;
  result: "accepted" | "rejected" | "inconclusive";
  supersedes?: string;
};
type ProfileEvidence = { status: "active" | "superseded" | "revoked"; observation: ProfileObservation };
type ProfileEvidenceScope = {
  scope: Pick<ProfileObservation, "claim" | "system" | "target" | "import_settings" | "artifact_hashes" | "procedure">;
  badge: ProfileObservation["result"] | "conflicting" | "revoked";
  matches_value: boolean;
  observations: (Pick<ProfileObservation, "id" | "result" | "observer" | "date"> & { status: ProfileEvidence["status"] })[];
};
type ProfileUncertainty = {
  content_version: string;
  fields: { parameter: ProfileParameter; evidence_scopes: ProfileEvidenceScope[] }[];
  format_options: ProfileFormatOption[];
};
type ProfileFormatStage = "draft" | "preview" | "production";
type ProfileFormatOption = { target: string; stages: ProfileFormatStage[] };
type ProfileFormatDecision = {
  parameter: ProfileParameter;
  disposition: "permit" | "badge" | "sidecar" | "block";
  preference_badge: boolean;
  resolution: "ask_human" | "solve_choice" | null;
};
type ProfileFormatReport = { target: string; stage: ProfileFormatStage; format_fields: ProfileFormatDecision[] };
type ProfileFormatCheck =
  | { kind: "idle" | "checking" }
  | { kind: "ready"; report: ProfileFormatReport }
  | { kind: "failed"; message: string };
type ProfileUncertaintyLoad =
  | { kind: "loading" }
  | { kind: "ready"; report: ProfileUncertainty; catalog: ParameterCatalog }
  | { kind: "failed"; message: string };
type ProfileEvidenceLookup =
  | { kind: "loading" }
  | { kind: "ready"; observations: ProfileEvidence[] }
  | { kind: "failed"; message: string };
type ProfileEditorMode = "parameters" | "targets" | "rules" | "requirement" | "evidence" | "observation" | "withdrawal";
type ProfileObservationPreview = { observation: ProfileObservation; path: string; review: string };
type ProfileObservationReview =
  | { kind: "idle" | "preparing" }
  | { kind: "ready"; proposal: ProfileObservationPreview; saveError?: string }
  | { kind: "failed"; message: string };
type ProfileWithdrawalPreview = {
  revocation: { id: string; revokes: string; observer: string; date: string; reason: string };
  observation: ProfileObservation;
  path: string;
  review: string;
};
type ProfileWithdrawalReview =
  | { kind: "idle" | "preparing" }
  | { kind: "ready"; proposal: ProfileWithdrawalPreview; saveError?: string }
  | { kind: "failed"; message: string };
const observationResults = {
  accepted: shellMessage("profile-evidence-accepted"),
  rejected: shellMessage("profile-evidence-rejected"),
  inconclusive: shellMessage("profile-evidence-inconclusive"),
};
const observationStatuses = {
  active: shellMessage("profile-evidence-active"),
  superseded: shellMessage("profile-evidence-superseded"),
  revoked: shellMessage("profile-evidence-withdrawn"),
};
const observationBadges = {
  ...observationResults, conflicting: shellMessage("profile-evidence-conflicting"), revoked: observationStatuses.revoked,
};
type ProfileParameterSpec = {
  field: string;
  label: string;
  hint: string;
  kind: string;
  permits_domain: boolean;
  requires_domain: boolean;
  choices: { label: string; value: string | boolean }[];
  transformation_stage?: "post_grade_pre_export";
};
type ParameterCatalog = {
  parameters: ProfileParameterSpec[];
  notch_shapes: { label: string; value: string }[];
  pen_functions: { label: string; value: string }[];
  artifact_targets: { label: string; value: string }[];
};
type ProfileConstraintCheck = {
  target: "dxf-aama-named" | "dxf-astm-num-r13" | "plt" | "pdf-a0" | null;
  outcome: "satisfied" | "proven_unsatisfiable" | "unknown" | "numerically_failed" | "unavailable";
  explanation: string[];
};
type RuleRequirement = {
  id: string;
  parameter: string;
  value: string | boolean;
  relation?: "at_most" | "at_least";
  source: string;
  artifact?: string;
};
type ProfileChangePreview = {
  profile: ProfileEdition;
  constraint_checks: ProfileConstraintCheck[];
  rule_explanations?: ProfileEdition["rule_explanations"];
  review: string;
};
type ProfileChangeReview =
  | { kind: "idle" | "preparing" }
  | { kind: "ready"; proposal: ProfileChangePreview; saveError?: string }
  | { kind: "failed"; message: string };
type SaveProfileReview = (token: string) => Promise<void>;
type ProfileDiagnostic = { field?: string; message: string };
type ProfilePreviewReply = { profile: ProfileEdition } | { diagnostic: ProfileDiagnostic };
type ProfileReview =
  | { kind: "idle" }
  | { kind: "preparing" }
  | { kind: "ready"; profile: ProfileEdition; save?: { path: string } | { error: string } }
  | { kind: "invalid"; diagnostic: ProfileDiagnostic };

type ProfileEditorProps = {
  session: string | null;
  shown: boolean;
  disabled: boolean;
  saving: boolean;
  setSaving: (saving: boolean) => void;
};
type SavedEditions = {
  editions: { profile_id: string; content_version: string; path: string }[];
  diagnostics: { path: string; message: string }[];
};
type EditionsLoad =
  | { kind: "loading" }
  | { kind: "ready"; inventory: SavedEditions }
  | { kind: "failed"; error: string };
type SavedEditionView =
  | { kind: "idle" }
  | { kind: "reading" }
  | { kind: "ready"; profile: ProfileEdition }
  | { kind: "failed"; error: string };

const profileStateLabels: Partial<Record<ProfileParameterState, string>> = {
  assumed: shellMessage("profile-review-assumed"),
  preference: shellMessage("profile-review-preference"),
  choice: shellMessage("profile-review-choice"),
};

function errorMessage(error: unknown, fallback: string) {
  if (typeof error === "object" && error !== null && "message" in error
      && typeof error.message === "string") {
    return error.message;
  }
  return typeof error === "string" ? error : fallback;
}

function cutInstructionFields(cut: CheckedCut) {
  const pair = cut.mirroring;
  let mirroring = shellMessage("piece-single");
  if (pair === "mirrored_pairs") mirroring = shellMessage("piece-mirrored-pairs");
  else if (typeof pair === "object") {
    const { companion } = pair;
    mirroring = pair.handedness === "left"
      ? shellMessage("piece-left-with", { companion }) : shellMessage("piece-right-with", { companion });
  }
  return [
    [shellMessage("piece-cutting-side"),
      cut.cutting_side === "face" ? shellMessage("piece-face-up") : shellMessage("piece-wrong-side-up")],
    [shellMessage("piece-fabric-fold"),
      cut.cut_on_fold ? shellMessage("piece-on-fold", { edge: cut.fold_edge }) : shellMessage("piece-cut-flat")],
    [shellMessage("piece-mirroring"), mirroring],
    [shellMessage("piece-label-fabric"), cut.label.fabric],
    [shellMessage("piece-colorway"), cut.label.colorway],
  ];
}

function CutCopyList({ copies }: { copies?: CutCopy[] }) {
  if (!copies?.length) return null;
  return (
    <ul className="piece-copy-list" aria-label={shellMessage("piece-cut-copies")}>
      {copies.map(({ id, name, orientation }) => (
        <li key={id}>{shellMessage("piece-cut-copy", {
          name,
          orientation: orientation === "authored"
            ? shellMessage("piece-copy-authored") : shellMessage("piece-copy-reflected"),
        })}</li>
      ))}
    </ul>
  );
}

function ExtremeSizeChecks({ through, checks }: ExtremeReport) {
  const grouped = new Map<string, ExtremeCheck[]>();
  for (const check of checks) {
    const size = grouped.get(check.size);
    if (size) size.push(check);
    else grouped.set(check.size, [check]);
  }
  return (
    <section className="extreme-checks" aria-labelledby="extreme-checks-title">
      <h4 id="extreme-checks-title">{shellMessage("grade-extremes-heading")}</h4>
      <p>{shellMessage("grade-reader", {reader: through})}</p>
      {Array.from(grouped, ([size, rows]) => {
        const failures = rows.filter(({ verdict }) => verdict === "fails").length;
        const withoutLimits = rows.filter(({ verdict }) => verdict === "no_limit").length;
        return <details key={size}>
          <summary>{shellMessage("grade-extremes-summary", {
            size, checks: String(rows.length), failed: String(failures), open: String(withoutLimits),
          })}</summary>
          <dl>{rows.map((check, index) => (
            <div key={index}>
              <dt>{shellMessage("grade-check-line", {check: check.check, verdict: check.verdict})}</dt>
              <dd>{shellMessage("grade-check-detail", {class: check.class, detail: check.detail})}</dd>
            </div>
          ))}</dl>
        </details>;
      })}
    </section>
  );
}

function GradingResults({ report }: { report: GradingReport }) {
  const comparison = report.equivalence;
  const extremes = "through" in report;
  const {revision} = report;
  const title = extremes ? shellMessage("grade-extremes-result", {revision})
    : comparison ? shellMessage("grade-rules-result", {revision}) : shellMessage("grade-recipe-result", {revision});
  return (
    <section className="regeneration-result" aria-labelledby="regeneration-title">
      <h3 id="regeneration-title">{title}</h3>
      {extremes && <ExtremeSizeChecks through={report.through} checks={report.checks} />}
      {comparison && <section className="grade-comparison" aria-labelledby="grade-comparison-title">
        <h4 id="grade-comparison-title">{shellMessage("grade-comparison-heading")}</h4>
        {comparison.provenance === "regenerations" && <p>{shellMessage("grade-derived-rules")}</p>}
        <p>{shellMessage("grade-comparison-summary", {
          compared: String(comparison.compared), findings: String(comparison.findings.length),
        })}</p>
        {comparison.not_compared?.length ? <p>{shellMessage("grade-not-compared", {
          sizes: comparison.not_compared.join(", "),
        })}</p> : null}
        <details>
          <summary>{shellMessage("grade-tolerances-heading")}</summary>
          <dl className="grade-tolerances">{comparison.classes.map(({ class: name, bound_um }) => (
            <div key={name}><dt>{name}</dt><dd>{bound_um === undefined
              ? shellMessage("grade-bound-open") : shellMessage("grade-bound", {bound: String(bound_um)})}</dd></div>
          ))}</dl>
        </details>
        {comparison.findings.length > 0 && <details>
          <summary>{shellMessage("grade-findings-heading")}</summary>
          <ul>{comparison.findings.map((item) => (
            <li key={JSON.stringify([item.size, item.quantity])}>
              {shellMessage("grade-finding-line", {
                size: item.size, quantity: item.quantity, difference: item.difference_um,
                class: item.class, owner: item.owner,
              })}
            </li>
          ))}</ul>
        </details>}
      </section>}
      {!extremes && report.sizes.map((size) => {
        const defects = size.seams.filter(({ finding }) => finding === "defect").length;
        const name = size.size;
        let summary = comparison
          ? shellMessage("grade-size-rebuilt", {size: name}) : shellMessage("grade-size-regenerated", {size: name});
        if (defects) summary = shellMessage("grade-size-defects", {size: name, count: String(defects)});
        if (size.conflicts?.length) summary = shellMessage("grade-size-conflicts", {
          size: name, count: String(size.conflicts.length),
        });
        return <details key={size.size}>
          <summary>{summary}</summary>
          <p>{shellMessage("grade-size-digest", {digest: size.canonical_sha256})}</p>
          {size.conflicts?.map((conflict) => (
            <p key={conflict.contour}>{shellMessage("grade-conflict-line", {
              contour: conflict.contour, sample: conflict.at_sample, measured: conflict.here,
            })}</p>
          ))}
          {size.seams.length ? <ul>{size.seams.map(({ seam, finding }) => (
            <li key={seam}>{shellMessage("grade-seam-line", {seam, finding})}</li>
          ))}</ul> : <p>{shellMessage("grade-no-seams")}</p>}
        </details>;
      })}
    </section>
  );
}

function ProfileEditor({ session, shown, disabled, saving, setSaving }: ProfileEditorProps) {
  const [setup, setSetup] = useState<ProfileSetup | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [review, setReview] = useState<ProfileReview>({ kind: "idle" });
  const [editionsRevision, setEditionsRevision] = useState(0);
  const form = useRef<HTMLFormElement>(null);
  const invalidField = review.kind === "invalid" ? review.diagnostic.field : undefined;

  useEffect(() => {
    if (!shown || setup) return;
    let active = true;
    setLoadError(null);
    invoke<string>("describe_profile_setup").then((response) => {
      if (active) setSetup(JSON.parse(response) as ProfileSetup);
    }).catch((error: unknown) => {
      if (active) setLoadError(errorMessage(error, shellMessage("profile-setup-load-failed")));
    });
    return () => { active = false; };
  }, [shown, setup]);

  useEffect(() => {
    if (!shown || !invalidField) return;
    const control = form.current?.elements.namedItem(invalidField);
    if (control instanceof HTMLElement) control.focus();
  }, [shown, invalidField]);

  async function previewProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!setup || disabled || review.kind === "preparing") return;
    const data = new FormData(event.currentTarget);
    const identity = Object.fromEntries(setup.identity.map(({ field }) => [field, data.get(field)]));
    const answers = Object.fromEntries(setup.questions.map(({ field, choices }) => [
      field, choices.find((_choice, index) => String(index) === data.get(field))?.value,
    ]));
    setReview({ kind: "preparing" });
    try {
      const response = await invoke<string>("preview_profile_setup", {
        answers: JSON.stringify({ ...identity, answers }),
      });
      const result = JSON.parse(response) as ProfilePreviewReply;
      setReview("profile" in result
        ? { kind: "ready", profile: result.profile }
        : { kind: "invalid", diagnostic: result.diagnostic });
    } catch (error) {
      setReview({ kind: "invalid", diagnostic: {
        message: errorMessage(error, shellMessage("profile-setup-preview-failed")),
      } });
    }
  }

  async function saveEdition() {
    if (!session || disabled || review.kind !== "ready" || (review.save && "path" in review.save)) return;
    setSaving(true);
    setReview({ kind: "ready", profile: review.profile });
    try {
      const path = await invoke<string>("save_profile_edition", {
        session, profile: JSON.stringify(review.profile),
      });
      setReview({ kind: "ready", profile: review.profile, save: { path } });
      setEditionsRevision((revision) => revision + 1);
    } catch (error) {
      setReview({ kind: "ready", profile: review.profile, save: {
        error: errorMessage(error, shellMessage("profile-setup-save-failed")),
      } });
    } finally {
      setSaving(false);
    }
  }

  return (
    <section className="project-details profile-editor" id="profile-editor" aria-labelledby="profile-editor-title"
      hidden={!shown} tabIndex={0}>
      <h2 id="profile-editor-title">{shellMessage("profile-heading")}</h2>
      {session && <SavedProfileEditions session={session} setup={setup} disabled={disabled} revision={editionsRevision}
        setSaving={setSaving} refresh={() => setEditionsRevision((revision) => revision + 1)} />}
      {saving && <p role="status">{shellMessage("profile-saving")}</p>}
      <p>{shellMessage("profile-setup-intro")}</p>
      {setup ? <>
        <form ref={form} id="profile-form" onSubmit={previewProfile} onInput={() => setReview({ kind: "idle" })}>
          <fieldset className="profile-controls" disabled={disabled || review.kind === "preparing"}
            aria-busy={review.kind === "preparing"}>
            <div className="profile-fields">
              {setup.identity.map(({ field, label, hint }) => (
                <label key={field}>
                  <span>{label}</span>
                  <input name={field} required autoComplete="off"
                    autoCapitalize={field === "profile_id" ? "none" : undefined}
                    spellCheck={field === "profile_id" ? false : undefined}
                    aria-describedby={hint ? "profile-hint-" + field : undefined}
                    aria-invalid={invalidField === field || undefined}
                    aria-errormessage={invalidField === field ? "profile-diagnostic" : undefined} />
                  {hint && <small id={"profile-hint-" + field}>{hint}</small>}
                </label>
              ))}
            </div>
            <div className="profile-fields">
              {setup.questions.map(({ field, prompt, choices }) => (
                <label key={field}>
                  <span>{prompt}</span>
                  <select name={field} required defaultValue="" aria-invalid={invalidField === field || undefined}
                    aria-errormessage={invalidField === field ? "profile-diagnostic" : undefined}>
                    <option value="" disabled>{setup.choose_answer}</option>
                    {choices.map(({ label }, index) => <option key={label} value={index}>{label}</option>)}
                  </select>
                </label>
              ))}
            </div>
            <button type="submit">{shellMessage("profile-setup-preview")}</button>
          </fieldset>
        </form>
        {review.kind === "preparing" && <p role="status">{shellMessage("profile-setup-previewing")}</p>}
        {review.kind === "invalid" && <p className="error" id="profile-diagnostic" role="alert">{review.diagnostic.message}</p>}
        {review.kind === "ready" && <>
          <ProfileEditionReview setup={setup} profile={review.profile} />
          {session && <button type="button" onClick={saveEdition}
            disabled={disabled || (review.save !== undefined && "path" in review.save)}>
            {shellMessage("profile-setup-save")}
          </button>}
          {review.save && ("path" in review.save
            ? <p role="status">{shellMessage("profile-setup-saved-folder")} <code>{review.save.path}</code></p>
            : <p className="error" role="alert">{review.save.error}</p>)}
        </>}
      </> : (loadError
        ? <p className="error" role="alert">{loadError}</p>
        : <p role="status">{shellMessage("profile-setup-loading")}</p>)}
    </section>
  );
}

function SavedProfileEditions({ session, setup, disabled, revision, setSaving, refresh }: {
  session: string;
  setup: ProfileSetup | null;
  disabled: boolean;
  revision: number;
  setSaving: (saving: boolean) => void;
  refresh: () => void;
}) {
  const [expanded, setExpanded] = useState(false);
  const [editions, setEditions] = useState<EditionsLoad>({ kind: "loading" });
  const [selection, setSelection] = useState("");
  const [view, setView] = useState<SavedEditionView>({ kind: "idle" });
  const [savedChangePath, setSavedChangePath] = useState<string | null>(null);
  const request = useRef(0);
  const reading = view.kind === "reading";
  const ready = editions.kind === "ready" ? editions.inventory : null;

  useEffect(() => {
    if (!expanded) return;
    let active = true;
    setEditions({ kind: "loading" });
    setSelection("");
    setView({ kind: "idle" });
    invoke<string>("list_profile_editions", { session }).then((response) => {
      if (active) setEditions({ kind: "ready", inventory: JSON.parse(response) as SavedEditions });
    }).catch((error: unknown) => {
      if (active) setEditions({ kind: "failed", error: errorMessage(error, shellMessage("draft-load-editions-failed")) });
    });
    return () => {
      active = false;
      request.current += 1;
    };
  }, [expanded, session, revision]);

  async function showEdition(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const edition = selection === "" ? undefined : ready?.editions[Number(selection)];
    if (!edition || disabled || reading) return;
    const current = ++request.current;
    setView({ kind: "reading" });
    try {
      const { profile_id: profileId, content_version: contentVersion } = edition;
      const response = await invoke<string>("read_profile_edition", { session, profileId, contentVersion });
      if (request.current === current) setView({ kind: "ready", profile: JSON.parse(response) as ProfileEdition });
    } catch (error) {
      if (request.current === current) {
        setView({ kind: "failed", error: errorMessage(error, shellMessage("profile-editions-read-failed")) });
      }
    }
  }

  async function saveReview(command: "save_profile_parameter" | "save_profile_observation" | "save_profile_withdrawal", review: string) {
    setSaving(true);
    setSavedChangePath(null);
    try {
      const path = await invoke<string>(command, { session, review });
      setSavedChangePath(path);
      refresh();
    } finally {
      setSaving(false);
    }
  }

  return <>
    <button type="button" aria-controls="saved-profile-editions" aria-expanded={expanded}
      disabled={disabled || reading} onClick={() => setExpanded(!expanded)}>{shellMessage("profile-editions")}</button>
    <section id="saved-profile-editions" aria-label={shellMessage("profile-editions")} hidden={!expanded}>
      {editions.kind === "loading" && <p role="status">{shellMessage("draft-load-editions")}</p>}
      {editions.kind === "failed" && <p role="alert" className="error">{editions.error}</p>}
      {ready && <>
        {ready.editions.length === 0 ? <p role="status">{shellMessage("profile-editions-empty")}</p> :
          <form id="profile-edition-form" onSubmit={showEdition}>
            <fieldset className="profile-controls profile-fields" disabled={disabled || reading} aria-busy={reading}>
              <label>
                <span>{shellMessage("profile-editions-edition")}</span>
                <select required value={selection} onChange={(event) => {
                  setSelection(event.currentTarget.value);
                  setView({ kind: "idle" });
                }}>
                  <option value="" disabled>{shellMessage("draft-choose-edition")}</option>
                  {ready.editions.map((edition, index) => (
                    <option key={edition.path} value={index}>{shellMessage("draft-edition-choice", {
                      profile: edition.profile_id, version: edition.content_version,
                    })}</option>
                  ))}
                </select>
              </label>
              <button type="submit">{shellMessage("profile-editions-view")}</button>
            </fieldset>
          </form>}
        {ready.diagnostics.length > 0 && <ul aria-label={shellMessage("profile-editions-diagnostics")}>
          {ready.diagnostics.map(({ path, message }) => <li key={path}>{path} · {message}</li>)}
        </ul>}
        {reading && <p role="status">{shellMessage("profile-editions-reading")}</p>}
        {view.kind === "failed" && <p role="alert" className="error">{view.error}</p>}
        {view.kind === "ready" && <>
          <ProfileEditionReview setup={setup} profile={view.profile} saved />
          <ProfileParameterEditor key={JSON.stringify([session, view.profile.profile_id, view.profile.content_version])}
            setup={setup} profile={view.profile} session={session} disabled={disabled}
            saveParameter={(review) => saveReview("save_profile_parameter", review)}
            saveObservation={(review) => saveReview("save_profile_observation", review)}
            saveWithdrawal={(review) => saveReview("save_profile_withdrawal", review)} />
          <ProfileUncertaintyDashboard key={JSON.stringify(["uncertainty", session, view.profile.profile_id, view.profile.content_version])}
            session={session} profileId={view.profile.profile_id}
            contentVersion={view.profile.content_version} disabled={disabled} />
        </>}
      </>}
      {savedChangePath && <p role="status">{shellMessage("profile-setup-saved-folder")} <code>{savedChangePath}</code></p>}
    </section>
  </>;
}

function ProfileUncertaintyDashboard({ session, profileId, contentVersion, disabled }: {
  session: string;
  profileId: string;
  contentVersion: string;
  disabled: boolean;
}) {
  const [expanded, setExpanded] = useState(false);
  const [load, setLoad] = useState<ProfileUncertaintyLoad>({ kind: "loading" });

  useEffect(() => {
    if (!expanded) return;
    let active = true;
    Promise.all([
      invoke<string>("inspect_profile_uncertainty", { session, profileId, contentVersion }),
      invoke<string>("describe_profile_parameters"),
    ]).then(([response, parameters]) => {
      if (active) setLoad({ kind: "ready", report: JSON.parse(response) as ProfileUncertainty,
        catalog: JSON.parse(parameters) as ParameterCatalog });
    }).catch((failure: unknown) => {
      if (active) setLoad({ kind: "failed", message: errorMessage(failure, shellMessage("profile-uncertainty-load-failed")) });
    });
    return () => { active = false; };
  }, [expanded, session, profileId, contentVersion]);

  return <>
    <button type="button" className="edit-profile-parameter" aria-controls="profile-uncertainty"
      aria-expanded={expanded} disabled={disabled} onClick={() => {
        setLoad({ kind: "loading" });
        setExpanded(!expanded);
      }}>{shellMessage("profile-uncertainty")}</button>
    <section className="profile-review" id="profile-uncertainty" aria-label={shellMessage("profile-uncertainty-region")}
      aria-busy={expanded && load.kind === "loading"} hidden={!expanded}>
      {expanded && load.kind === "loading" && <p role="status">{shellMessage("profile-uncertainty-loading")}</p>}
      {expanded && load.kind === "failed" && <p className="error" role="alert">{load.message}</p>}
      {expanded && load.kind === "ready" && <>
        <ProfileFormatPolicy options={load.report.format_options} catalog={load.catalog}
          session={session} profileId={profileId} contentVersion={contentVersion} disabled={disabled} />
        {load.report.fields.length === 0 && <p role="status">{shellMessage("profile-uncertainty-empty")}</p>}
        {load.report.fields.map(({ parameter, evidence_scopes }) => <ProfileUncertaintyField key={parameter.name}
          parameter={parameter} scopes={evidence_scopes} catalog={load.catalog} />)}
      </>}
    </section>
  </>;
}

function ProfileFormatPolicy({ options, catalog, session, profileId, contentVersion, disabled }: {
  options: ProfileFormatOption[];
  catalog: ParameterCatalog;
  session: string;
  profileId: string;
  contentVersion: string;
  disabled: boolean;
}) {
  const [selection, setSelection] = useState<{ target: string; stage: ProfileFormatStage | undefined }>({
    target: options[0]?.target ?? "", stage: options[0]?.stages[0],
  });
  const [check, setCheck] = useState<ProfileFormatCheck>({ kind: "idle" });
  const available = options.find(({ target }) => target === selection.target)?.stages ?? [];
  const busy = check.kind === "checking";

  async function checkInputs(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const { target, stage } = selection;
    if (disabled || busy || !stage || !available.includes(stage)) return;
    setCheck({ kind: "checking" });
    try {
      const response = await invoke<string>("inspect_profile_format_policy", { session, profileId, contentVersion, target, stage });
      setCheck({ kind: "ready", report: JSON.parse(response) as ProfileFormatReport });
    } catch (failure) {
      setCheck({ kind: "failed", message: errorMessage(failure, shellMessage("profile-format-check-failed")) });
    }
  }

  return <details id="profile-format-policy">
    <summary>{shellMessage("profile-format-heading")}</summary>
    {options.length > 0 ? <form id="profile-format-policy-form" onSubmit={checkInputs}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <label><span>{shellMessage("profile-format-target")}</span><select id="profile-format-policy-target" required value={selection.target} onChange={(event) => {
          const option = options.find(({ target }) => target === event.currentTarget.value);
          if (!option) return;
          const stage = option.stages.find((stage) => stage === selection.stage) ?? option.stages[0];
          setSelection({ target: option.target, stage });
          setCheck({ kind: "idle" });
        }}>
          {options.map(({ target }) => <option key={target} value={target}>
            {catalog.artifact_targets.find(({ value }) => value === target)?.label ?? target}
          </option>)}
        </select></label>
        <label><span>{shellMessage("profile-format-stage")}</span><select id="profile-format-policy-stage" required value={selection.stage ?? ""} onChange={(event) => {
          setSelection({ ...selection, stage: available.find((stage) => stage === event.currentTarget.value) });
          setCheck({ kind: "idle" });
        }}>
          {available.map((stage) => <option key={stage} value={stage}>{shellMessage("profile-format-stage-option", {stage})}</option>)}
        </select></label>
        <button type="submit">{shellMessage("profile-format-check")}</button>
      </fieldset>
    </form> : <p role="status">{shellMessage("profile-format-empty")}</p>}
    {busy && <p role="status">{shellMessage("profile-format-checking")}</p>}
    {check.kind === "failed" && <p className="error" role="alert">{check.message}</p>}
    {check.kind === "ready" && <ProfileFormatDecisions fields={check.report.format_fields} catalog={catalog} />}
  </details>;
}

function ProfileFormatDecisions({ fields, catalog }: {
  fields: ProfileFormatDecision[];
  catalog: ParameterCatalog;
}) {
  return <section id="profile-format-policy-result" aria-label={shellMessage("profile-format-result")} aria-live="polite">
    <ul>{fields.map(({ parameter, disposition, preference_badge, resolution }) => {
      const label = catalog.parameters.find(({ field }) => field === parameter.name)?.label ?? parameter.name.replaceAll("_", " ");
      const fieldId = "profile-uncertainty-field-" + parameter.name;
      const rows: [string, string][] = [];
      if (parameter.value !== undefined) rows.push([shellMessage("profile-uncertainty-value"), profileValueLabel(parameter.value)]);
      if (parameter.default !== undefined) rows.push([shellMessage("profile-uncertainty-default"), profileValueLabel(parameter.default)]);
      if (resolution) rows.push([shellMessage("profile-uncertainty-resolution"), shellMessage("profile-format-resolution", {resolution})]);
      const effect = profileArtifactEffect(parameter.artifact_effect);
      if (effect) rows.push([shellMessage("profile-uncertainty-effect"), effect]);
      if (preference_badge) rows.push([shellMessage("profile-review-preference"), shellMessage("profile-format-preference")]);
      return <li key={parameter.name}>
        <strong>{shellMessage("profile-format-field", {field: label, disposition})}</strong>
        {rows.length > 0 && <EvidenceDetails rows={rows} />}
        <button type="button" aria-label={shellMessage("profile-format-inspect-field", {field: label})} aria-controls={fieldId} onClick={() => {
          const field = document.getElementById(fieldId) as HTMLDetailsElement | null;
          if (field) {
            field.open = true;
            field.querySelector("summary")?.focus();
          }
        }}>{shellMessage("profile-format-inspect")}</button>
      </li>;
    })}</ul>
  </section>;
}

function ProfileUncertaintyField({ parameter, scopes, catalog }: {
  parameter: ProfileParameter;
  scopes: ProfileEvidenceScope[];
  catalog: ParameterCatalog;
}) {
  const label = catalog.parameters.find(({ field }) => field === parameter.name)?.label ?? parameter.name.replaceAll("_", " ");
  const rows: [string, string][] = [];
  if (parameter.value !== undefined) rows.push([shellMessage("profile-uncertainty-value"), profileValueLabel(parameter.value)]);
  if (parameter.default !== undefined) rows.push([shellMessage("profile-uncertainty-default"), profileValueLabel(parameter.default)]);
  if (parameter.domain?.length) rows.push([shellMessage("profile-uncertainty-allowed"), profileValueLabel(parameter.domain)]);
  if (parameter.resolve === "ask_human") rows.push([shellMessage("profile-uncertainty-resolution"), shellMessage("profile-uncertainty-ask")]);
  const effect = profileArtifactEffect(parameter.artifact_effect);
  if (effect) rows.push([shellMessage("profile-uncertainty-effect"), effect]);
  if (parameter.provenance) rows.push([shellMessage("profile-uncertainty-provenance"), parameter.provenance]);
  if (parameter.evidence?.length) rows.push([shellMessage("profile-uncertainty-citations"), parameter.evidence.join(", ")]);

  return <details className="profile-uncertainty-field" id={"profile-uncertainty-field-" + parameter.name}
    data-field={parameter.name} open={parameter.state === "unknown"}>
    <summary>{shellMessage("profile-uncertainty-field", {field: label, state: parameter.state})}</summary>
    {rows.length > 0 && <EvidenceDetails rows={rows} />}
    {scopes.length === 0 && <p>{shellMessage("profile-uncertainty-no-observations")}</p>}
    {scopes.map((claim) => <ProfileObservedClaim key={claim.observations[0].id} claim={claim} targets={catalog.artifact_targets} />)}
  </details>;
}

function ProfileObservedClaim({ claim: { scope, badge, matches_value, observations }, targets }: {
  claim: ProfileEvidenceScope;
  targets: ParameterCatalog["artifact_targets"];
}) {
  const { claim, system, target, import_settings, artifact_hashes, procedure } = scope;
  const targetLabel = targets.find(({ value }) => value === target)?.label ?? target;
  return <details>
    <summary>{shellMessage("profile-evidence-claim", {
      badge: observationBadges[badge], value: profileValueLabel(claim.value),
      vendor: system.vendor, product: system.product, version: system.version,
    })}</summary>
    <EvidenceDetails rows={[
      [shellMessage("profile-evidence-edition"), claim.content_version],
      [shellMessage("profile-evidence-matches"), matches_value ? shellMessage("profile-evidence-yes") : shellMessage("profile-evidence-no")],
      [shellMessage("profile-evidence-target"), targetLabel],
      [shellMessage("profile-evidence-import"), JSON.stringify(import_settings)],
      [shellMessage("production-artifact-digests"),
        Object.entries(artifact_hashes).map(([file, digest]) => file + " · " + digest).join("\n"), "profile-observation-digests"],
      [shellMessage("profile-evidence-procedure"), procedure],
    ]} />
    <ul aria-label={shellMessage("profile-evidence-observations")}>
      {observations.map(({ id, status, result, observer, date }) => <li key={id}>
        {[id, observationStatuses[status], observationResults[result], observer, date].join(" · ")}
      </li>)}
    </ul>
  </details>;
}

function ProfileParameterEditor({ session, setup, profile, disabled, saveParameter, saveObservation, saveWithdrawal }: {
  session: string;
  setup: ProfileSetup | null;
  profile: ProfileEdition;
  disabled: boolean;
  saveParameter: SaveProfileReview;
  saveObservation: SaveProfileReview;
  saveWithdrawal: SaveProfileReview;
}) {
  const [editing, setEditing] = useState<ProfileEditorMode | null>(null);
  const [catalog, setCatalog] = useState<ParameterCatalog | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [selection, setSelection] = useState("");
  const [nextEdition, setNextEdition] = useState("");
  const saved = new Map(profile.parameters.map((parameter) => [parameter.name, parameter]));
  const existing: { parameter: ProfileParameter; spec: ProfileParameterSpec }[] = [];
  const additions: typeof existing = [];
  for (const spec of catalog?.parameters ?? []) {
    const parameter = saved.get(spec.field);
    if (parameter) {
      existing.push({ parameter, spec });
    } else {
      const draft: ProfileParameter = { name: spec.field, type: spec.kind, state: "unknown" };
      if (spec.requires_domain) draft.domain = spec.choices.map(({ value }) => value);
      if (spec.transformation_stage) draft.transformation_stage = spec.transformation_stage;
      additions.push({ parameter: draft, spec });
    }
  }
  const fields = [...existing, ...additions];
  const entry = fields.find(({ parameter }) => parameter.name === selection) ?? fields[0];
  const evidenceParameter = existing.find(({ parameter }) => parameter.name === selection)?.parameter;
  const groups = [
    { label: shellMessage("profile-parameter-saved"), entries: existing },
    { label: shellMessage("profile-parameter-add"), entries: additions },
  ];
  const expanded = editing !== null;

  useEffect(() => {
    if (!expanded || catalog) return;
    let active = true;
    setError(null);
    invoke<string>("describe_profile_parameters").then((response) => {
      if (active) setCatalog(JSON.parse(response) as ParameterCatalog);
    }).catch((failure: unknown) => {
      if (active) setError(errorMessage(failure, shellMessage("profile-parameter-load-failed")));
    });
    return () => { active = false; };
  }, [expanded, catalog]);

  function toggleEditor(editor: ProfileEditorMode) {
    setEditing(editing === editor ? null : editor);
    setNextEdition("");
    setSelection("");
  }

  function openWithdrawal(subject: string) {
    setNextEdition("");
    setSelection(subject);
    setEditing("withdrawal");
  }

  const loading = error
    ? <p className="error" role="alert">{error}</p>
    : <p role="status">{shellMessage("profile-parameter-loading")}</p>;
  return <>
    <button type="button" className="edit-profile-parameter" aria-controls="profile-parameter-edit"
      aria-expanded={editing === "parameters"} disabled={disabled}
      onClick={() => toggleEditor("parameters")}>{shellMessage("profile-parameter-edit")}</button>
    <button type="button" className="edit-profile-parameter" aria-controls="profile-target-edit"
      aria-expanded={editing === "targets"} disabled={disabled}
      onClick={() => toggleEditor("targets")}>{shellMessage("profile-target-edit")}</button>
    {profile.constraints_ast?.length > 0 && <button type="button" className="edit-profile-parameter"
      aria-controls="profile-rule-edit" aria-expanded={editing === "rules"} disabled={disabled}
      onClick={() => toggleEditor("rules")}>{shellMessage("profile-rule-order-edit")}</button>}
    {profile.parameters.some(({ type }) => type === "enum" || type === "bool" || type === "f32") &&
      <button type="button" className="edit-profile-parameter" aria-controls="profile-requirement-edit"
        aria-expanded={editing === "requirement"} disabled={disabled}
        onClick={() => toggleEditor("requirement")}>{shellMessage("profile-requirement-add")}</button>}
    {profile.parameters.length > 0 && <button type="button" className="edit-profile-parameter"
      aria-controls="profile-evidence-edit" aria-expanded={editing === "evidence"} disabled={disabled}
      onClick={() => toggleEditor("evidence")}>{shellMessage("profile-citation-edit")}</button>}
    {profile.parameters.length > 0 && profile.accepts.length > 0 && <button type="button" className="edit-profile-parameter"
      aria-controls="profile-observation-edit" aria-expanded={editing === "observation"} disabled={disabled}
      onClick={() => toggleEditor("observation")}>{shellMessage("profile-observation-record")}</button>}
    <button type="button" className="edit-profile-parameter" aria-controls="profile-withdrawal-edit"
      aria-expanded={editing === "withdrawal"} disabled={disabled}
      onClick={() => toggleEditor("withdrawal")}>{shellMessage("profile-withdrawal-record")}</button>
    <section id="profile-parameter-edit" aria-label={shellMessage("profile-parameter-region")} hidden={editing !== "parameters"}>
      {editing === "parameters" && !catalog && loading}
      {editing === "parameters" && catalog && !entry && <p role="status">{shellMessage("profile-parameter-empty")}</p>}
      {editing === "parameters" && catalog && entry && <>
        <div className="profile-fields">
          <label><span>{shellMessage("profile-parameter-field")}</span>
            <select value={entry.parameter.name} disabled={disabled}
              onChange={(event) => setSelection(event.currentTarget.value)}>
              {groups.filter(({ entries }) => entries.length > 0).map(({ label, entries }) => (
                <optgroup key={label} label={label}>
                  {entries.map(({ parameter, spec }) => <option key={parameter.name} value={parameter.name}>{spec.label}</option>)}
                </optgroup>
              ))}
            </select>
          </label>
        </div>
        <ProfileParameterChange key={entry.parameter.name} {...entry} session={session} setup={setup}
          profile={profile} nextEdition={nextEdition} setNextEdition={setNextEdition} disabled={disabled}
          saveParameter={saveParameter} notchShapes={catalog.notch_shapes} penFunctions={catalog.pen_functions}
          targetChoices={catalog.artifact_targets} />
      </>}
    </section>
    <section id="profile-target-edit" aria-label={shellMessage("profile-target-region")} hidden={editing !== "targets"}>
      {editing === "targets" && !catalog && loading}
      {editing === "targets" && catalog && <ProfileTargetsChange session={session} setup={setup} profile={profile}
        disabled={disabled} nextEdition={nextEdition} setNextEdition={setNextEdition} saveParameter={saveParameter}
        targetChoices={catalog.artifact_targets} />}
    </section>
    <section id="profile-rule-edit" aria-label={shellMessage("profile-rule-order-region")} hidden={editing !== "rules"}>
      {editing === "rules" && !catalog && loading}
      {editing === "rules" && catalog && <ProfileRulesChange session={session} setup={setup} profile={profile}
        disabled={disabled} nextEdition={nextEdition} setNextEdition={setNextEdition} saveParameter={saveParameter}
        targetChoices={catalog.artifact_targets} />}
    </section>
    <section id="profile-requirement-edit" aria-label={shellMessage("profile-requirement-region")} hidden={editing !== "requirement"}>
      {editing === "requirement" && !catalog && loading}
      {editing === "requirement" && catalog && <ProfileRequirementChange session={session} setup={setup} profile={profile}
        disabled={disabled} nextEdition={nextEdition} setNextEdition={setNextEdition} saveParameter={saveParameter}
        catalog={catalog} />}
    </section>
    <section id="profile-evidence-edit" aria-label={shellMessage("profile-citation-region")} hidden={editing !== "evidence"}>
      {editing === "evidence" && !catalog && loading}
      {editing === "evidence" && catalog && <>
        <div className="profile-fields">
          <label><span>{shellMessage("profile-citation-field")}</span>
            <select value={selection} disabled={disabled} autoFocus onChange={(event) => setSelection(event.currentTarget.value)}>
              <option value="" disabled>{shellMessage("profile-citation-choose-field")}</option>
              {existing.map(({ parameter, spec }) => <option key={parameter.name} value={parameter.name}>{spec.label}</option>)}
            </select>
          </label>
        </div>
        {evidenceParameter && <ProfileEvidenceChange key={evidenceParameter.name} parameter={evidenceParameter}
          session={session} setup={setup} profile={profile} disabled={disabled} nextEdition={nextEdition}
          setNextEdition={setNextEdition} saveParameter={saveParameter} targetChoices={catalog.artifact_targets}
          openWithdrawal={openWithdrawal} />}
      </>}
    </section>
    <section id="profile-observation-edit" aria-label={shellMessage("profile-observation-region")} hidden={editing !== "observation"}>
      {editing === "observation" && !catalog && loading}
      {editing === "observation" && catalog && <ProfileObservationForm session={session} profile={profile}
        disabled={disabled} fields={existing.map(({ spec }) => spec)} targets={catalog.artifact_targets}
        saveObservation={saveObservation} />}
    </section>
    <section id="profile-withdrawal-edit" aria-label={shellMessage("profile-withdrawal-region")} hidden={editing !== "withdrawal"}>
      {editing === "withdrawal" && !catalog && loading}
      {editing === "withdrawal" && catalog && <ProfileWithdrawalForm session={session} subject={selection}
        disabled={disabled} catalog={catalog} saveWithdrawal={saveWithdrawal} />}
    </section>
  </>;
}

function useProfileChangeReview(session: string, profile: ProfileEdition, nextEdition: string, disabled: boolean,
  saveParameter: SaveProfileReview) {
  const [review, setReview] = useState<ProfileChangeReview>({ kind: "idle" });
  const busy = review.kind === "preparing";

  async function preview(fields: { parameter: ProfileParameter } | { accepts: string[] } |
    { rule_ids: string[] } | { requirement: RuleRequirement } | { citations: { parameter: string; evidence: string[] } }) {
    if (busy || disabled) return;
    const { profile_id, content_version } = profile;
    const change = JSON.stringify({ profile_id, content_version, next_content_version: nextEdition.trim(), ...fields });
    const command = "rule_ids" in fields || "requirement" in fields ? "preview_profile_rules" :
      "parameter" in fields ? "preview_profile_parameter" :
      "citations" in fields ? "preview_profile_citations" : "preview_profile_targets";
    setReview({ kind: "preparing" });
    try {
      const response = await invoke<string>(command, { session, change });
      setReview({ kind: "ready", proposal: JSON.parse(response) as ProfileChangePreview });
    } catch (error) {
      setReview({ kind: "failed", message: errorMessage(error, shellMessage("profile-change-preview-failed")) });
    }
  }

  async function save() {
    if (disabled || review.kind !== "ready") return;
    const { proposal } = review;
    setReview({ kind: "ready", proposal });
    try {
      await saveParameter(proposal.review);
    } catch (error) {
      setReview({ kind: "ready", proposal,
        saveError: errorMessage(error, shellMessage("profile-change-save-failed")) });
    }
  }

  return { review, busy, preview, save, clear: () => setReview({ kind: "idle" }) };
}

function ProfileChangeResult({ setup, targetChoices, review, disabled, save }: {
  setup: ProfileSetup | null;
  targetChoices: ParameterCatalog["artifact_targets"];
  review: ProfileChangeReview;
  disabled: boolean;
  save: () => Promise<void>;
}) {
  if (review.kind === "preparing") return <p role="status">{shellMessage("profile-change-checking")}</p>;
  if (review.kind === "failed") return <p className="error" role="alert">{review.message}</p>;
  if (review.kind !== "ready") return null;
  return <>
    <ProfileEditionReview setup={setup} profile={review.proposal.profile} proposed targetChoices={targetChoices}
      ruleExplanations={review.proposal.rule_explanations} />
    <ProfileConstraintChecks checks={review.proposal.constraint_checks} />
    <button type="button" disabled={disabled} onClick={save}>{shellMessage("profile-change-save")}</button>
    {review.saveError && <p className="error" role="alert">{review.saveError}</p>}
  </>;
}

function ProfileEvidenceChange({
  session, setup, profile, parameter, disabled, nextEdition, setNextEdition, saveParameter, targetChoices, openWithdrawal,
}: {
  session: string;
  setup: ProfileSetup | null;
  profile: ProfileEdition;
  parameter: ProfileParameter;
  disabled: boolean;
  nextEdition: string;
  setNextEdition: (version: string) => void;
  saveParameter: SaveProfileReview;
  targetChoices: ParameterCatalog["artifact_targets"];
  openWithdrawal: (subject: string) => void;
}) {
  const [lookup, setLookup] = useState<ProfileEvidenceLookup>({ kind: "loading" });
  const { review, busy, preview, save, clear } = useProfileChangeReview(session, profile, nextEdition, disabled, saveParameter);
  const { profile_id: profileId, content_version: contentVersion } = profile;
  const { name: field, evidence: prior = [] } = parameter;
  const cited = new Set(prior);

  useEffect(() => {
    let active = true;
    invoke<string>("list_profile_evidence", { session, profileId, contentVersion, parameter: field }).then((response) => {
      const { observations } = JSON.parse(response) as { observations: ProfileEvidence[] };
      if (active) setLookup({ kind: "ready", observations });
    }).catch((failure: unknown) => {
      if (active) setLookup({ kind: "failed", message: errorMessage(failure, shellMessage("profile-citation-read-failed")) });
    });
    return () => { active = false; };
  }, [session, profileId, contentVersion, field]);

  if (lookup.kind === "loading") return <p role="status">{shellMessage("profile-citation-reading")}</p>;
  if (lookup.kind === "failed") return <p className="error" role="alert">{lookup.message}</p>;
  if (!lookup.observations.length) return <p role="status">{shellMessage("profile-citation-empty")}</p>;
  async function previewChange(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const selected = new Set(new FormData(event.currentTarget).getAll("citation").map(String));
    const evidence = [...prior.filter((id) => selected.has(id)), ...[...selected].filter((id) => !cited.has(id))];
    await preview({ citations: { parameter: field, evidence } });
  }

  return <>
    <form id="profile-evidence-form" onSubmit={previewChange} onInput={clear}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <fieldset className="profile-evidence-choices">
          <legend>{shellMessage("profile-citation-choices")}</legend>
          <ul className="profile-evidence-list">
            {lookup.observations.map(({ observation, status }, index) => {
              const { id, claim, system, target, observer, date, procedure, result } = observation;
              const details = "profile-observation-" + index;
              return <li key={id}>
                <label><input type="checkbox" name="citation" value={id} defaultChecked={cited.has(id)}
                  aria-describedby={details} /><span>{id}</span></label>
                <small id={details}>{shellMessage("profile-citation-observation", {
                  status, result, value: profileValueLabel(claim.value),
                  receiver: [system.vendor, system.product, system.version].join(" "), target, observer, date, procedure,
                })}</small>
                {status === "active" && <button type="button" aria-label={shellMessage("profile-citation-withdraw-observation", {id})}
                  onClick={() => openWithdrawal(id)}>{shellMessage("profile-citation-withdraw")}</button>}
              </li>;
            })}
          </ul>
        </fieldset>
        <label><span>{shellMessage("profile-change-edition")}</span><input required value={nextEdition} autoComplete="off"
          placeholder="1.1.0" onChange={(event) => setNextEdition(event.currentTarget.value)} /></label>
        <button type="submit">{shellMessage("profile-change-preview")}</button>
      </fieldset>
    </form>
    {review.kind !== "idle" &&
      <ProfileChangeResult setup={setup} targetChoices={targetChoices} review={review} disabled={disabled} save={save} />}
  </>;
}

function ProfileObservationForm({ session, profile, disabled, fields, targets, saveObservation }: {
  session: string;
  profile: ProfileEdition;
  disabled: boolean;
  fields: ProfileParameterSpec[];
  targets: ParameterCatalog["artifact_targets"];
  saveObservation: SaveProfileReview;
}) {
  const [selection, setSelection] = useState("");
  const [review, setReview] = useState<ProfileObservationReview>({ kind: "idle" });
  const field = fields.find(({ field }) => field === selection);
  const busy = review.kind === "preparing";
  const clear = () => setReview({ kind: "idle" });
  const valueHints: Record<string, string> = {
    f32: shellMessage("profile-observation-hint-length"),
    vec2f: shellMessage("profile-observation-hint-pair"),
    notch_spec: shellMessage("profile-observation-hint-notch"),
    pen_map: shellMessage("profile-observation-hint-pens"),
  };

  async function previewObservation(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!field || disabled || busy) return;
    const form = new FormData(event.currentTarget);
    const read = (name: string) => String(form.get(name) ?? "").trim();
    const value = field.choices.length === 0
      ? read("observed_value")
      : field.choices.find((_, index) => String(index) === form.get("observed_value"))?.value;
    if (value === undefined) return;
    const { profile_id, content_version, system: { vendor, product } } = profile;
    const supersedes = read("supersedes");
    const observation = {
      schema_version: 1,
      id: read("id"),
      claim: { profile_id, content_version, parameter: field.field, value },
      system: { vendor, product, version: read("receiver") },
      target: read("target"),
      import_settings: read("settings"),
      artifact_hashes: read("artifacts"),
      procedure: read("procedure"),
      observer: read("observer"),
      date: read("date"),
      result: read("result"),
      ...(supersedes ? { supersedes } : {}),
    };
    setReview({ kind: "preparing" });
    try {
      const response = await invoke<string>("preview_profile_observation", { session, draft: JSON.stringify({ observation }) });
      const proposal = JSON.parse(response) as ProfileObservationPreview;
      if (typeof proposal.review !== "string") throw new Error(shellMessage("profile-observation-review-missing"));
      setReview({ kind: "ready", proposal });
    } catch (failure) {
      setReview({ kind: "failed", message: errorMessage(failure, shellMessage("profile-observation-preview-failed")) });
    }
  }

  async function save() {
    if (disabled || review.kind !== "ready") return;
    const { proposal } = review;
    setReview({ kind: "ready", proposal });
    try {
      await saveObservation(proposal.review);
    } catch (failure) {
      setReview({ kind: "ready", proposal,
        saveError: errorMessage(failure, shellMessage("profile-observation-save-failed")) });
    }
  }

  return <>
    <form id="profile-observation-form" onSubmit={previewObservation} onInput={clear}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <label><span>{shellMessage("profile-observation-id")}</span><input name="id" required autoComplete="off" placeholder="ev:cut-line" /></label>
        <label><span>{shellMessage("profile-citation-field")}</span>
          <select name="field" required value={selection} onChange={(event) => { setSelection(event.currentTarget.value); clear(); }}>
            <option value="" disabled>{shellMessage("profile-citation-choose-field")}</option>
            {fields.map(({ field, label }) => <option key={field} value={field}>{label}</option>)}
          </select>
        </label>
        {field && <label key={field.field}><span>{shellMessage("profile-observation-value")}</span>
          {field.choices.length > 0 ? <select name="observed_value" required defaultValue="">
            <option value="" disabled>{shellMessage("profile-parameter-choose-value")}</option>
            {field.choices.map(({ label }, index) => <option key={label} value={String(index)}>{label}</option>)}
          </select> : <>
            <input name="observed_value" required autoComplete="off" aria-describedby="profile-observation-value-hint" />
            <small id="profile-observation-value-hint">{valueHints[field.kind]}</small>
          </>}
        </label>}
        <label><span>{shellMessage("profile-observation-receiver")}</span><input name="receiver" required placeholder="13.2" autoComplete="off"
          defaultValue={profile.system.version_range.find((version) => !version.endsWith(".x")) ?? ""} /></label>
        <label><span>{shellMessage("profile-evidence-target")}</span><select name="target" required>
          {profile.accepts.map((target) => <option key={target} value={target}>
            {targets.find(({ value }) => value === target)?.label ?? target}
          </option>)}
        </select></label>
        <label><span>{shellMessage("profile-observation-settings")}</span><textarea name="settings" required rows={2} defaultValue="{}" /></label>
        <label><span>{shellMessage("profile-observation-artifacts")}</span><textarea name="artifacts" required rows={3} /></label>
        <label><span>{shellMessage("profile-evidence-procedure")}</span><textarea name="procedure" required rows={3} /></label>
        <label><span>{shellMessage("profile-observation-observer")}</span><input name="observer" required /></label>
        <label><span>{shellMessage("profile-observation-date")}</span><input name="date" type="date" required /></label>
        <label><span>{shellMessage("profile-observation-result")}</span><select name="result" required defaultValue="">
          <option value="" disabled>{shellMessage("profile-observation-choose-result")}</option>
          {Object.entries(observationResults).map(([value, label]) => <option key={value} value={value}>{label}</option>)}
        </select></label>
        <label><span>{shellMessage("profile-observation-supersedes-optional")}</span><input name="supersedes" autoComplete="off" /></label>
        <button type="submit">{shellMessage("profile-observation-preview")}</button>
      </fieldset>
    </form>
    {review.kind === "preparing" && <p role="status">{shellMessage("profile-observation-checking")}</p>}
    {review.kind === "failed" && <p className="error" role="alert">{review.message}</p>}
    {review.kind === "ready" && field && <>
      <ObservationPreview proposal={review.proposal} field={field} targets={targets} />
      <button type="button" disabled={disabled} onClick={save}>{shellMessage("profile-observation-save")}</button>
      {review.saveError && <p className="error" role="alert">{review.saveError}</p>}
    </>}
  </>;
}

function ProfileWithdrawalForm({ session, subject, disabled, catalog, saveWithdrawal }: {
  session: string;
  subject: string;
  disabled: boolean;
  catalog: ParameterCatalog;
  saveWithdrawal: SaveProfileReview;
}) {
  const [review, setReview] = useState<ProfileWithdrawalReview>({ kind: "idle" });
  const busy = review.kind === "preparing";

  async function preview(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled || busy) return;
    const form = new FormData(event.currentTarget);
    const revocation = Object.fromEntries(["id", "revokes", "observer", "date", "reason"]
      .map((name) => [name, String(form.get(name) ?? "").trim()]));
    setReview({ kind: "preparing" });
    try {
      const response = await invoke<string>("preview_profile_withdrawal", { session, draft: JSON.stringify({ revocation }) });
      const proposal = JSON.parse(response) as ProfileWithdrawalPreview;
      if (typeof proposal.review !== "string") throw new Error(shellMessage("profile-withdrawal-review-missing"));
      setReview({ kind: "ready", proposal });
    } catch (failure) {
      setReview({ kind: "failed", message: errorMessage(failure, shellMessage("profile-withdrawal-preview-failed")) });
    }
  }

  async function save() {
    if (disabled || review.kind !== "ready") return;
    const { proposal } = review;
    setReview({ kind: "ready", proposal });
    try {
      await saveWithdrawal(proposal.review);
    } catch (failure) {
      setReview({ kind: "ready", proposal,
        saveError: errorMessage(failure, shellMessage("profile-withdrawal-save-failed")) });
    }
  }

  return <>
    <form id="profile-withdrawal-form" onSubmit={preview} onInput={() => setReview({ kind: "idle" })}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <label><span>{shellMessage("profile-observation-id")}</span><input name="revokes" required autoComplete="off" defaultValue={subject} autoFocus /></label>
        <label><span>{shellMessage("profile-withdrawal-id")}</span><input name="id" required autoComplete="off" /></label>
        <label><span>{shellMessage("profile-observation-observer")}</span><input name="observer" required /></label>
        <label><span>{shellMessage("profile-observation-date")}</span><input name="date" type="date" required /></label>
        <label><span>{shellMessage("profile-withdrawal-reason")}</span><textarea name="reason" rows={3} required /></label>
        <button type="submit">{shellMessage("profile-withdrawal-preview")}</button>
      </fieldset>
    </form>
    {review.kind === "preparing" && <p role="status">{shellMessage("profile-withdrawal-checking")}</p>}
    {review.kind === "failed" && <p className="error" role="alert">{review.message}</p>}
    {review.kind === "ready" && <>
      <WithdrawalPreview proposal={review.proposal} catalog={catalog} />
      <button type="button" disabled={disabled} onClick={save}>{shellMessage("profile-withdrawal-save")}</button>
      {review.saveError && <p className="error" role="alert">{review.saveError}</p>}
    </>}
  </>;
}

function WithdrawalPreview({ proposal: { revocation, observation, path }, catalog }: {
  proposal: ProfileWithdrawalPreview;
  catalog: ParameterCatalog;
}) {
  const field = catalog.parameters.find(({ field }) => field === observation.claim.parameter);
  return <EvidenceReview titleId="proposed-withdrawal-title" title={shellMessage("profile-withdrawal-proposed", {id: revocation.id})} rows={[
    [shellMessage("profile-withdrawal-subject"), revocation.revokes],
    [shellMessage("profile-withdrawal-requester"), revocation.observer],
    [shellMessage("profile-withdrawal-date"), revocation.date],
    [shellMessage("profile-withdrawal-reason"), revocation.reason],
    ...observationDetails(observation, field, catalog.artifact_targets), [shellMessage("profile-evidence-ledger"), path],
  ]} />;
}

function ObservationPreview({ proposal: { observation, path }, field, targets }: {
  proposal: ProfileObservationPreview;
  field: ProfileParameterSpec;
  targets: ParameterCatalog["artifact_targets"];
}) {
  return <EvidenceReview titleId="proposed-observation-title" title={shellMessage("profile-observation-proposed", {id: observation.id})}
    rows={[...observationDetails(observation, field, targets), [shellMessage("profile-evidence-ledger"), path]]} />;
}

type EvidenceRow = [label: string, value: string, className?: string];

function observationDetails(observation: ProfileObservation, field: ProfileParameterSpec | undefined,
  targets: ParameterCatalog["artifact_targets"]): EvidenceRow[] {
  const { claim, system, target, observer, date, procedure, result, supersedes } = observation;
  const observed = field?.choices.find(({ value }) => value === claim.value)?.label ?? profileValueLabel(claim.value);
  const rows: EvidenceRow[] = [
    [shellMessage("profile-editions-edition"), claim.profile_id + " · " + claim.content_version],
    [shellMessage("profile-citation-field"), field?.label ?? claim.parameter.replaceAll("_", " ")],
    [shellMessage("profile-observation-value"), observed],
    [shellMessage("profile-evidence-receiver"), [system.vendor, system.product, system.version].join(" ")],
    [shellMessage("profile-evidence-target"), targets.find(({ value }) => value === target)?.label ?? target],
    [shellMessage("profile-evidence-import"), JSON.stringify(observation.import_settings)],
    [shellMessage("production-artifact-digests"),
      Object.entries(observation.artifact_hashes).map(([file, digest]) => file + " · " + digest).join("\n"), "profile-observation-digests"],
    [shellMessage("profile-evidence-procedure"), procedure],
    [shellMessage("profile-observation-observer"), observer],
    [shellMessage("profile-observation-date"), date],
    [shellMessage("profile-observation-result"), observationResults[result]],
  ];
  if (supersedes) rows.push([shellMessage("profile-observation-supersedes"), supersedes]);
  return rows;
}

function EvidenceReview({ titleId, title, rows }: { titleId: string; title: string; rows: EvidenceRow[] }) {
  return <section className="profile-review" aria-labelledby={titleId}>
    <h3 id={titleId}>{title}</h3>
    <EvidenceDetails rows={rows} />
  </section>;
}

function EvidenceDetails({ rows }: { rows: EvidenceRow[] }) {
  return <dl>{rows.map(([name, value, className]) => <div key={name}><dt>{name}</dt>
    <dd className={className}>{value}</dd></div>)}</dl>;
}

function ProfileTargetsChange({
  session, setup, profile, disabled, nextEdition, setNextEdition, saveParameter, targetChoices,
}: {
  session: string;
  setup: ProfileSetup | null;
  profile: ProfileEdition;
  disabled: boolean;
  nextEdition: string;
  setNextEdition: (version: string) => void;
  saveParameter: SaveProfileReview;
  targetChoices: ParameterCatalog["artifact_targets"];
}) {
  const { review, busy, preview, save, clear } = useProfileChangeReview(session, profile, nextEdition, disabled, saveParameter);
  const accepted = new Set(profile.accepts);
  const labels = new Map(targetChoices.map(({ value, label }) => [value, label]));
  const choices = [...new Set([...accepted, ...labels.keys()])];

  async function previewChange(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const accepts = new FormData(event.currentTarget).getAll("accepts").map(String);
    await preview({ accepts });
  }

  return <>
    <form id="profile-target-form" onSubmit={previewChange} onInput={clear}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <label><span>{shellMessage("profile-change-edition")}</span><input required value={nextEdition} autoComplete="off"
          placeholder="1.1.0" onChange={(event) => setNextEdition(event.currentTarget.value)} /></label>
        <fieldset className="profile-target-choices">
          <legend>{shellMessage("profile-target-choices")}</legend>
          {choices.map((target) => <label key={target}>
            <input type="checkbox" name="accepts" value={target} defaultChecked={accepted.has(target)} />
            <span>{labels.get(target) ?? target}</span>
          </label>)}
        </fieldset>
        <button type="submit">{shellMessage("profile-change-preview")}</button>
      </fieldset>
    </form>
    {review.kind !== "idle" &&
      <ProfileChangeResult setup={setup} targetChoices={targetChoices} review={review} disabled={disabled} save={save} />}
  </>;
}

function ProfileRulesChange({
  session, setup, profile, disabled, nextEdition, setNextEdition, saveParameter, targetChoices,
}: {
  session: string;
  setup: ProfileSetup | null;
  profile: ProfileEdition;
  disabled: boolean;
  nextEdition: string;
  setNextEdition: (version: string) => void;
  saveParameter: SaveProfileReview;
  targetChoices: ParameterCatalog["artifact_targets"];
}) {
  const [rules, setRules] = useState(() => profile.constraints_ast.map(({ id }) => id));
  const { review, busy, preview, save, clear } = useProfileChangeReview(session, profile, nextEdition, disabled, saveParameter);
  const ruleExplanations = profile.rule_explanations ?? {};

  function moveRule(index: number, offset: number) {
    const next = index + offset;
    if (busy || disabled || next < 0 || next >= rules.length) return;
    const moved = [...rules];
    [moved[index], moved[next]] = [moved[next], moved[index]];
    setRules(moved);
    clear();
  }

  async function previewChange(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const rule_ids = new FormData(event.currentTarget).getAll("rule_ids").map(String);
    await preview({ rule_ids });
  }

  return <>
    <form id="profile-rule-form" onSubmit={previewChange} onInput={clear}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <label><span>{shellMessage("profile-change-edition")}</span><input required value={nextEdition} autoComplete="off"
          placeholder="1.1.0" onChange={(event) => setNextEdition(event.currentTarget.value)} /></label>
        <fieldset className="profile-rule-choices">
          <legend>{shellMessage("profile-rule-order-keep")}</legend>
          <ol className="profile-rule-list">
            {rules.map((id, index) => <li key={id}>
              <label><input type="checkbox" name="rule_ids" value={id} defaultChecked /><span>{id}</span></label>
              {Object.hasOwn(ruleExplanations, id) && <small>{ruleExplanations[id]}</small>}
              <div className="rule-actions">
                <button type="button" aria-label={shellMessage("profile-rule-order-move-earlier", {rule: id})} disabled={index === 0}
                  onClick={() => moveRule(index, -1)}>{shellMessage("profile-rule-order-earlier")}</button>
                <button type="button" aria-label={shellMessage("profile-rule-order-move-later", {rule: id})} disabled={index === rules.length - 1}
                  onClick={() => moveRule(index, 1)}>{shellMessage("profile-rule-order-later")}</button>
              </div>
            </li>)}
          </ol>
        </fieldset>
        <button type="submit">{shellMessage("profile-change-preview")}</button>
      </fieldset>
    </form>
    {review.kind !== "idle" &&
      <ProfileChangeResult setup={setup} targetChoices={targetChoices} review={review} disabled={disabled} save={save} />}
  </>;
}

function ProfileRequirementChange({
  session, setup, profile, disabled, nextEdition, setNextEdition, saveParameter, catalog,
}: {
  session: string;
  setup: ProfileSetup | null;
  profile: ProfileEdition;
  disabled: boolean;
  nextEdition: string;
  setNextEdition: (version: string) => void;
  saveParameter: SaveProfileReview;
  catalog: ParameterCatalog;
}) {
  const [field, setField] = useState("");
  const { review, busy, preview, save, clear } = useProfileChangeReview(session, profile, nextEdition, disabled, saveParameter);
  const savedFields = new Map(profile.parameters.map((parameter) => [parameter.name, parameter]));
  const fields = catalog.parameters.filter(({ field, kind, choices }) =>
    (kind === "f32" || choices.length > 0) && savedFields.has(field));
  const parameter = fields.find((spec) => spec.field === field) ?? fields[0];
  if (!parameter) return null;
  const parameterName = parameter.field;
  const length = parameter.kind === "f32";
  const domain = savedFields.get(parameterName)?.domain ?? [];
  const choices = !length && domain.length ? domain.map((value) =>
    parameter.choices.find((choice) => choice.value === value)).filter((choice) => choice !== undefined) : parameter.choices;

  async function previewChange(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const value = length ? String(data.get("limit") ?? "").trim()
      : choices.find((_, index) => String(index) === data.get("value"))?.value;
    if (value === undefined) return;
    const requirement: RuleRequirement = {
      id: String(data.get("id") ?? "").trim(),
      parameter: parameterName,
      value,
      source: String(data.get("source") ?? "").trim(),
    };
    if (length) {
      const relation = data.get("relation");
      if (relation !== "at_most" && relation !== "at_least") return;
      requirement.relation = relation;
    }
    const artifact = data.get("artifact");
    if (typeof artifact === "string" && artifact) requirement.artifact = artifact;
    await preview({ requirement });
  }

  return <>
    <form id="profile-requirement-form" onSubmit={previewChange} onInput={clear}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <label><span>{shellMessage("profile-change-edition")}</span><input required value={nextEdition} autoComplete="off" autoFocus
          placeholder="1.1.0" onChange={(event) => setNextEdition(event.currentTarget.value)} /></label>
        <label><span>{shellMessage("profile-requirement-name")}</span><input name="id" required autoComplete="off" placeholder="keep-cut-line" /></label>
        <label><span>{shellMessage("profile-requirement-field")}</span>
          <select name="field" value={parameterName} onChange={(event) => setField(event.currentTarget.value)}>
            {fields.map(({ field, label }) => <option key={field} value={field}>{label}</option>)}
          </select>
        </label>
        {length ? <>
          <label key={parameterName + "-relation"}><span>{shellMessage("profile-requirement-comparison")}</span>
            <select name="relation" defaultValue="at_most">
              <option value="at_most">{shellMessage("profile-requirement-at-most")}</option>
              <option value="at_least">{shellMessage("profile-requirement-at-least")}</option>
            </select>
          </label>
          <label key={parameterName + "-limit"}><span>{shellMessage("profile-requirement-limit")}</span>
            <input name="limit" required inputMode="decimal" autoComplete="off" />
          </label>
        </> : <label><span>{shellMessage("profile-requirement-value")}</span>
          <select key={parameterName} name="value" required defaultValue="">
            <option value="">{shellMessage("profile-parameter-choose-value")}</option>
            {choices.map(({ label }, index) => <option key={label} value={String(index)}>{label}</option>)}
          </select>
        </label>}
        <label><span>{shellMessage("profile-requirement-scope")}</span>
          <select name="artifact">
            <option value="">{shellMessage("profile-requirement-whole")}</option>
            {profile.accepts.map((target) => <option key={target} value={target}>
              {catalog.artifact_targets.find(({ value }) => value === target)?.label ?? target}
            </option>)}
          </select>
        </label>
        <label><span>{shellMessage("profile-requirement-source")}</span><input name="source" required /></label>
        <button type="submit">{shellMessage("profile-change-preview")}</button>
      </fieldset>
    </form>
    {review.kind !== "idle" && <ProfileChangeResult setup={setup} targetChoices={catalog.artifact_targets}
      review={review} disabled={disabled} save={save} />}
  </>;
}

function ProfileParameterChange({
  session, setup, profile, parameter, spec, disabled, nextEdition, setNextEdition, saveParameter, notchShapes, penFunctions,
  targetChoices,
}: {
  session: string;
  setup: ProfileSetup | null;
  profile: ProfileEdition;
  parameter: ProfileParameter;
  spec: ProfileParameterSpec;
  disabled: boolean;
  nextEdition: string;
  setNextEdition: (version: string) => void;
  saveParameter: SaveProfileReview;
  notchShapes: ParameterCatalog["notch_shapes"];
  penFunctions: ParameterCatalog["pen_functions"];
  targetChoices: ParameterCatalog["artifact_targets"];
}) {
  const [state, setState] = useState(parameter.state);
  const { review, busy, preview, save, clear } = useProfileChangeReview(session, profile, nextEdition, disabled, saveParameter);
  const [allowedValues, setAllowedValues] = useState(parameter.domain);
  const [selectedValue, setSelectedValue] = useState<ProfileValue | null>();
  const domain = allowedValues ?? [];
  const numeric = spec.kind === "f32";
  const notch = spec.kind === "notch_spec";
  const pair = spec.kind === "vec2f";
  const pens = spec.kind === "pen_map";
  const editAllowedValues = spec.permits_domain;
  const numberInput = numeric && domain.length === 0;
  const options = numeric
    ? domain.map((value) => ({ label: profileValueLabel(value), value }))
    : domain.length === 0 ? spec.choices
      : domain.flatMap((permitted) => spec.choices.filter(({ value }) => value === permitted));
  const unknown = state === "unknown";
  const valueLabel = unknown ? shellMessage("profile-uncertainty-default") : shellMessage("profile-uncertainty-value");
  const currentValue = unknown ? parameter.default : parameter.value;
  const answer = selectedValue === undefined ? currentValue : selectedValue;
  const choiceAnswer = numeric && typeof answer === "string" ? answer.trim() : answer;
  const pairValues = Array.isArray(currentValue) ? currentValue : [];
  const penValues = typeof currentValue === "object" && !Array.isArray(currentValue) ? currentValue : {};
  const currentChoice = options.findIndex(({ value }) => value === choiceAnswer);

  function updateAllowedValues(next: ProfileValue[] | undefined) {
    setAllowedValues(next);
    if (choiceAnswer !== undefined && choiceAnswer !== null && next?.length && !next.includes(choiceAnswer)) {
      setSelectedValue(null);
    }
    clear();
  }

  async function previewChange(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || disabled) return;
    const fields = new FormData(event.currentTarget);
    const read = (name: string) => String(fields.get(name) ?? "").trim();
    const replacement = { ...parameter, state };
    if (editAllowedValues) {
      if (allowedValues === undefined) delete replacement.domain;
      else replacement.domain = allowedValues;
    }
    delete replacement.value;
    delete replacement.default;
    delete replacement.resolve;
    delete replacement.artifact_effect;
    delete replacement.provenance;
    if (fields.has("clear_evidence")) delete replacement.evidence;
    let value: ProfileValue | undefined;
    if (pair) {
      const percentages = [read("shrinkage_x"), read("shrinkage_y")];
      if (percentages.some((percentage) => percentage !== "")) value = percentages;
    } else if (notch || pens) {
      const names = pens ? penFunctions.map(({ value }) => value) : ["code", "depth_mm", "width_mm", "sample_mm"];
      const entries = names
        .map((field) => [field, read(field)] as const)
        .filter(([, text]) => text !== "");
      if (entries.length > 0) value = Object.fromEntries(entries);
    } else {
      const input = read("value");
      if (input !== "") value = numberInput ? input : options[Number(input)]?.value;
    }
    if (unknown) {
      replacement.resolve = "ask_human";
      if (value !== undefined) replacement.default = value;
      const effect = read("artifact_effect");
      if (effect === "blocks_release" || effect === "blocks_all") replacement.artifact_effect = effect;
    } else if (state !== "choice") {
      replacement.value = value;
    }
    if (state === "preference") replacement.provenance = read("provenance");
    await preview({ parameter: replacement });
  }

  return <>
    <form id="profile-parameter-form" onSubmit={previewChange} onInput={clear}>
      <fieldset className="profile-controls" disabled={disabled || busy} aria-busy={busy}>
        <p className="hint">{spec.hint}</p>
        <div className="profile-fields">
          <label><span>{shellMessage("profile-change-edition")}</span><input required value={nextEdition} autoComplete="off"
            placeholder="1.1.0" onChange={(event) => setNextEdition(event.currentTarget.value)} /></label>
          <label><span>{shellMessage("profile-parameter-state")}</span><select value={state} onChange={(event) => {
            setState(event.currentTarget.value as ProfileParameterState);
            setSelectedValue(undefined);
            clear();
          }}>
            <option value="known">{shellMessage("profile-parameter-known")}</option>
            <option value="unknown">{shellMessage("profile-review-unknown")}</option>
            <option value="assumed">{shellMessage("profile-review-assumed")}</option>
            <option value="preference">{shellMessage("profile-review-preference")}</option>
            <option value="choice" disabled={spec.kind !== "bool" && domain.length === 0}>{shellMessage("profile-review-choice")}</option>
          </select></label>
          {state !== "choice" && !notch && !pair && !pens && <label key={state}><span>{valueLabel}</span>
            {numberInput ? <input name="value" inputMode="decimal" autoComplete="off" required={!unknown}
              value={answer == null ? "" : profileValueLabel(answer)}
              onChange={(event) => setSelectedValue(event.currentTarget.value)} />
              : <select name="value" required={!unknown} value={currentChoice < 0 ? "" : currentChoice}
                onChange={(event) => {
                  const index = event.currentTarget.value;
                  setSelectedValue(index === "" ? null : options[Number(index)]?.value ?? null);
                }}>
                <option value="" disabled={!unknown}>
                  {unknown ? shellMessage("profile-parameter-no-default") : shellMessage("profile-parameter-choose-value")}
                </option>
                {options.map(({ label }, index) => <option key={index} value={index}>{label}</option>)}
              </select>}
          </label>}
          {unknown && <label><span>{shellMessage("profile-uncertainty-effect")}</span>
            <select name="artifact_effect" defaultValue={parameter.artifact_effect ?? ""}>
              <option value="">{shellMessage("profile-parameter-project-policy")}</option>
              <option value="blocks_release">{shellMessage("profile-parameter-block-release")}</option>
              <option value="blocks_all">{shellMessage("profile-parameter-block-all")}</option>
          </select></label>}
          {state === "preference" && <label><span>{shellMessage("profile-parameter-preference-source")}</span>
            <input name="provenance" required defaultValue={parameter.provenance ?? ""} /></label>}
        </div>
        {editAllowedValues && <ProfileAllowedValues spec={spec} domain={allowedValues}
          initialNumber={numeric && typeof choiceAnswer === "string" ? choiceAnswer : undefined}
          onChange={updateAllowedValues} />}
        {state !== "choice" && notch && <ProfileNotchInput key={state} value={currentValue} shapes={notchShapes} unknown={unknown} />}
        {state !== "choice" && pair && <fieldset key={state} className="profile-fields profile-pair-fields">
          <legend>{valueLabel}</legend>
          <label><span>{shellMessage("profile-shrinkage-x")}</span><input name="shrinkage_x" autoComplete="off" required={!unknown}
            defaultValue={profileValueLabel(pairValues[0] ?? "")} /></label>
          <label><span>{shellMessage("profile-shrinkage-y")}</span><input name="shrinkage_y" autoComplete="off" required={!unknown}
            defaultValue={profileValueLabel(pairValues[1] ?? "")} /></label>
        </fieldset>}
        {state !== "choice" && pens && <fieldset key={state} className="profile-fields profile-pen-fields">
          <legend>{valueLabel}</legend>
          {penFunctions.map(({ label, value }) => <label key={value}><span>{label}</span>
            <input name={value} inputMode="numeric" autoComplete="off"
              defaultValue={profileValueLabel(penValues[value] ?? "")} /></label>)}
        </fieldset>}
        {Boolean(parameter.evidence?.length) && <label className="clear-profile-evidence">
          <input name="clear_evidence" type="checkbox" />{shellMessage("profile-parameter-clear-evidence")}
        </label>}
        <button type="submit">{shellMessage("profile-change-preview")}</button>
      </fieldset>
    </form>
    {review.kind !== "idle" &&
      <ProfileChangeResult setup={setup} targetChoices={targetChoices} review={review} disabled={disabled} save={save} />}
  </>;
}

function ProfileAllowedValues({ spec, domain, initialNumber, onChange }: {
  spec: ProfileParameterSpec;
  domain?: ProfileValue[];
  initialNumber?: string;
  onChange: (values: ProfileValue[] | undefined) => void;
}) {
  const [adding, setAdding] = useState("");
  const numeric = spec.kind === "f32";
  const available = spec.choices.filter(({ value }) => !domain?.includes(value));
  const valueToAdd = available.some((choice) => String(choice.value) === adding)
    ? adding : String(available[0]?.value ?? "");
  const nextChoice = available.find(({ value }) => String(value) === valueToAdd);
  const addition = numeric ? adding.trim() || undefined : nextChoice?.value;
  const numericSeed = initialNumber ? [initialNumber] : [];
  const startingDomain = numeric ? numericSeed : spec.choices.map(({ value }) => value);
  return <fieldset className="profile-allowed-values">
    <legend>{shellMessage("profile-uncertainty-allowed")}</legend>
    {!spec.requires_domain && <label className="profile-allowed-limit">
      <input type="checkbox" checked={domain !== undefined} onChange={(event) =>
        onChange(event.currentTarget.checked ? startingDomain : undefined)} />
      {shellMessage("profile-domain-limit")}
    </label>}
    {domain && <ol aria-label={shellMessage("profile-domain-order")}>
      {domain.map((value, index, values) => {
        const label = spec.choices.find((choice) => choice.value === value)?.label ?? profileValueLabel(value);
        function move(destination: number) {
          const next = values.slice();
          next.splice(index, 1);
          next.splice(destination, 0, value);
          onChange(next);
        }
        return <li key={numeric ? index : String(value)} tabIndex={-1}>{label}<span className="profile-allowed-actions">
          <button type="button" disabled={index === 0} aria-label={shellMessage("profile-domain-move-earlier", {value: label})}
            onClick={() => move(index - 1)}>{shellMessage("profile-domain-earlier")}</button>
          <button type="button" disabled={index === values.length - 1} aria-label={shellMessage("profile-domain-move-later", {value: label})}
            onClick={() => move(index + 1)}>{shellMessage("profile-domain-later")}</button>
          <button type="button" disabled={!numeric && values.length === 1} aria-label={shellMessage("profile-domain-remove-value", {value: label})}
            onClick={(event) => {
              const row = event.currentTarget.closest("li");
              const next = row?.nextElementSibling;
              const neighbor = numeric && next ? row : next ?? row?.previousElementSibling;
              if (neighbor instanceof HTMLElement) neighbor.focus();
              if (!neighbor && numeric) row?.closest("fieldset")?.querySelector<HTMLInputElement>("input[inputmode=decimal]")?.focus();
              onChange(values.filter((_, position) => position !== index));
            }}>{shellMessage("profile-domain-remove")}</button>
        </span></li>;
      })}
    </ol>}
    {domain && (numeric || nextChoice) && <div className="profile-allowed-add">
      {numeric
        ? <input aria-label={shellMessage("profile-domain-number")} inputMode="decimal" autoComplete="off" value={adding}
          onChange={(event) => setAdding(event.currentTarget.value)} />
        : <select aria-label={shellMessage("profile-domain-value")} value={valueToAdd} onChange={(event) => setAdding(event.currentTarget.value)}>
          {available.map(({ label, value }) => <option key={String(value)} value={String(value)}>{label}</option>)}
        </select>}
      <button type="button" disabled={addition === undefined} onClick={(event) => {
        if (addition === undefined) return;
        const fieldset = event.currentTarget.closest("fieldset");
        if (numeric) {
          setAdding("");
          fieldset?.querySelector<HTMLInputElement>("input[inputmode=decimal]")?.focus();
        } else if (available.length === 1) {
          fieldset?.querySelector<HTMLElement>("li:last-child")?.focus();
        }
        onChange([...domain, addition]);
      }}>{shellMessage("profile-domain-add")}</button>
    </div>}
  </fieldset>;
}

function ProfileNotchInput({ value, shapes, unknown }: {
  value?: ProfileValue;
  shapes: ParameterCatalog["notch_shapes"];
  unknown: boolean;
}) {
  const fields = typeof value === "object" && !Array.isArray(value) ? value : {};
  const savedValue = (field: string) => {
    const saved = fields[field];
    return typeof saved === "string" ? saved : "";
  };
  return <fieldset className="profile-fields profile-notch-fields">
    <legend>{unknown ? shellMessage("profile-uncertainty-default") : shellMessage("profile-uncertainty-value")}</legend>
    <label><span>{shellMessage("profile-notch-shape")}</span><select name="code" required={!unknown} defaultValue={savedValue("code")}>
      <option value="" disabled={!unknown}>
        {unknown ? shellMessage("profile-notch-choose-default") : shellMessage("profile-notch-choose")}
      </option>
      {shapes.map(({ label, value }) => <option key={value} value={value}>{label}</option>)}
    </select></label>
    <label><span>{shellMessage("profile-notch-depth")}</span><input name="depth_mm" inputMode="decimal" required={!unknown}
      autoComplete="off" defaultValue={savedValue("depth_mm")} /></label>
    <label><span>{shellMessage("profile-notch-width")}</span><input name="width_mm" inputMode="decimal"
      autoComplete="off" defaultValue={savedValue("width_mm")} /></label>
    <label><span>{shellMessage("profile-notch-sample")}</span><input name="sample_mm" inputMode="decimal" required={!unknown}
      autoComplete="off" defaultValue={savedValue("sample_mm")} aria-describedby="profile-notch-sample-hint" />
      <small id="profile-notch-sample-hint">{shellMessage("profile-notch-sample-hint")}</small>
    </label>
  </fieldset>;
}

function ProfileConstraintChecks({ checks }: { checks: ProfileConstraintCheck[] }) {
  return checks.length > 0 && <ul aria-label={shellMessage("profile-change-checks")}>
    {checks.map(({ target, outcome, explanation }) => <li key={target ?? "profile"}>
      {shellMessage("profile-constraint-verdict", {target: target ?? "profile", outcome})}
      {outcome !== "satisfied" && explanation.length > 0 && <ul>{explanation.map((line, index) => <li key={index}>{line}</li>)}</ul>}
    </li>)}
  </ul>;
}

function profileValueLabel(value: ProfileValue): string {
  if (typeof value === "boolean") return value ? shellMessage("profile-evidence-yes") : shellMessage("profile-evidence-no");
  if (Array.isArray(value)) return value.map(profileValueLabel).join(", ");
  if (typeof value === "object") {
    return Object.entries(value).map(([field, item]) => field.replaceAll("_", " ") + " " + profileValueLabel(item)).join(", ");
  }
  return value;
}

function profileArtifactEffect(effect: ProfileParameter["artifact_effect"]): string | undefined {
  if (effect === "blocks_all") return shellMessage("profile-parameter-block-all");
  if (effect === "blocks_release") return shellMessage("profile-parameter-block-release");
  return undefined;
}

function ProfileEditionReview({
  setup, profile, saved = false, proposed = false, targetChoices = [], ruleExplanations = profile.rule_explanations,
}: {
  setup: ProfileSetup | null;
  profile: ProfileEdition;
  saved?: boolean;
  proposed?: boolean;
  targetChoices?: ParameterCatalog["artifact_targets"];
  ruleExplanations?: ProfileEdition["rule_explanations"];
}) {
  const { vendor, product, version_range } = profile.system;
  const title = proposed ? "proposed-profile-review-title" : saved ? "saved-profile-review-title" : "profile-review-title";
  const targets = (profile.accepts ?? []).map((value) => targetChoices.find((choice) => choice.value === value)?.label ?? value);
  return (
    <section className="profile-review" aria-labelledby={title}>
      <h3 id={title}>{shellMessage("draft-edition-choice", {profile: profile.profile_id, version: profile.content_version})}</h3>
      <p>{shellMessage("profile-review-receiver", {vendor, product, versions: version_range.join(", ")})}</p>
      <dl>
        {profile.parameters.map((parameter) => {
          const question = setup?.questions.find(({ field }) => field === parameter.name);
          const unknown = parameter.state === "unknown";
          const choice = question?.choices.find(({ value }) => value === (unknown ? null : parameter.value));
          const value = choice?.label ?? (unknown ? shellMessage("profile-review-unknown") : profileValueLabel(parameter.value ?? []));
          const effect = profileArtifactEffect(parameter.artifact_effect);
          const label = unknown ? effect : saved || proposed ? profileStateLabels[parameter.state] : setup?.required_value;
          const defaultChoice = question?.choices.find(({ value }) => value === parameter.default);
          const fallback = parameter.default === undefined ? ""
            : shellMessage("profile-review-default", {value: defaultChoice?.label ?? profileValueLabel(parameter.default)});
          const allowed = (saved || proposed) && parameter.domain?.length
            ? shellMessage("profile-review-allowed", {values: parameter.domain.map((item) =>
              question?.choices.find(({ value }) => value === item)?.label ?? profileValueLabel(item)).join(", ")})
            : "";
          const source = parameter.provenance ? shellMessage("profile-review-source", {source: parameter.provenance}) : "";
          const evidence = parameter.evidence?.length ? shellMessage("profile-review-evidence", {ids: parameter.evidence.join(", ")}) : "";
          return (
            <div key={parameter.name}>
              <dt>{question?.label ?? parameter.name.replaceAll("_", " ")}</dt>
              <dd>{[value, label, fallback, allowed, source, evidence].filter(Boolean).join(" · ")}</dd>
            </div>
          );
        })}
      </dl>
      {ruleExplanations && (profile.constraints_ast.length ? <>
        <p>{shellMessage("profile-review-rules-order")}</p>
        <ol aria-label={shellMessage("profile-review-rules-region")}>
          {profile.constraints_ast.map(({ id }) => <li key={id}>
            {id}{Object.hasOwn(ruleExplanations, id) && " · " + ruleExplanations[id]}
          </li>)}
        </ol>
      </> : <p>{shellMessage("profile-review-rules-empty")}</p>)}
      {(saved || proposed) && <p>{targets.length
        ? shellMessage("profile-review-targets", {targets: targets.join(", ")})
        : shellMessage("profile-review-no-targets")}</p>}
    </section>
  );
}

type DraftExportContext = {
  session: string;
  view: string;
  orderSizes: string[];
  disabled: boolean;
  setSaving: (saving: boolean) => void;
};

function QuotePackControls({ session, view, orderSizes = [], disabled, setSaving }: DraftExportContext) {
  const [preview, setPreview] = useState<QuotePreview>({ kind: "idle" });
  const [save, setSave] = useState<ExportState>({ kind: "idle" });
  const [invalidSize, setInvalidSize] = useState<string | null>(null);
  const content = useRef<HTMLElement>(null);
  const order = useRef<HTMLDetailsElement>(null);
  const orderFields = useRef<HTMLFieldSetElement>(null);
  const running = preview.kind === "running";
  const saving = save.kind === "running";
  const busy = disabled || running || saving;

  useEffect(() => {
    if (preview.kind === "ready") content.current?.focus();
  }, [preview]);

  function orderInput(size: string) {
    const field = orderFields.current?.elements.namedItem(size);
    return field instanceof HTMLInputElement ? field : null;
  }

  function readQuoteOrder() {
    const values = orderSizes.map((size) => [size, orderInput(size)?.value ?? ""] as const);
    const { request, invalidSize } = quoteOrderSettings(values);
    if (invalidSize === undefined) return request;
    if (order.current) order.current.open = true;
    setInvalidSize(invalidSize);
    orderInput(invalidSize)?.focus();
    return null;
  }

  async function previewQuote() {
    if (busy) return;
    const request = readQuoteOrder();
    if (request === null) return;
    setSaving(true);
    setPreview({ kind: "running" });
    try {
      const report = await invoke<string>("preview_quote_pack", { session, view, request });
      setPreview({ kind: "ready", display: quotePackDisplay(JSON.parse(report), shellMessage) });
    } catch (error) {
      setPreview({ kind: "failed", message: errorMessage(error, shellMessage("quote-preview-error")) });
    } finally {
      setSaving(false);
    }
  }

  async function saveQuote() {
    if (busy) return;
    const request = readQuoteOrder();
    if (request === null) return;
    setSaving(true);
    setSave({ kind: "running" });
    try {
      const report = await invoke<string>("save_quote_pack", { session, view, request });
      const { path, document_path } = JSON.parse(report) as { path: string; document_path: string };
      setSave({ kind: "saved", files: [path, document_path] });
    } catch (error) {
      const blocked = typeof error === "object" && error !== null && "code" in error
        && error.code === "quote_pack_blocked";
      const message = blocked ? shellMessage("quote-save-blocked") : errorMessage(error, shellMessage("quote-save-error"));
      setSave({ kind: "failed", message });
    } finally {
      setSaving(false);
    }
  }

  return <div className="profile-review">
    {orderSizes.length > 0 && <details id="quote-pack-order" ref={order}>
      <summary id="quote-order-heading">{shellMessage("quote-order-heading")}</summary>
      <p id="quote-order-hint">{shellMessage("quote-order-hint")}</p>
      <fieldset id="quote-order-fields" ref={orderFields} className="profile-fields quote-order-fields" disabled={busy}
        aria-labelledby="quote-order-heading" aria-describedby="quote-order-hint" onInput={() => {
          setPreview({kind: "idle"});
          setSave({kind: "idle"});
          setInvalidSize(null);
        }}>
        {orderSizes.map((size) => <label key={size}>
          <span>{shellMessage("quote-order-field", {size})}</span>
          <input name={size} type="text" inputMode="numeric" autoComplete="off" aria-invalid={invalidSize === size || undefined} />
        </label>)}
      </fieldset>
      {invalidSize !== null && <p className="error" role="alert">{shellMessage("quote-order-invalid", {size: invalidSize})}</p>}
    </details>}
    <div className="quote-pack-actions">
      <button type="button" disabled={busy} aria-controls="quote-pack-preview" onClick={previewQuote}>{shellMessage("quote-preview")}</button>
      <button type="button" disabled={busy} aria-controls="quote-pack-save" onClick={saveQuote}>{shellMessage("quote-save")}</button>
    </div>
    <div id="quote-pack-save" role="status">
      {saving && <p>{shellMessage("quote-saving")}</p>}
      {save.kind === "saved" && <>
        <p>{shellMessage("quote-saved-project")}</p>
        <ul>{save.files.map((file) => <li key={file}><code>{file}</code></li>)}</ul>
      </>}
    </div>
    {save.kind === "failed" && <p className="error" role="alert">{save.message}</p>}
    {running && <p role="status">{shellMessage("quote-checking")}</p>}
    {preview.kind === "failed" && <p className="error" role="alert">{preview.message}</p>}
    <section id="quote-pack-preview" className="quote-pack-preview" aria-labelledby="quote-pack-title"
      tabIndex={-1} ref={content} hidden={preview.kind !== "ready"}>
      {preview.kind === "ready" && <>
        <h3 id="quote-pack-title">{preview.display.title}</h3>
        <p>{preview.display.context}</p>
        {preview.display.blockers.length > 0 && <ul>
          {preview.display.blockers.map((blocker, index) => <li key={index}>{blocker}</li>)}
        </ul>}
        {preview.display.sections.map(([label, rows]) => <details key={label}>
          <summary>{label}</summary>
          <ul>{rows.map((row, index) => <li key={index}>{row}</li>)}</ul>
        </details>)}
      </>}
    </section>
  </div>;
}

function ProfileDraftExport({ session, view, orderSizes, disabled, setSaving }: DraftExportContext) {
  const [inventory, setInventory] = useState<EditionsLoad>({ kind: "loading" });
  const [settings, setSettings] = useState({
    edition: "", format: "dxf", notchContext: "", rollWidth: "", paperLayout: "a0", replace: false,
  });
  const [result, setResult] = useState<DraftExportResult>({ kind: "idle" });
  const [targets, setTargets] = useState<DraftExportRequest[]>([]);
  const checkButton = useRef<HTMLButtonElement>(null);
  const manifestButton = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const addTargetButton = useRef<HTMLButtonElement>(null);
  const prepareTargetsButton = useRef<HTMLButtonElement>(null);
  const ready = inventory.kind === "ready" ? inventory.inventory : null;
  const edition = ready?.editions.find(({ path }) => path === settings.edition);
  const saving = result.kind === "running";
  const checking = result.kind === "checking";
  const preparing = result.kind === "preparing";
  const busy = saving || checking || preparing;
  const rollWidthInvalid = result.kind === "failed" && result.field === "roll_width";
  const checkingJob = checking ? result.job : undefined;
  const canceling = checking && result.canceling;
  const previewing = checking && result.review === "manifest";
  const canceledReview = result.kind === "canceled" ? result.review : undefined;

  useEffect(() => {
    let active = true;
    invoke<string>("list_profile_editions", { session }).then((response) => {
      if (active) setInventory({ kind: "ready", inventory: JSON.parse(response) as SavedEditions });
    }).catch((failure: unknown) => {
      if (active) setInventory({ kind: "failed", error: errorMessage(failure, shellMessage("draft-load-editions-failed")) });
    });
    return () => { active = false; };
  }, [session]);

  useEffect(() => {
    if (checkingJob && !canceling) cancelButton.current?.focus();
    if (canceledReview) (canceledReview === "manifest" ? manifestButton : checkButton).current?.focus();
  }, [checkingJob, canceling, canceledReview]);

  function changeSettings(changes: Partial<typeof settings>) {
    setSettings({ ...settings, ...changes, replace: false });
    setResult({ kind: "idle" });
  }

  function readDraftRequest(form: HTMLFormElement): DraftExportRequest | undefined {
    if (disabled || busy || !edition) return;
    const { profile_id: profileId, content_version: contentVersion } = edition;
    let artifact: DraftExportArtifact = { format: "dxf" };
    if (settings.format === "hpgl") {
      const millimetres = /^(\d*)(?:\.(\d{1,3}))?$/.exec(settings.rollWidth.trim());
      const rollWidthUm = millimetres ? Number(millimetres[1] + (millimetres[2] ?? "").padEnd(3, "0")) : 0;
      if (!Number.isSafeInteger(rollWidthUm) || rollWidthUm <= 0) {
        setResult({ kind: "failed", field: "roll_width", message: shellMessage("draft-roll-width-invalid") });
        const input = form.elements.namedItem("roll_width");
        if (input instanceof HTMLElement) input.focus();
        return;
      }
      artifact = { format: "hpgl", rollWidthUm };
    } else if (settings.format === "pdf") {
      artifact = { format: "pdf", layout: settings.paperLayout };
    }
    return { profileId, contentVersion, artifact, notchContext: settings.notchContext || null, replace: settings.replace };
  }

  function runCurrentDraftAction(form: HTMLFormElement | null, action: "save" | "prepare" | ProductionReview) {
    const request = form && readDraftRequest(form);
    if (request) return runDraftAction(request, action);
  }

  function addTarget(form: HTMLFormElement | null) {
    const request = form && readDraftRequest(form);
    if (!request) return;
    const target = { ...request, notchContext: null, replace: false };
    const alreadySelected = targets.some(({ artifact }) => artifact.format === target.artifact.format);
    setTargets(alreadySelected
      ? targets.map((current) => current.artifact.format === target.artifact.format ? target : current)
      : [...targets, target]);
    setResult({ kind: "idle" });
  }

  function removeTarget(format: DraftExportArtifact["format"]) {
    if (disabled || busy) return;
    const remaining = targets.filter(({ artifact }) => artifact.format !== format);
    setTargets(remaining);
    setResult({ kind: "idle" });
    (remaining.length ? prepareTargetsButton : addTargetButton).current?.focus();
  }

  async function runDraftAction(
    request: DraftExportRequest | { artifacts: DraftExportRequest[] },
    action: "save" | "prepare" | ProductionReview,
  ) {
    if (disabled || busy) return;
    setSaving(true);
    const production = action === "check" || action === "manifest";
    setResult(production
      ? { kind: "checking", review: action }
      : { kind: action === "prepare" ? "preparing" : "running" });
    const args = { session, view, request };
    let finished = false;
    try {
      if (production) {
        const started = new Channel<string>((job) => {
          if (!finished) setResult({ kind: "checking", review: action, job });
        });
        const previewManifest = action === "manifest";
        const response = await invoke<string>("check_profile_production", { ...args, previewManifest, started });
        setResult(previewManifest
          ? { kind: "manifest", manifest: JSON.parse(response) as ProductionManifest }
          : { kind: "checked", report: JSON.parse(response) as ProductionReport });
      } else if (action === "prepare") {
        const response = await invoke<string>("prepare_release_candidate", args);
        setResult({ kind: "candidate", receipt: JSON.parse(response) as ReleaseCandidate });
      } else {
        const files = await invoke<string[]>("export_profile_draft", args);
        setResult({ kind: "saved", files });
      }
    } catch (failure) {
      if (production && typeof failure === "object" && failure !== null &&
          "code" in failure && failure.code === "production_check_canceled") {
        setResult({ kind: "canceled", review: action });
        return;
      }
      const field = typeof failure === "object" && failure !== null && "field" in failure && typeof failure.field === "string"
        ? failure.field : undefined;
      const fallback = {
        manifest: shellMessage("production-preview-failed"),
        check: shellMessage("production-check-failed"),
        prepare: shellMessage("candidate-prepare-failed"),
        save: shellMessage("draft-save-failed"),
      }[action];
      setResult({ kind: "failed", field, message: errorMessage(failure, fallback) });
    } finally {
      finished = true;
      setSaving(false);
    }
  }

  async function cancelProductionCheck() {
    if (result.kind !== "checking" || !result.job || result.canceling) return;
    const { job, review } = result;
    setResult({ kind: "checking", job, review, canceling: true });
    try {
      await invoke("cancel_profile_production", { job });
    } catch (failure) {
      const fallback = review === "manifest" ? shellMessage("production-cancel-preview-failed")
        : shellMessage("production-cancel-check-failed");
      const cancelError = errorMessage(failure, fallback);
      setResult((current) => current.kind === "checking" && current.job === job
        ? { kind: "checking", job, review, cancelError } : current);
    }
  }

  return <section className="project-details profile-editor" id="draft-export-panel" aria-labelledby="draft-export-title">
    <h2 id="draft-export-title">{shellMessage("draft-export-title")}</h2>
    <QuotePackControls key={view} session={session} view={view} orderSizes={orderSizes}
      disabled={disabled || busy} setSaving={setSaving} />
    {inventory.kind === "loading" && <p role="status">{shellMessage("draft-load-editions")}</p>}
    {inventory.kind === "failed" && <p className="error" role="alert">{inventory.error}</p>}
    {ready && (ready.editions.length > 0 ? <form id="draft-export-form" onSubmit={(event) => {
      event.preventDefault();
      return runCurrentDraftAction(event.currentTarget, "save");
    }}>
      <fieldset className="profile-controls profile-fields" disabled={disabled || busy} aria-busy={busy}>
        <label><span>{shellMessage("draft-export-format")}</span><select name="format" value={settings.format}
          onChange={(event) => changeSettings({ format: event.currentTarget.value })}>
          {Object.entries(draftFormatLabels).map(([format, label]) => <option key={format} value={format}>{label}</option>)}
        </select></label>
        <label><span>{shellMessage("draft-profile-edition")}</span><select name="edition" value={settings.edition} required
          onChange={(event) => changeSettings({ edition: event.currentTarget.value })}>
          <option value="" disabled>{shellMessage("draft-choose-edition")}</option>
          {ready.editions.map(({ path, profile_id, content_version }) => <option key={path} value={path}>
            {shellMessage("draft-edition-choice", {profile: profile_id, version: content_version})}
          </option>)}
        </select></label>
        <label><span>{shellMessage("draft-notch-dimensions")}</span><select name="notch_context" value={settings.notchContext}
          onChange={(event) => changeSettings({ notchContext: event.currentTarget.value })}>
          <option value="">{shellMessage("draft-no-bound-notches")}</option>
          <option value="sample">{shellMessage("draft-notch-sample")}</option>
          <option value="production">{shellMessage("draft-notch-production")}</option>
        </select></label>
        {settings.format === "hpgl" && <label><span>{shellMessage("draft-roll-width")}</span>
          <input name="roll_width" type="text" inputMode="decimal" required placeholder="320" value={settings.rollWidth}
            aria-invalid={rollWidthInvalid || undefined} aria-errormessage={rollWidthInvalid ? "draft-export-error" : undefined}
            onChange={(event) => changeSettings({ rollWidth: event.currentTarget.value })} />
        </label>}
        {settings.format === "pdf" && <label><span>{shellMessage("draft-paper-layout")}</span>
          <select name="paper_layout" value={settings.paperLayout} required
            onChange={(event) => changeSettings({ paperLayout: event.currentTarget.value })}>
            {Array.from(draftPaperLabels, ([layout, label]) => <option key={layout} value={layout}>{label}</option>)}
          </select>
        </label>}
        <label className="draft-export-replace"><input type="checkbox" checked={settings.replace}
          onChange={(event) => setSettings({ ...settings, replace: event.currentTarget.checked })} />
          {shellMessage("draft-export-replace")}
        </label>
        <button type="submit" disabled={!edition}>{shellMessage("draft-save")}</button>
        <button ref={checkButton} type="button" disabled={!edition}
          onClick={(event) => runCurrentDraftAction(event.currentTarget.form, "check")}>{shellMessage("production-check")}</button>
        <button ref={manifestButton} type="button" disabled={!edition}
          onClick={(event) => runCurrentDraftAction(event.currentTarget.form, "manifest")}>{shellMessage("production-preview")}</button>
        <button type="button" disabled={!edition}
          onClick={(event) => runCurrentDraftAction(event.currentTarget.form, "prepare")}>{shellMessage("candidate-prepare")}</button>
        <button ref={addTargetButton} type="button" disabled={!edition} onClick={(event) => addTarget(event.currentTarget.form)}>
          {targets.some(({ artifact }) => artifact.format === settings.format) ? shellMessage("candidate-update") : shellMessage("candidate-add")}
        </button>
      </fieldset>
      {targets.length > 0 && <fieldset className="profile-controls release-targets" aria-label={shellMessage("candidate-targets")} disabled={disabled || busy}>
        <ol>{targets.map(({ profileId, contentVersion, artifact }) => {
          const label = draftFormatLabels[artifact.format];
          const details = [label, shellMessage("draft-edition-choice", {profile: profileId, version: contentVersion})];
          if (artifact.format === "hpgl") {
            const micrometres = BigInt(artifact.rollWidthUm);
            const whole = (micrometres / 1000n).toString();
            const fraction = (micrometres % 1000n).toString().padStart(3, "0").replace(/0+$/, "");
            const width = fraction ? whole + "." + fraction : whole;
            details.push(shellMessage("candidate-usable-width", {width}));
          }
          if (artifact.format === "pdf") details.push(draftPaperLabels.get(artifact.layout) ?? artifact.layout);
          return <li key={artifact.format}>{details.join(" · ")}
            <button type="button" aria-label={shellMessage("candidate-remove-target", {format: label})}
              onClick={() => removeTarget(artifact.format)}>{shellMessage("candidate-remove")}</button>
          </li>;
        })}</ol>
        <button ref={prepareTargetsButton} type="button"
          onClick={() => runDraftAction({ artifacts: targets }, "prepare")}>{shellMessage("candidate-prepare-selected")}</button>
      </fieldset>}
      {checking && <button ref={cancelButton} type="button" disabled={!checkingJob || canceling}
        onClick={cancelProductionCheck}>{previewing ? shellMessage("production-cancel-preview") : shellMessage("production-cancel-check")}</button>}
    </form> : <p role="status">{shellMessage("draft-export-profile-empty")}</p>)}
    {ready && ready.diagnostics.length > 0 && <ul aria-label={shellMessage("profile-editions-diagnostics")}>
      {ready.diagnostics.map(({ path, message }) => <li key={path}>{path} · {message}</li>)}
    </ul>}
    {result.kind === "failed" && <div id="draft-export-error" role="alert">
      <p className="error">{result.message}</p>
      {result.field && !rollWidthInvalid && <EvidenceDetails rows={[[shellMessage("production-field"), result.field]]} />}
    </div>}
    <div role="status">
      {saving && <p>{shellMessage("draft-saving")}</p>}
      {preparing && <p>{shellMessage("candidate-preparing")}</p>}
      {checking && (previewing
        ? <p>{canceling ? shellMessage("production-canceling-preview") : shellMessage("production-previewing")}</p>
        : <p>{canceling ? shellMessage("production-canceling-check") : shellMessage("production-checking")}</p>)}
      {canceledReview && <p>{canceledReview === "manifest" ? shellMessage("production-preview-canceled") : shellMessage("production-check-canceled")}</p>}
      {result.kind === "checked" && <p>{shellMessage("production-checked")}</p>}
      {result.kind === "manifest" && <p>{shellMessage("production-previewed")}</p>}
      {result.kind === "candidate" && <p>{shellMessage("candidate-prepared")}</p>}
      {result.kind === "saved" && <>
        <p>{shellMessage("draft-saved")}</p>
        <ul>{result.files.map((file) => <li key={file}><code>{file}</code></li>)}</ul>
      </>}
    </div>
    {checking && result.cancelError && <p className="error" role="alert">{result.cancelError}</p>}
    {result.kind === "checked" && <ProfileProductionDetails report={result.report} />}
    {result.kind === "manifest" && edition && <ProductionManifestDetails
      manifest={result.manifest} edition={shellMessage("draft-edition-choice", {
        profile: edition.profile_id, version: edition.content_version,
      })} />}
    {result.kind === "candidate" && <section className="profile-review" aria-label={shellMessage("candidate-region")}>
      <EvidenceDetails rows={[
        [shellMessage("candidate-digest"), result.receipt.package_identity.digest],
        [shellMessage("candidate-manifest-path"), result.receipt.manifest_path],
      ]} />
    </section>}
  </section>;
}

function ProfileProductionDetails({ report }: { report: ProductionReport }) {
  const choices: [string, string][] = [];
  for (const [name, parameter] of Object.entries(report.factory_candidate_fields ?? {})) {
    if (parameter.value !== undefined) choices.push([name.replaceAll("_", " "), profileValueLabel(parameter.value)]);
  }
  return <section className="profile-review" aria-label={shellMessage("production-check-region")}>
    {choices.length > 0 && <EvidenceDetails rows={choices} />}
    <ProductionArtifactDigests hashes={report.artifact_hashes} profileDigest={report.profile_content_sha256} />
  </section>;
}

function ProductionArtifactDigests({ hashes, profileDigest }: {
  hashes: ProductionReport["artifact_hashes"];
  profileDigest: string;
}) {
  const files: [string, string][] = Object.entries(hashes).map(([path, file]) =>
    [path, shellMessage("production-artifact-digest", {bytes: file.byte_length, digest: file.sha256})]);
  return <details>
    <summary>{shellMessage("production-artifact-digests")}</summary>
    <EvidenceDetails rows={[[shellMessage("production-profile-digest"), profileDigest], ...files]} />
  </details>;
}

function ProductionManifestDetails({ manifest, edition }: { manifest: ProductionManifest; edition: string }) {
  const completeness = manifest.validation_results.package_completeness;
  return <section className="profile-review" aria-label={shellMessage("production-preview-region")}>
    <EvidenceDetails rows={[
      [shellMessage("production-profile"), edition],
      [shellMessage("production-design-revision"), manifest.design_revision.revision],
      [shellMessage("production-package-completeness"),
        completeness === "pending" ? shellMessage("production-package-pending") : completeness],
    ]} />
    {manifest.unresolved_assumptions.length > 0 && <>
      <h3>{shellMessage("production-dependencies")}</h3>
      <ul>{manifest.unresolved_assumptions.map((dependency) => {
        const { field, owner } = dependency;
        const { state, disposition } = "decision" in dependency ? dependency.decision : dependency;
        const source = owner.kind === "design"
          ? shellMessage("production-design-source", {id: owner.id, revision: owner.revision})
          : shellMessage("production-profile-source", {profile: owner.profile_id, version: owner.content_version});
        const outcome = shellMessage("production-disposition", {disposition});
        return <li key={field}>{[field, state, outcome, source].join(" · ")}</li>;
      })}</ul>
    </>}
    <ProductionArtifactDigests hashes={manifest.artifact_hashes}
      profileDigest={manifest.resolved_profile_versions[0].profile_content_sha256} />
    <details>
      <summary>{shellMessage("production-all-manifest-fields")}</summary>
      <pre className="production-manifest-fields" tabIndex={0}>{JSON.stringify(manifest, null, 2)}</pre>
    </details>
  </section>;
}

function App() {
  const [path, setPath] = useState("");
  const [project, setProject] = useState<Project | null>(null);
  const [state, setState] = useState<OpenState>({ kind: "idle" });
  const [moving, setMoving] = useState(false);
  const [viewError, setViewError] = useState<string | null>(null);
  const [panel, setPanel] = useState<"pieces" | "grading" | "profile" | "export" | null>(null);
  const [selection, setSelection] = useState<PieceSelection | null>(null);
  const [grading, setGrading] = useState<Grading>({ kind: "idle" });
  const [gradedExport, setGradedExport] = useState<ExportState>({ kind: "idle" });
  const [savingProject, setSavingProject] = useState(false);
  const opening = state.kind === "opening";
  const projectBusy = opening || grading.kind === "running" || gradedExport.kind === "running" || savingProject;
  const drawing = project?.drawing;
  const viewportReady = drawing?.status === "ready" && drawing.piece_count > 0;
  const pieces = drawing?.status === "ready" ? drawing.piece_list : [];
  const authored = drawing?.status === "unavailable" ? drawing.authored : undefined;
  const hasAuthoredPieces = Boolean(authored?.pieces.length);
  const showingPieces = panel === "pieces" && (viewportReady || hasAuthoredPieces);
  const showingGrading = panel === "grading" && viewportReady;
  const showingProfile = panel === "profile" && project !== null;
  const sampleSize = pieces[0]?.size;
  const orderSizes = drawing?.status === "ready" && !drawing.size_set_notice
    ? drawing.size_set?.sizes ?? (sampleSize?.trim() ? [sampleSize] : [])
    : [];
  const draftExportView = viewportReady && drawing?.status === "ready" && project?.session
    ? { session: project.session, view: drawing.view, orderSizes } : null;
  const showingDraftExport = panel === "export" && draftExportView !== null;
  const showingPanel = showingPieces || showingGrading || showingProfile || showingDraftExport;
  const currentPiece = drawing?.status === "ready" && selection?.view === drawing.view
    ? pieces.find(({ name }) => name === selection.piece) : undefined;
  const cut = currentPiece?.cut_instructions;
  const cutNotice = drawing?.status === "ready" ? drawing.cut_plan_notice : null;
  const material = currentPiece?.material_assignment;
  const materialNotice = drawing?.status === "ready" ? drawing.material_notice : null;
  const sizeSet = drawing?.status === "ready" ? drawing.size_set : null;
  const sizeSetNotice = drawing?.status === "ready" ? drawing.size_set_notice : null;

  useEffect(() => {
    let active = true;
    invoke("set_panel_open", { open: showingPanel }).catch((error: unknown) => {
      if (active) setViewError(errorMessage(error, shellMessage("viewport-panel-resize-failed")));
    });
    return () => { active = false; };
  }, [showingPanel]);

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
      setGrading({ kind: "idle" });
      setGradedExport({ kind: "idle" });
      if (next.drawing?.status !== "ready" || next.drawing.piece_list.length === 0) {
        const hasSavedPieces = next.drawing?.status === "unavailable" && Boolean(next.drawing.authored?.pieces.length);
        setPanel((current) => current === "profile" || (current === "pieces" && hasSavedPieces) ? current : null);
      }
      setState({ kind: "idle" });
    } catch (error) {
      setState({ kind: "failed", message: errorMessage(error, shellMessage("project-open-failed")) });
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
    return changeView(() => invoke("navigate_viewport", { action }), shellMessage("viewport-movement-failed"));
  }

  function selectPiece(piece: string) {
    if (drawing?.status !== "ready") return;
    const { view } = drawing;
    return changeView(() => invoke("select_viewport_piece", { view, piece }), shellMessage("piece-select-failed"));
  }

  async function gradeSizes(command: "regenerate_sizes" | "grade_by_rules" | "check_extreme_sizes", message: string) {
    if (projectBusy || moving || !sizeSet || drawing?.status !== "ready") return;
    setGrading({ kind: "running", message });
    try {
      const report = await invoke<string>(command, { view: drawing.view });
      setGrading({ kind: "ready", report: JSON.parse(report) as GradingReport });
    } catch (error) {
      setGrading({ kind: "failed", message: errorMessage(error, shellMessage("grade-failed")) });
    }
  }

  async function saveGradedExport(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (projectBusy || moving || !sizeSet || drawing?.status !== "ready") return;
    const mode = new FormData(event.currentTarget).get("mode");
    if (typeof mode !== "string") return;
    setGradedExport({ kind: "running" });
    try {
      const files = await invoke<string[]>("export_graded", { view: drawing.view, mode });
      setGradedExport({ kind: "saved", files });
    } catch (error) {
      setGradedExport({ kind: "failed", message: errorMessage(error, shellMessage("grade-export-save-failed")) });
    }
  }

  const pieceListButton = <button type="button" aria-controls="draft-piece-list" aria-expanded={showingPieces}
    disabled={projectBusy} onClick={() => setPanel(showingPieces ? null : "pieces")}>{shellMessage("piece-list")}</button>;

  return (
    <>
      <header className="bar">
        <span>StitchCAD</span>
        {drawing?.status === "ready" && (
          <fieldset className="view-controls" aria-label={shellMessage("viewport-controls")} aria-busy={moving}
            disabled={!viewportReady || projectBusy}>
            <button type="button" aria-label={shellMessage("viewport-zoom-out")} onClick={() => navigate("zoom_out")}>−</button>
            <button type="button" aria-label={shellMessage("viewport-zoom-in")} onClick={() => navigate("zoom_in")}>+</button>
            <button type="button" onClick={() => navigate("fit")}>{shellMessage("viewport-fit")}</button>
            {viewportReady && <>
              {pieceListButton}
              <button type="button" aria-controls="grading-panel" aria-expanded={showingGrading}
                onClick={() => setPanel(showingGrading ? null : "grading")}>{shellMessage("grade-heading")}</button>
              {draftExportView && <button type="button" aria-controls="draft-export-panel" aria-expanded={showingDraftExport}
                onClick={() => setPanel(showingDraftExport ? null : "export")}>{shellMessage("draft-open-export")}</button>}
            </>}
          </fieldset>
        )}
        {hasAuthoredPieces && pieceListButton}
        {project && <button type="button" aria-controls="profile-editor" aria-expanded={showingProfile}
          disabled={projectBusy || moving} onClick={() => setPanel(showingProfile ? null : "profile")}>
          {shellMessage("profile-heading")}
        </button>}
      </header>
      <main>
        <section aria-labelledby="open-title">
          <h1 id="open-title">{shellMessage("project-open-title")}</h1>
          <form onSubmit={openProject} aria-busy={opening}>
            <label htmlFor="project-path">{shellMessage("project-folder-label")}</label>
            <div className="open-row">
              <input id="project-path" name="path" value={path}
                onChange={(event) => setPath(event.currentTarget.value)}
                placeholder="target/projects/skirt" aria-describedby="path-hint"
                autoComplete="off" spellCheck={false} required disabled={projectBusy} />
              <button type="submit" disabled={projectBusy || moving || !path.trim()}>{shellMessage("project-open-button")}</button>
            </div>
            <p className="hint" id="path-hint">{shellMessage("project-path-hint")}</p>
          </form>
          {state.kind === "failed" && <p className="error" role="alert">{state.message}</p>}
        </section>
        <div className="project-panel">
          {project && <ProfileEditor key={project.session ?? project.path} session={project.session}
            shown={showingProfile} disabled={projectBusy || moving} saving={savingProject && showingProfile} setSaving={setSavingProject} />}
          {showingDraftExport && draftExportView && <ProfileDraftExport key={draftExportView.session}
            {...draftExportView} disabled={projectBusy || moving} setSaving={setSavingProject} />}
          {project && authored && hasAuthoredPieces && (
            <section className="project-details piece-list" id="draft-piece-list"
              aria-labelledby="piece-list-title" hidden={!showingPieces} tabIndex={0}>
              <table>
                <caption id="piece-list-title">
                  {shellMessage("piece-authored-heading")} <span>{shellMessage("project-revision-caption", {
                    path: project.path, revision: project.revision,
                  })}</span>
                </caption>
                <thead>
                  <tr>
                    <th scope="col">{shellMessage("piece-name")}</th>
                    <th scope="col">{shellMessage("piece-size")}</th>
                    <th scope="col">{shellMessage("piece-mirror-source")}</th>
                    <th scope="col">{shellMessage("piece-cut-quantity")}</th>
                  </tr>
                </thead>
                <tbody>
                  {authored.pieces.map((piece) => <tr key={piece.name}>
                    <th scope="row">{piece.name}</th>
                    <td>{authored.size}</td>
                    <td>{piece.mirror_of}</td>
                    <td>{piece.quantity}<CutCopyList copies={piece.cut_copies} /></td>
                  </tr>)}
                </tbody>
              </table>
            </section>
          )}
          {project && pieces.length > 0 && (
            <section className="project-details piece-list" id="draft-piece-list" aria-labelledby="piece-list-title"
              hidden={!showingPieces} tabIndex={0}>
              <table>
                <caption id="piece-list-title">
                  {shellMessage("piece-heading")} <span>{shellMessage("project-revision-caption", {
                    path: project.path, revision: project.revision,
                  })}</span>
                </caption>
                <thead>
                  <tr>
                    <th scope="col">{shellMessage("piece-name")}</th>
                    <th scope="col">{shellMessage("piece-size")}</th>
                    <th scope="col">{shellMessage("piece-cut-quantity")}</th>
                  </tr>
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
                <dt>{shellMessage("piece-layer")}</dt>
                <dd>{currentPiece?.layer_index ?? shellMessage("piece-layer-open")}</dd>
              </dl>
              <section className="piece-label-preview" id="piece-label-preview"
                aria-labelledby="piece-label-title" hidden={!currentPiece}>
                <h2 id="piece-label-title">{shellMessage("piece-draft-labels")}</h2>
                {currentPiece && (currentPiece.labels.length > 0 ? (
                  <ul>{currentPiece.labels.map((text, index) => <li key={index}>{text}</li>)}</ul>
                ) : <p>{shellMessage("piece-labels-empty")}</p>)}
              </section>
              <section className="piece-cut-preview" id="piece-cut-preview"
                aria-labelledby="piece-cut-title" hidden={!currentPiece}>
                <h2 id="piece-cut-title">{shellMessage("piece-cut-instructions")}</h2>
                {cut?.state === "known" ? (
                  <dl>{cutInstructionFields(cut).map(([label, value]) => (
                    <div key={label}><dt>{label}</dt><dd>{value}</dd></div>
                  ))}</dl>
                ) : <p>{cutNotice ?? shellMessage("piece-cut-undeclared")}</p>}
                {currentPiece?.cut_copies?.length ? (
                  <>
                    <h3>{shellMessage("piece-cut-copies")}</h3>
                    <CutCopyList copies={currentPiece.cut_copies} />
                  </>
                ) : null}
              </section>
              <section className="piece-material-preview" id="piece-material-preview"
                aria-labelledby="piece-material-title" hidden={!currentPiece}>
                <h2 id="piece-material-title">{shellMessage("piece-material-assignment")}</h2>
                {material?.state === "known" ? (
                  <dl>
                    <div><dt>{shellMessage("piece-material")}</dt><dd>{material.name}</dd></div>
                    <div><dt>{shellMessage("piece-material-revision")}</dt><dd>{material.revision}</dd></div>
                    <div><dt>{shellMessage("piece-material-source")}</dt><dd>{material.source}</dd></div>
                  </dl>
                ) : <p>{materialNotice ?? material?.reason ?? shellMessage("piece-material-unassigned")}</p>}
              </section>
            </section>
          )}
          {project && viewportReady && (
            <section className="project-details grading-panel" id="grading-panel" aria-labelledby="grading-title"
              hidden={!showingGrading} tabIndex={0}>
              <h2 id="grading-title">
                {shellMessage("grade-heading")} <span>{shellMessage("project-revision-caption", {
                  path: project.path, revision: project.revision,
                })}</span>
              </h2>
              {sizeSet ? <>
                <dl><dt>{shellMessage("grade-base-size")}</dt><dd>{sizeSet.sample}</dd></dl>
                <ol aria-label={shellMessage("grade-size-order")} role="list">
                  {sizeSet.sizes.map((size) => <li key={size}>{size}</li>)}
                </ol>
                <div className="grading-actions">
                  <button className="regenerate-sizes" type="button" disabled={projectBusy || moving}
                    onClick={() => gradeSizes("regenerate_sizes", shellMessage("grade-regenerating"))}>
                    {shellMessage("grade-regenerate")}
                  </button>
                  <button className="grade-with-rules" type="button" disabled={projectBusy || moving}
                    onClick={() => gradeSizes("grade_by_rules", shellMessage("grade-rebuilding"))}>
                    {shellMessage("grade-with-rules")}
                  </button>
                  <button className="check-extreme-sizes" type="button" disabled={projectBusy || moving}
                    onClick={() => gradeSizes("check_extreme_sizes", shellMessage("grade-checking-extremes"))}>
                    {shellMessage("grade-check-extremes")}
                  </button>
                </div>
                <form id="graded-export-form" onSubmit={saveGradedExport}>
                  <fieldset className="graded-export-controls" disabled={projectBusy || moving}
                    aria-busy={gradedExport.kind === "running"}>
                    <label htmlFor="graded-export-mode">{shellMessage("grade-export-mode")}</label>
                    <select id="graded-export-mode" name="mode" onChange={() => setGradedExport({ kind: "idle" })}>
                      <option value="base_plus_rules">{shellMessage("grade-mode-named")}</option>
                      <option value="embedded_rules">{shellMessage("grade-mode-numbered")}</option>
                      <option value="all_contours">{shellMessage("grade-mode-all")}</option>
                    </select>
                    <button type="submit">{shellMessage("grade-export-save")}</button>
                  </fieldset>
                </form>
                <div role="status" className="graded-export-status">
                  {gradedExport.kind === "running" && <p>{shellMessage("grade-export-saving")}</p>}
                  {gradedExport.kind === "failed" && <p className="error">{gradedExport.message}</p>}
                  {gradedExport.kind === "saved" && <>
                    <p>{shellMessage("grade-export-saved", {count: String(gradedExport.files.length)})}</p>
                    <ul>{gradedExport.files.map((file) => <li key={file}><code>{file}</code></li>)}</ul>
                  </>}
                </div>
                <div role="status" className="regeneration-status">
                  {grading.kind === "running" && <p>{grading.message}</p>}
                  {grading.kind === "failed" && <p className="error">{grading.message}</p>}
                </div>
                {grading.kind === "ready" && <GradingResults report={grading.report} />}
              </> : <p>{sizeSetNotice ?? shellMessage("grade-no-size-set")}</p>}
            </section>
          )}
          <div className="status" role="status">
            {opening && <p>{shellMessage("project-opening")}</p>}
            {project && !showingPanel && (
              <dl className="project">
                <dt>{shellMessage("project-name")}</dt><dd>{project.path}</dd>
                <dt>{shellMessage("project-revision")}</dt><dd>{project.revision}</dd>
                {drawing?.status === "ready" && <>
                  <dt>{shellMessage("project-pieces")}</dt><dd>{drawing.piece_count}</dd>
                </>}
              </dl>
            )}
            {drawing?.status === "ready" && !showingPanel && (
              <ul className="legend" aria-label={shellMessage("viewport-line-legend")}>
                <li>{shellMessage("viewport-line-cut")}</li>
                <li>{shellMessage("viewport-line-sew")}</li>
                <li>{shellMessage("viewport-line-notch")}</li>
              </ul>
            )}
            {viewError && <p className="error">{viewError}</p>}
            {drawing?.status === "unavailable" && (
              <p className="error">{shellMessage("project-drawing-unavailable", {diagnostic: drawing.message})}</p>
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
