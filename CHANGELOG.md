# CHANGELOG.md

Newest first:completed slices and focused validation. Whole earlier journals/navigation remain
retained under stable logical paths through the public reader.

| Sealed index | Retrieval |
| --- | --- |
| [Complete ledger and index through part307](docs/history/stitchcad-devnotes-part954.md) | `bash scripts/history_archive.sh read docs/history/stitchcad-devnotes-part954.md` |

## STITCHCAD-G1-1135 — seal named R12 DXF package candidates

Preparation saves a digest-bound named DXF and companion when the full cut
contours, including allowances, are on the CUT layer. It refuses sew-on-CUT
and downstream allowance plans for this package scope.

## STITCHCAD-G1-1134 — refuse case-colliding DXF block names

Single-size and graded DXF writers keep unique spellings and reject two block
names that differ only by ASCII case (D454).

## STITCHCAD-G1-1133 — seal the first complete PDF release candidate

`prepare_release` stages a digest-bound manifest, PDF and companion for a flat
construction after matching two production renders. Save persists the candidate
atomically. Incomplete construction and conflicting files are refused.

## STITCHCAD-G1-1132 — identify the owners of open release dependencies

Each open source points to the exact design revision or the saved profile
edition and content digest responsible for the field (D453).

## STITCHCAD-G1-1131 — carry revisioned ease into release review

The preview validates body inputs, evaluated garment dimensions and declared
compression. It records an explicit empty ease set and lists an omitted set
among the production blockers (D452).

## STITCHCAD-G1-1130 — bind the hook and bar to the drawn waistband

Release review checks separate attachment points and directions and matches one
set to a single-copy placement. The reference skirt's walk documentation now
describes the working command (D451).

## STITCHCAD-G1-1129 — locate a centred zipper on both sides of its sewing span

Release review checks the evaluated zipper length against two actual straight
sew lines and records one hardware unit for a single-copy placement.

## STITCHCAD-G1-1128 — validate release notion counts against placed buttons

The native preview binds button counts to actual placements, preserves explicit
empty inventories and keeps ambiguous repeated-copy counts open.

## STITCHCAD-G1-1127 — account for release pieces through walked seams and fused attachments

The manifest preview records actual seam walks and declared fused attachments.
The fixture judge and native preview refuse an unregistered attachment method (D450).

## STITCHCAD-G1-1126 — bind cut instructions to the current release drawing

The manifest preview records each piece's cutting side, quantity, pairing, fold and
label data. It refuses to transfer an edited-away fold to a replacement edge.

## STITCHCAD-G1-1125 — bind authored material references to release piece assignments

The native draft retains material references with their source and revision. The
manifest reports the assignments and preserves unresolved pieces.

## STITCHCAD-G1-1124 — bind declared size sets to the release manifest preview

The preview validates a size declaration and its overrides, records the source revision
and identifies the size carried by the checked file pair.
The release diagnostic inventory now includes all native preflight refusals (D449).

## STITCHCAD-G1-1123 — preview the nine release manifest fields from checked sources

Native preview binds a current design, saved profile decisions and exact output hashes.
It exposes missing construction declarations and retains a pending completeness check.
Drafting refuses repeated piece names before editing the design (D447).
The command and MCP references now describe draft edits and list both release tools (D446, D448).

## STITCHCAD-G1-1122 — bind production preflight to exact artifact and companion bytes

The preflight reports both member paths, SHA-256 digests and byte lengths from the
in-memory writer output and canonical companion.

## STITCHCAD-G1-1121 — check saved PDF production inputs and true-scale layout

Native PDF preflight checks the used units, allowance, material and production notches
on the requested paper layout. The record identifies the saved pin and unapproved state.

## STITCHCAD-G1-1120 — check saved HPGL production inputs and refuse orphaned references

Native HPGL preflight checks the used pens, production notch roles, profile limits and
usable roll width. Native production checks now refuse drawings with orphaned references (D445).

## STITCHCAD-G1-1119 — check saved named DXF production inputs through native commands

Native preflight checks the current candidate's geometry and production policy against a saved pin.
It returns an unapproved record and the profile content digest.

## STITCHCAD-G1-1118 — check used named DXF fields under production policy

The named DXF library checks used format, allowance, material and notch declarations under
production policy. Its returned record identifies the production stage and unapproved state.

## STITCHCAD-G1-1117 — prepare bound notches in pinned HPGL drafts

Pinned HPGL uses the requested notch dimensions and selects pens for the strokes it emits.
The companion records each used role and identifies permitted omissions.

## STITCHCAD-G1-1116 — project prepared bound notches in the plotter writer

The plotter writer accepts prepared bound marks alongside authored strokes. It checks each V's
mouth at plotter resolution and uses the notch pen only when a mark will be drawn.

## STITCHCAD-G1-1115 — compose job layers for bound DXF notch roles

Named DXF applies job layers to the logical roles it uses. The companion retains the
effective declaration and its source. Production dimensions skip an unused sample layer.

## STITCHCAD-G1-1114 — prepare bound cut notches in named DXF drafts

Named DXF draws bound sample or production geometry alongside authored notches. The draft
keeps resolved marks when a bound observation remains open and records the omitted mark.

## STITCHCAD-G1-1113 — prepare bound cut notches in Factory Profile PDF previews

Pinned PDF previews use the requested sample or production dimensions and record each
used role. A permitted open value omits the stroke and adds a page notice. D443 limits
binding lookup to the declarations the requested geometry actually uses.

## STITCHCAD-G1-1112 — draft named cut notches with logical profile bindings

Named single and double marks can store logical profile bindings. Their anchors and directions
survive mirroring, save, and reopen. Bound marks require a cut edge and profile-owned depth.

## STITCHCAD-G1-1111 — retain logical notch bindings in canonical drawings

Canonical drawings preserve the notch's identities, anchor and direction. Physical writers
refuse to draw an unprepared logical mark. The existing physical mark records stay byte-stable.

## STITCHCAD-G1-1110 — prepare physical notch settings from logical fields

The checked scope prepares exact drawn slit and V dimensions. It retains each field's
provenance and reports open omissions, blocking observations and unsupported encodings.

## STITCHCAD-G1-1109 — scope uncertainty to the active logical notch fields

The artifact policy uses the requested sample or production dimensions, reads width
for a V, and qualifies an open observation according to the stage.

## STITCHCAD-G1-1108 — check logical notch roles in the selected edition

The profile verifies the declarations behind shared style and encoding plus the requested
sample or production dimensions. Each declaration keeps its state and evidence.

## STITCHCAD-G1-1107 — persist logical bindings in Factory Profile editions

A saved profile edition can map a design's logical identity to one of its declared
parameters. The private map participates in versioning and stays out of public packets.

## STITCHCAD-G1-1106 — keep PDF piece captions clear of outlines

The PDF writer checks the caption's clearance beside the grainline. Narrow pieces
get reserved caption space above the outline. The reference skirt still fits A0.

## STITCHCAD-G1-1105 — apply material compensation to PDF previews

Pinned previews apply signed X/Y shrinkage to the pattern and retain the physical scale square.
The footer and companion identify assumed or open material.

## STITCHCAD-G1-1104 — apply notch geometry to PDF previews

Pinned previews draw selected slit and V dimensions at true scale. Open notch geometry
keeps the outline and records the omitted marks unless the observation blocks the preview.

## STITCHCAD-G1-1103 — describe StitchCAD in GitHub About

GitHub About describes parametric drafting, grading, export and versioned Factory Profiles.
The book introduction identifies the runnable headless tools.

## STITCHCAD-G1-1102 — review selected allowance contours in PDF

Pinned previews draw the authored cut outline, a net outline for downstream allowance,
or the sew drawing with the open cut contour flagged. The companion records omissions.

## STITCHCAD-G1-1101 — use pinned drawing units in PDF previews

Factory Profile previews show the selected units and the qualifications on each sheet.
The square keeps its 100 mm sides. Open drawing units refuse the PDF and companion.

## STITCHCAD-G1-1100 — authorize exact public packets for reviewer handoff

The contributor's verified signature allows a reviewer to receive the exact preview.
Publication still needs independent expert and maintainer signatures. Native tests
exercise both steps and check private diagnostic redaction. G4-07 is met.

## STITCHCAD-G1-1099 — verify detached Factory Profile approval signatures

The native reviewer emits the canonical public packet after checking contributor consent
and distinct expert and maintainer signatures against operator-trusted keys.

## STITCHCAD-G1-1098 — prepare native Factory Profile review statements

The command line emits the contributor, domain expert or maintainer statement for a
verified public digest. Each role receives the exact unsigned bytes it needs.

## STITCHCAD-G1-1097 — bind independent contribution decisions to the packet

The public profile library checks contributor consent plus domain and maintainer approvals
over the exact packet digest. A trusted host supplies the authenticated decisions.

## STITCHCAD-G1-1096 — verify detached public Factory Profile packets

The standalone reviewer checks the public schema, canonical form and exact digest.
A valid packet is readable without opening its private project.

## STITCHCAD-G1-1095 — redact private profile admission diagnostics

Profile and ledger refusals keep schema locations and correction guidance. They omit
rejected text, private identifiers and evidence paths (D439).

## STITCHCAD-G1-1094 — prepare an exact Factory Profile review packet

The preparation command stages the digest-confirmed public payload at a local review path.
Saving writes the canonical payload. Requests for another digest or a conflicting file refuse.

## STITCHCAD-G1-1093 — preview sanitized public Factory Profile data

Replay and native MCP preview an exact saved profile edition's registered targets and known
public interchange settings. The digest covers the canonical payload. Preview stages no output.

## STITCHCAD-G1-1092 — check the contour selected for named DXF export

Named DXF checks width and knife radius on the allowance-bearing or net contour selected for the
draft. An open-allowance review keeps the sew lines without applying cutting limits (D438).

## STITCHCAD-G1-1091 — show used pen and scalar qualifications on HPGL drafts

Plots show preferred pens, assumed scalar values and candidate preferences. The record keeps
the used values and the original scalar preference when the solver selects a different value.

## STITCHCAD-G1-1090 — plot physical slit and V dimensions from the saved profile

HPGL plots the saved depth and explicit V width along the authored notch direction. These dimensions
apply after material compensation. A V mouth that collapses at plotter resolution refuses the file.

## STITCHCAD-G1-1089 — qualify omitted notch strokes on HPGL drafts

An open notch geometry can omit the strokes while retaining the cut contour and independent drills.
The plot labels the omission and the companion lists the affected pieces and observation request.

## STITCHCAD-G1-1088 — select the plotted contour from the saved allowance policy

HPGL plots the allowance-bearing or net contour according to the resolved profile. Width and knife
limits follow that contour. A downstream plot labels its mode and omits the original cut notches.

## STITCHCAD-G1-1087 — plot review paths while seam allowance is open

When drafting is permitted, HPGL keeps sew lines, labels and independent drills. The plot qualifies
the omitted cut contours, and its record names the unresolved allowance and omitted cut notches.

## STITCHCAD-G1-1086 — apply saved material compensation to HPGL drafts

Width and knife checks use compensated geometry. An open material value can plot an uncompensated
draft with a visible notice when its policy permits, and the companion retains its resolution path.

## STITCHCAD-G1-1085 — check material width and knife bends before plotting

Pinned HPGL drafts check width across the grain and retain the source bend check. The plot's
companion records the scalar settings that passed, including a wider choice selected after a retry.

## STITCHCAD-G1-1084 — export HPGL drafts with saved Factory Profile pens

The shared export command checks the exact profile pin and uses only the required pen roles.
Assumed pens appear on the plot and in its record. API replacement protects both output paths.

## STITCHCAD-G1-1083 — print size, quantity and draft status on HPGL labels

The draw pen plots piece labels and preserves authored label anchors. The layout reserves text
space and refuses unsupported label characters. An assumed pen map is visible on each piece.

## STITCHCAD-G1-1082 — plot HPGL drawing marks by pen

The path writer plots grain and internal lines, directional notch strokes and drill crosses
before the cut contours. Its record includes the pen roles used and each mark representation.

## STITCHCAD-G1-1081 — lay out HPGL cut and sew boundaries across a roll

The boundary writer places one copy of each piece with a 5 mm gap, wraps to the next
row at the declared width and keeps both pen roles at the original scale.

## STITCHCAD-G1-1080 — write a fixed-scale HPGL outline

A plotter outline keeps a one-inch side at 1,016 units. Its record carries the pen,
frame, translation and quantization. The writer refuses a crossing or collapsed contour.

## STITCHCAD-G1-1079 — add the guided Factory Profile interview

`stitchcad profile` collects receiver settings, shows a plain-language review and saves a
versioned profile through the shared commands. Unknown answers stay open. Known answers
generate typed named-DXF rules with explanations.

## STITCHCAD-G1-1078 — preserve saved design identities when opening projects

The API reads the saved design identity and keeps it in its recording. The recorded
session reopens the same saved design and refuses a different one.

## STITCHCAD-G1-1077 — refuse saves from stale project sessions

The session preserves the newer project when another session saves a different state first.
Reopening refreshes the session for a new edit.

## STITCHCAD-G1-1076 — stage validated Factory Profile versions through the shared command

The replay and API command validate claims, preserve earlier editions and return the new path.
A normal project save writes the staged edition inside the project.

## STITCHCAD-G1-1075 — compose notch geometry for the candidates that emit cut marks

The named draft applies sourced notch settings after selecting the allowance. Candidates
that omit the marks keep their other layer decisions. The named composition exit clause is met.

## STITCHCAD-G1-1074 — apply composed material shrinkage in named DXF drafts

The export uses the selected X/Y pair when the drawing has pieces. The companion retains
its source, and an open factory observation still yields an uncompensated drawing.

## STITCHCAD-G1-1073 — compose cut settings and rule inputs for the requested draft

Named DXF layers now cover allowance, cutting limits and fields read by applicable
conditions. A layer used only by another target leaves the draft independent of it.

## STITCHCAD-G1-1072 — keep rule symbols valid when a profile layer excludes them

The solver distinguishes a registered symbol excluded from the candidate domain from an
unregistered symbol. Composed drafts evaluate the original rules against the narrowed domain.

## STITCHCAD-G1-1071 — enforce Boolean profile domains during export retries

The solver keeps the allowed Boolean values and their order. A restricted cut/sew mapping
stays restricted through retries and an open observation stays open.

## STITCHCAD-G1-1070 — apply pinned profile format layers in named DXF export

The export accepts hard restrictions, preferences and defaults for its three mandatory
format fields. The saved companion records the sources and keeps the original profile intact.

## STITCHCAD-G1-1069 — compose profile field layers with source provenance

The field composer retains the effective declaration, source order and hard limits. It
reports conflicts and keeps factory observations open while narrowing their domains.

## STITCHCAD-G1-1068 — check compensated knife bends in named DXF session exports

The session checks source bends after shrinkage compensation. For unequal axis factors it
accepts a sufficient lower bound and reports when the selected knife radius remains unresolved.

## STITCHCAD-G1-1067 — compensate named DXF drafts for recorded material shrinkage

The export uses each signed percentage to compensate coordinates. It checks the scaled
boundaries, flattening and cutting width before staging the files.

## STITCHCAD-G1-1066 — enforce the material uncertainty policy in named DXF drafts

Open shrinkage badges the uncompensated drawing and records the observation needed. A
profile's explicit draft block refuses both files.

## STITCHCAD-G1-1065 — render named V notches from an explicit profile width

Named drafts draw a V using the recorded width and depth. Older profiles retain their bytes and
the draft asks for a width when a V has only the legacy sample value.

## STITCHCAD-G1-1064 — apply Factory Profile slit depth in named DXF drafts

Each slit keeps its authored anchor and direction and uses the selected profile depth. A field-linked
refusal identifies unavailable geometry. This closes D429.

## STITCHCAD-G1-1063 — apply selected seam allowance ownership in named drafts

A receiver generating allowances gets the sew boundary on its cut layer. The record carries
the selected ownership, assumptions and overridden preferences. This closes D428.

## STITCHCAD-G1-1062 — apply unresolved allowance policy in named DXF drafts

Open ownership leaves the sew boundary in its selected layer and records the missing cut and
dependent notch strokes. Explicit blocks prevent both draft files.

## STITCHCAD-G1-1061 — apply unresolved notch policy in named DXF drafts

When unresolved profile geometry affects a drawing, the draft omits the notch strokes and records
the affected pieces. An explicit block prevents both files. Drill output remains available.

## STITCHCAD-G1-1060 — export a named Factory Profile draft from a session

The session loads the pinned profile, checks scoped candidates and stages the DXF with its record.
Both output paths are checked before staging. Save and reopen preserve the chosen settings.

## STITCHCAD-G1-1059 — scope profile candidate solving per artifact

Candidates use the requested fields and the fields read by applicable conditions. Irrelevant
facts stay outside retries, and explanation-only references use the profile's authored state.

## STITCHCAD-G1-1058 — enforce named DXF draft format settings

The named writer uses selected millimetre, R12 and cut/sew settings and displays draft notices.
Its record retains each format field's policy and provenance. The book now describes its six layers.

## STITCHCAD-G1-1057 — evaluate bound DXF format decisions

Open units, dialect and boundary mapping have field-specific resolution paths. Assumptions
and preferences carry their provenance requirements, and plotter pens stay outside the decision.

## STITCHCAD-G1-1056 — bind DXF requests to typed profile declarations

DXF binding checks the exact profile pin and target, then finds the declared unit, dialect
and cut/sew mapping. Open values retain their resolution paths.

## STITCHCAD-G1-1055 — evaluate each requested artifact's dependency closure

The policy walker visits only the fields needed by the requested artifact. It keeps derived
dispositions and reports cycles or missing inputs within that closure.

## STITCHCAD-G1-1054 — implement artifact uncertainty dispositions

The release matrix assigns a disposition for each unknown and artifact stage. Derived values
inherit the strictest input decision and retain preference provenance.

## STITCHCAD-G1-1053 — validate Factory Profile evidence citations

Citations are checked against saved claims and must match the profile field, value and receiver.
Historical observations retain the content version they were recorded against.

## STITCHCAD-G1-1052 — preserve Factory Profile evidence history

The project ledger retains observations, supersession links and withdrawals. The badge for an
exact claim derives from the active records, and staging rejects changed history.

## STITCHCAD-G1-1051 — record exact Factory Profile observations

Each observation records one typed parameter value, receiver version, import settings, artifact
digests, procedure, observer, date and result. Canonical serialization preserves the scope.

## STITCHCAD-G1-1050 — check cubic knife radius before flattening

Factory Profile preparation checks the interior radius of source cubics and keeps shallow
corners on line-only pieces. Allowance adjusts the radius of a surviving bend.

## STITCHCAD-G1-1049 — prepare checked Factory Profile drafts in a session

The session runner checks actual recipe output for each candidate and retains the drawing that
passes. A rejected width carries the profile field and the affected piece.

## STITCHCAD-G1-1048 — retain circular knife radius through offsetting

Factory Profile checks distinguish a coarsely sampled arc from straight corners with identical
vertices. The allowance adjusts the retained circular radius.

## STITCHCAD-G1-1047 — check the sampled knife radius of profile candidates

Profiles can declare an exact minimum knife radius. Candidate and grading checks share the
sampled bend measurement, and a narrow radius rejection names the piece and profile field.

## STITCHCAD-G1-1046 — check candidate curve joins and cut intersections

Factory Profile candidates can report a disconnected source curve or an intersecting cut
boundary with the implicated fields. The offset loop remover shares the intersection predicate.

## STITCHCAD-G1-1045 — check candidate cutting width across the grain

Factory Profile candidates can reject pieces wider than the selected cutting width. The check
uses the allowed cut boundary dimensions, including seam allowances, and names the profile field.

## STITCHCAD-G1-1044 — watch the constraint propagation failure control

The independent enumeration campaign caught false feasibility from a weakened propagation
predicate in an isolated kernel build. Hosted CI now runs that control alongside its Z3 job.

## STITCHCAD-G1-1043 — retry Factory Profile candidates within one work budget

The candidate runner can continue after a geometry rejection. It keeps the original discrete
result, field-linked rejections, and explicit stopping reasons.

## STITCHCAD-G1-1042 — solve applicable Factory Profile constraints

The profile solver uses recorded scalar domains, evidence and artifact scope. It retains all four
kernel outcomes, reports conflicts by rule and profile field, and leaves unknown facts open.

## STITCHCAD-G1-1041 — render Factory Profile rule explanations

Rule templates display factory field labels and current values. Unknown facts and unselected
choices stay unresolved in the rendered sentence.

## STITCHCAD-G1-1040 — persist typed Factory Profile rules

Factory Profile files now read and write versioned kernel rules. Validation resolves declared
fields and checks scope, operands, units and templates. The legacy example retains its canonical
digest and is derived from the roadmap in the tests.

## STITCHCAD-G1-1039 — assign deterministic handles to numbered DXF records

Numbered grading modes emit R13 handles and the next available handle. Local tests validate
the handles and the existing export bytes. The oracle regenerates the notch and numbered examples
for each run. Its post-fix ezdxf audit is pending.

## STITCHCAD-G1-1038 — enforce the generated-artifact policy in the Git index

The Knowledge Map now renders on demand. The hook and CI reject forced additions to ignored
paths. The remaining legacy artifacts are frozen at their existing bytes while owned migrations proceed.

## STITCHCAD-G1-1037 — complete guarded daily artifact cleanup

The frozen cleanup plan removed three output trees and misplaced logs. Its residue check passed
and byte-verified copies of the logs remain under the protected local history directory.

## STITCHCAD-G1-1032 — the dev shell's check fails on the hosted Linux runner,and the gauge now shows why a check failed

G2-02 had passed on this Mac only. On Linux two of its checks fail. A failing check's last lines now reach the gauge's output,so the next run says which. The book says the check has passed on macOS only.

## STITCHCAD-G1-1031 — the first hosted run:Z3 agrees with the kernel,ezdxf finds a real defect,and Windows needed long paths

Z3 agreed on every seed. ezdxf read every entity where our files say,and repaired the numbered files' missing handles:D416,open. Windows could not check out paths of 241 characters,and now enables long paths.

## STITCHCAD-G1-1030 — the publication contract pins 1029's changes,and the CI-environment suite is green

That contract accepts a change only against an immutable commit,so it now names c12defe5. Two frozen cargo commands name each run's own build directory. Part1096 retains 11 older closed leaves of the runtime-proof file.

## STITCHCAD-G1-1029 — the full pre-push gate is green again,after nine defects 47 commits left unseen

A fault harness built a copy of the workspace into the shared build,the D400 cause left in place. Six censuses,inventories and frozen lists had drifted,because they ran only before a push. Seven chapter censuses now run at every commit.
Part1095 retains 26 closed spine leaves whole,because the task files had 420 bytes left.

## STITCHCAD-G1-1028 — the director's three open decisions are decided,and a DXF library nobody here wrote joins the hosted run

No book is bought:the reference blocks take FreeSewing,MIT. Nothing is fetched here:Z3 and ezdxf run on the hosted runner. The PDF library evaluation is measured there before the first language pack. Pushes are due at a gate exit too.

## STITCHCAD-G1-1027 — a factory profile file is read and checked,and every mistake in it names the field to fix

The roadmap's example validates,and a test reads it out of the roadmap itself. An unknown holds no value and its default only ever gets offered. The content version moves when the content does,and only then. Nothing reads a profile yet.

## STITCHCAD-G1-1026 — the G3 exit review reads 10 met and 1 not met,and every garment the roadmap names is proved

The skirt,bodice,sleeve,collar and trousers each draft at every size,grade and export in every form,and the matrix names the leaf that proved each. The one clause not met is an independent engine,parked with commercial CAD.
Nobody has cut any of them. The frontier moves to G4. 42 of 66.

## STITCHCAD-G1-1025 — what a notch means and how a file says it,in both dialects,with a documented default

Single,double and drill each have a meaning and a representation,frozen per dialect. A numbered file draws a notch or codes it as a point,and it is drawn unless asked,since no import system is known.
Reading the convention found my numbered files broke its own rule on layer 13,now fixed. No receiver has read any of it.

## STITCHCAD-G1-1024 — a reader written separately from the format,which agrees and is not an engine

No independent engine is available,so G3-05 stays open with the director. A separate agent wrote a reader from the format's description alone,and every corner at every size lands within 10 µm of the recipe.
It reads and adds,and rebuilds no curve,so it is the nearest thing and not the thing.

## STITCHCAD-G1-1023 — every size frozen beside the offset corpus,with the suite proved by a mutation

One command runs the offset corpus and every size of three garments by both paths. A micrometre injected into a copy of the offset engine or the rules turns it red,and the suite has to pass unmutated first.
My first proof read every row as failed because nothing had run,and the clean first row is what showed it. G3-08 met,41 of 66.

## STITCHCAD-G1-1022 — three named grading modes,each with its own files and what it loses

Base plus rules,embedded rules and all contours are written apart,and no mode is universal. Each record says what its mode loses and that no receiver has read it. A reader in the test moves each corner by a rule to where the nest has it,so two files not written from each other agree.
Embedded rules hold identifiers and not deltas,which the book had wrong. G3-07 met,40 of 66.

## STITCHCAD-G1-1021 — the two ends of a size set,checked after coming through a written file

The smallest and largest sizes are rebuilt from a .rul file written and read back,and every check runs on each,each failing in its own words. All three garments hold everywhere except their seams,by a stated amount.
What reads the file is this project's own engine,and the report says so. The limits are assumptions. G3-06 met,39 of 66.

## STITCHCAD-G1-1020 — the two paths compared by quantity,with each finding named and nothing reconciled

Every grade now reports each quantity's two values,the difference,its class and verdict. Corners agree exactly. On the bodice the armhole is a finding at every size but the sample,and that is the report working.
A receiver's and a factory's tolerances have no bound here,because they are theirs to declare. G3-04 met,38 of 66.

## STITCHCAD-G1-1019 — grade rules and the .rul file,with the difference between the two paths measured

A table holds a rule for each point by a name that survives an edit,in either convention,exact. A size is rebuilt by moving points and drawing again,so allowances and seams are worked out rather than graded. Every corner lands where the recipe does. Between corners the bodice differs by up to 4.5 mm.
The book said otherwise about that and about what a .rul file holds,and both are corrected. No receiver has read one. G3-04 advances.

## STITCHCAD-G1-1018 — every size of a garment,regenerated from its recipe with what drove each point

A draft names its size set,and regenerate draws each size afresh,with its own fits and closures,changing nothing in the Design. For every point of a boundary it names the formula and inputs behind each axis.
The sample is the golden to the byte,and each size is measured from its drawing against what it asked for. G3-04 advances.

## STITCHCAD-G1-1017 — trousers,with a pocket that is an object and a buttonhole that has no length of its own

The last garment the roadmap names. A fit drops the back's crotch point so the inseam meets. A pocket is listed with its place,direction,opening and pieces,and holds its edge by reference. A hole's length is its button plus a policy,and a draft that gives one is refused.
Re-drafted at five sizes,and grade rules come next. All constants are an engineer's. G3-11 met,37 of 66.

## STITCHCAD-G1-1016 — a classic collar,whose two edges differ by exactly the roll it declares

Two concentric arcs differ by the angle times the distance between them,so the recipe takes the roll as given and works out the rest. The roll line is an arc between them,on the internal layer,and a test reads that from the written file.
Two fits solve the collar to the back and front necks. Re-drafted at five sizes,and grade rules come later. G3-10 met,36 of 66.

## STITCHCAD-G1-1015 — a bodice and set-in sleeve,with a cap fitted to its armhole by a declared ease

A garment whose seams differ on purpose. A draft's fits solve an input until a seam walks to what it declares,so the sleeve takes its width from the armhole,and the walk calls that declared_ease. With the declaration removed the same cloth is a defect.
Single,double and drill notches. Five sizes draw and close. All constants are an engineer's,and nobody has cut it. G3-01 met,35 of 66.

## STITCHCAD-G1-1014 — references that survive an edit,through the core's own journal

A drafted edge has a name and an identity in the ledger,and a notch,a grade point or a seam's end holds it. A split,merge,reverse,trim or mirror keeps each on the same cloth,and a delete makes it a repair task naming the edit.
A DXF or PDF is refused while one is open,and nothing is ever moved for you. The reference skirt holds its notches and seams this way with its goldens unmoved. G3-03 met,34 of 66.

## STITCHCAD-G1-1013 — walking and truing as commands,on a drafting document the Design owns

The sewing graph is now data. `walk` says whether a difference between two sides is declared ease or a defect,balance notches are planted on both sides,and `true_seam` makes them match within a limit the caller states.
How a garment is drawn is now part of the Design,and editing it is `ChangeDrafting` on the bus,with a revision,an actor,an audit entry and an undo. All seven of the skirt's seams walk to a match. G3-02 met,33 of 66.

## STITCHCAD-G1-1012 — closures with their meaning,and slash and spread from the recipe

A dart,tuck,pleat or gather is now an object carrying its intake,measured from the drawn line and checked against what it declares. Closing a dart removes exactly its intake,and its far leg lands on its near one. Slash and spread is done again from the recipe at every draft.
The reference skirt's darts are real darts. The core's own closure types stay structural and unconnected,which the chapter states.

## STITCHCAD-G1-1011 — the G2 exit review,and what a person can measure

G2's review reads 7 met,1 not met:a printed square on paper,which needs a person. Physical evaluation now says how,in five minutes,and how to make and measure a first toile,with each assumed constant's falsifying measurement and a record a test reads. Nothing has been performed. The frontier moves to G3.

## STITCHCAD-G1-1010 — the agent gate:two pinned-model sessions with only MCP and the book golden-match

claude-sonnet-5-5 and claude-haiku-5-5,with no other tool,drafted the reference skirt. The command line replays each to its bytes,the judge raises nothing,and each golden-matches within 10 micrometres. A first session failed on what the book left open (D402) and is kept.
It also found my labels lacked the colorway the book asks for (D403). This tests reading and tools,not design. G2-08 met,32 of 66.

## STITCHCAD-G1-1009 — the API and MCP server,over local stdio

`stitchcad-mcp` offers 18 workflows over MCP on the same bus,with scoped authority the bus itself enforces,an actor trace,and a recording the command line replays to the same bytes. An agent cannot hold approval.
All of §7.8's admission questions for local stdio have tests through real pipes. jsonrpsee and rmcp are not used,because stdio needs neither. No real agent has used it yet.

## STITCHCAD-G1-1007 — the conformance matrix,and a determinism policy with teeth

Every claim sits beside the check that would fail if it were false,and a test holds the page to the repository. What has no check is listed as unclaimed. Nothing has reached layer 4 or 5.
The geometry kernel no longer calls platform math (D401),and a census refuses any new call,with no golden moved. A build watching a copy of its own source was found and cleared (D400). A three-OS job exists and has not run yet.

## STITCHCAD-G1-1006 — mutation tests,each fault caught by the check that names it

31 faults injected on purpose into the reference skirt,each required to be caught by the check whose code names it. The unmodified skirt raises nothing.
Building it found a crossing boundary named as a wrong direction,one pattern writing two files (D398),and a closure blind to the geometry (D399). Grade mutants wait for G3. G2-07 met,31 of 66.

## STITCHCAD-G1-1005 — a project holds how to draw the garment,and reopens to the same bytes

A project now saves how each piece is drawn,and never the drawing. Save,load,save leaves every byte on a real directory,and two designs with identical contours stay distinct.
Every corpus case is moved,turned and mirrored against a derived bound. The mirror test found D397 on its first run. Undo history does not cross a reopen. G2-06 met,30 of 66.

## STITCHCAD-G1-1004 — a viewer and editor over the same commands

`bash scripts/dev_shell.sh` draws the reference skirt in your browser with WebGPU. Wheel,drag,click an edge,edit any measurement,undo,redo,save,reopen,export.
What the page records replays through the command line to the exact bytes it exported,in real Chrome with real events.
It is a page,not the egui the roadmap names,because that fetch was refused here,and saving does not outlive the page. Building it found D396. G2-02 met,29 of 66.

## STITCHCAD-G1-1003 — the PDF measured by renderers nobody here wrote

xpdf 4.06 and macOS CoreGraphics render the skirt's PDF. 34 measurements are within a pixel on A0,A3 and A4,including 800 mm on A0 and both tiled overlaps. A 0.1% scale error and a 0.3 mm tile shift each fail it.
This measures pixels,not paper:a person with a ruler is still G2-04. The DXF has still only been read by readers here. G2-03 met,28 of 66.

## STITCHCAD-G1-1002 — the reference skirt drafts through the command line

`conformance/reference-skirt/session.json` drafts all five pieces,with the book's numbers,and exports canonical text,DXF and PDF on A0,A3 and A4. Two runs of the real program give identical bytes,and the goldens are frozen.
Drawing it found a collapse in the offset,a notch off the cut line,and a conflict in the book (D395).
The waist curve,band corners and notch depth are an engineer's,and nobody who sews has reviewed them. G2-01 met,27 of 66.

## STITCHCAD-G1-1001 — the PDF writer:true scale,with a scale square,never rescaled

`write_pdf` writes on A0 or tiled across A3 or A4 sheets,with registration marks,sheet order and overlap. A drawing that does not fit is refused rather than shrunk. It writes PDF directly with no dependency,because the library comparison the roadmap asks for could not be run here,and the chapter says so.

## STITCHCAD-G1-1000 — the DXF writer,for the one named target

`write_dxf` writes `dxf-aama-named`:R12,named layers,polylines only,one block per piece,with a complete record that states what the named layers lose. No file holds a date. Nothing but a reader in this repository has read one,and no CAD system has opened one.

## STITCHCAD-G1-0999 — the canonicalizer:one written form for a drawn pattern

`sc-artifacts` holds a pattern in one byte form,with no clock in it,and compares two by meaning first,so a reformat reads as formatting and a moved notch names its piece and field. A frozen golden pins the bytes. DXF and PDF come next and read this form.

## STITCHCAD-G1-0998 — seam allowances:the offset engine passes its pathology corpus;G2-05 is met

Per-edge widths,folds and five corner treatments,with loops removed and the result checked before it is returned. 37 corpus cases cover acute tips,loops and seam-length error,judged by checks sharing no code with the engine. The corner shapes are an engineer's,unreviewed by a sewing expert. The gauge reads 26 of 66.

## STITCHCAD-G1-0997 — sc-geometry:the 2D kernel,with exact predicates

Lines,arcs and cubic Béziers in whole micrometres. Orientation and crossings are exact,so a near tie cannot flip,and each is compared with arbitrary precision over hundreds of thousands of seeds. Boundaries close exactly,and report winding and self-crossings. NURBS is refused by name. Offsets come next.

## STITCHCAD-G1-0996 — the G1 exit review passes;the frontier moves to G2

The review ran every clause's check and printed 7 met,0 not met. Each clause keeps its stated limits,and the director's closure stays open,because the review's author cannot approve it. Work now moves to the geometry kernel.

## STITCHCAD-G1-0995 — the canvas spike's verdict:WebGPU in the browser,native wgpu on the desktop;G1 reaches 7 of 7

All five declared topology and profile pairs were measured on the declared corpus,with position read back from drawn pixels. The protocol's own instrument gave the verdict,for macOS only:no Windows or Linux machine with a display exists here. The gauge reads 25 of 66.

## STITCHCAD-G1-0994 — sc-viewport:exact coordinates,picking and snapping

The viewport math every renderer will share. Views are exact fractions,so 1,000 zoom round trips return to exactly the same view,and picks and snaps compare exact distances. G1-03 stays not met until the renderers are measured.

## STITCHCAD-G1-0993 — the browser run:six steps in real Chrome,equal to native;G1-02 and G1-07 are met

Two Chrome processes load a project,evaluate a recipe,solve a constraint,save to IndexedDB,reopen,render and export,and every result equals the native program's. A fresh profile must fail,and does.
The book has a capability matrix from the recorded run. The drawing is a schematic because drafting is G2. The gauge reads 24 of 66.

## STITCHCAD-G1-0992 — the license census finds no copyleft;G1-06 is met

`bash scripts/check_licenses.sh` reads every package's license from `cargo metadata`,refuses copyleft and anything unreviewed,and proves the solver builds alone for both targets. The gauge reads 22 of 66.

## STITCHCAD-G1-0991 — three runtime profiles build;a session can draw and export;G1-01 is met

`native-full`,`native-headless` and `wasm-viewer` each have one command and a stated list of what they leave out. Sessions gain `render`,a schematic from evaluated values,and `export`.
A save now keeps files and fields it did not write. The gauge reads 21 of 66.

## STITCHCAD-G1-0990 — a headless command line drives the real command bus;G1-04 is met

`stitchcad replay` runs a recorded session:the reference skirt's recipe gives the book's values,an edit changes them,undo and redo restore them,a stale revision is refused,
and the same session prints the same bytes. Reopening never reissues a revision (D285). The worked examples' status is corrected (D389). The gauge reads 20 of 66.

## STITCHCAD-G1-0989 — strict clippy passes on the store;a false record corrected (D393)

0988's leaf recorded a clippy pass that was really a failure,hidden by reading it through tail. The lint is fixed and the record corrected. No behavior changes.

## STITCHCAD-G1-0988 — projects save,migrate and autosave;G1-05 is the first clause met

A project is now a manifest with a schema plus its files. Older schemas migrate all or nothing with backups,newer ones are refused untouched,
and unknown content survives. A process killed while saving and autosaving always reopens whole. The gauge reads 19 of 66.

## STITCHCAD-G1-0987 — the project store engine:a save is all or nothing

`sc-store` saves several files as one commit,so after a crash at any step a project holds exactly its old files or exactly its new ones.
Tests crash every step,crash recovery at every step,and kill a real process. Canonical text gives one byte form for any value. The project layer is next.

## STITCHCAD-G1-0986 — the constraint kernel:typed rules and a deterministic solver

`sc-constraints` answers which values fit a profile's rules,or names the facts and rules in conflict,in sentences,with no dependencies,on native and in the browser build.
4000 seeded problems agree with plain enumeration. The Z3 comparison compiles and has not run;its first run is the next push. No exit clause is met by a library alone.

## STITCHCAD-G1-0985 — six G0 clauses now check what they ask (D392)

Six clauses counted as met if a file existed or held one phrase. Each now checks its substance,reading the roadmap where it lists what is
required,so an emptied chapter or a dropped CI gate fails its clause. G0 stays at 18 of 19. No product code changes.

## STITCHCAD-G1-0984 — commits must name the roadmap clause they advance

The commit hook and hosted CI now refuse a commit with no clause,work on a later gate with no stated dependency,a held leaf,and a book or
tree that disagrees with the clause tables. Fifty commits with no clause met stop until a report to the director says why.

## STITCHCAD-G1-0983 — the gauge counts exit clauses through G6

`bash scripts/gauge.sh` closes each gate's clause rows against the roadmap's text and prints 18 of 66 clauses met,with G1 at 0 of 7.
The availability chapter shows the same counts. A clause counts as met only when its check runs a real product path and passes.

## STITCHCAD-G1-0982 — the 400-commit gate closes;the director's roadmap ruling is recorded

Local gates and all 29 probe suites passed,and 418 commits reached main at224a9805,with every hosted step green on that SHA.
The ruling that work stays on the roadmap through G6,with commercial CAD parked,is recorded word for word. No product code changes.

## STITCHCAD-G1-0981 — the handoff census waits for a passing reader (D391)

The census now blocks only on a process present on every look across about a minute;a terminal's status-bar read no longer fails a
probe run. No process name is exempted,and a real held file still blocks. No product code changes.

## STITCHCAD-G1-0980 — bring six stale checks back to what they watch (D390)

The pre-push probes found them:ci_environment had not run whole since0564. No check is removed or loosened;0974's late chapter read is
corrected by pinning the example count. No product code,book or README text changes.

## STITCHCAD-G1-0979 — state the input-check hold in the semantic recipe chapter (D389)

Three sentences still called held binder work the next implementation;they now state the hold. Prose only,no code fence moved.
D389 logs the worked-examples status line,which no product test has settled either way.

## STITCHCAD-G1-0978 — return feature work to the roadmap's owners (D388)

Director 2026-11-06 adopted the feature characterization and pointed it back at the roadmap,task tree and book.
0977's six parallel leaves are gone;`.8` is next by the roadmap's clause order. The book table now shows the seven G1 exit clauses.

## STITCHCAD-G1-0977 — hold input checks and open the thin executing path (D387)

Director ruling2026-11-06:input checks on hold,all in on feature implementation;more checks come from real need.
16 leaves are blocked on the ruling;nothing is removed. G1-SLICE.thin-path is the new frontier after the due push.

## STITCHCAD-G1-0976 — record the measured distance to the G1 exit (D387)

Availability now states each G1 exit requirement's real state,and a tracked leaf holds the open director decision.
654 commits at6/18 passed the drift census because it counts commits,not distance to the gate. No order changes yet.

## STITCHCAD-G1-0975 — declare every book name and check at each commit (D386)

29 chapters gain a declaration table covering all795 undeclared names;glossary suite43/0 and G0 engineering clauses pass.
A new BOOK-CENSUSES doctrine runs the book censuses at each commit,so this drift cannot wait for a push again.

## STITCHCAD-G1-0974 — re-anchor faults stranded by a refactor (D385)

Nine namespace and ordered-name fault anchors follow the0836 move;every fault still fails a compiled assertion(17+18).
The recipe contract now compiles and runs all14 book examples,not a stale4. Glossary declarations follow.

## STITCHCAD-G1-0973 — retire closed task leaves under the fixed ceiling

67 closed leaves move whole into record1094,freeing885 lines below the unchanged20000-line task ceiling. All1623 leaf
identities,statuses and parsed fields stay live;43 Git intervals match exactly. Pre-push repairs continue.

## STITCHCAD-G1-0972 — restore book publication and the G0-19 clause (D384)

Two chapters gain topic-index rows;my 0971 marker and 0968 out-of-tree link are corrected;G0-19 builds before it
tests. Publication suite50/0 and14 search cases pass. Glossary and mutation-anchor repairs follow.

## STITCHCAD-G1-0971 — name every failing probe suite (D383)

make probes now lists failing suite paths,so a set -e suite that stops silently cannot hide behind one status bit.
The L6b span gets its rust marker and stale copied-book fixtures are cleared;the formula language suite passes16/0.

## STITCHCAD-G1-0970 — restore the sealed changelog index route (D382)

The live changelog links record954 again and the POINTER rule follows only that record. Ledger probes11/0,
17 pointer contracts and5 mutation reds pass;306 parts match by independent grep. Other pre-push repairs follow.

## STITCHCAD-G1-0969 — run the overdue daily artifact cleanup

Guarded cleanup removed182 regenerable paths,374871872B,with zero residue and all2254 skipped paths intact.
No tracked product content changed. Pre-push repairs continue from this clean point.

## STITCHCAD-G1-0968 — watch the RAM trend instead of stopping at a percentage

Director rule2026-11-06:observe the trend and flag only a sustained rise above90%. macos_memory.py drops its
86/88 admission verdicts and reports a flag line;book and records follow. Self-test and mutant control pass.

## STITCHCAD-G1-0967 — own the due pre-push gate

A new leaf owns the full check/gate/wasm/probes run,normal push and hosted-job observation for the
derived400-commit milestone. It claims no semantic acceptance;gate results follow in later commits.

## STITCHCAD-G1-0966 — reconcile producer inventory before push (D381)

The census and effect/file plans cover all370 sources again;a42/a43/n17 own later additions and n16 groups
regain membership. plan_sources.py now enters the producer profile,replacing ambient Cargo/Rustup stores.
Focused census contract and real probe pass;full pre-push gate is next. No runtime locality signoff.

## STITCHCAD-G1-0965 — save requested handoff-ready pause

PNT pauses after a47d761f's verified RAM diagnostic correction. OS-visible handoff passes;
no reference implementation or intensive job started. Resume only on request at.references.record,
with cache-aware RAM admission. Producer reconciliation/full pre-push gates remain pending.

## STITCHCAD-G1-0964 — correct cache-inclusive RAM refusal (D380)

Independent Activity Monitor/Apple category evidence corrects the top-based conclusion. A read-only,
cache-adjusted diagnostic names estimate semantics and explicit peak/pressure/86–88% admission.
Frozen subtraction,old-metric RED,exact thresholds and invalid-input checks pass;existing probe
runner watches the self-test. Incorrect resume blocker removed;Rust/full producer proof unclaimed.

## STITCHCAD-G1-0963 — record authorized run and tighter RAM ceiling

Director authorizes continued work with88% hard host RAM ceiling. The new OS-visible reading
is already above that ceiling;Rust remains deferred until stable headroom is available.
Resume/task owners retain the precise blocker. No memory-intensive job or product change.

## STITCHCAD-G1-0962 — specify bounded placement reference execution

Current-reference planning now names complete query,retention,resolver-visit and ownership-work
bounds,original source parents and first-cause order. One-record and complete-class implementation
remain pending. Focused task-history/document checks pass;no new Rust/runtime proof claimed.
Rust work awaits director-confirmed RAM headroom;no memory-intensive job started.

## STITCHCAD-G1-0961 — save director-requested clean pause

PNT pauses after committed source joins d539e866. OS-visible handoff census passes;brief empty
and Git clean before this checkpoint. Resume only on request at bounded placement current
references;existing bounded point/range primitives are named in the pause leaf. No product change.

## STITCHCAD-G1-0960 — bind complete original Closure placement sources

The source class borrows exact stable role/member/current-work parents and the same finite cursor.
N+1 whole reservation precedes fresh aggregate/source work;late typed refusals retain original
work/index/raw source witnesses without a successful prefix or refunded work. Ten focused cases,
original association4,API3,strict library/test lint,formatting and book build pass. Current references,
aggregate recipe/native/cohort and whole integration verification remain pending.

## STITCHCAD-G1-0959 — compose complete original Closure placement work

The consuming stage reserves2N+1 whole passes before aggregate/member/current-copy work. Every
original instance role retains canonical notion and actual current copy/Piece loans;typed late
resources/missing targets/copies drop private prefixes and retain the same spent cursor. Nine
focused cases,affected Closure7,API3,strict library/test lint,formatting and book build pass.
Placement source/reference and whole native/cohort/integration proof remain pending.

## STITCHCAD-G1-0958 — bind original Closure instance and canonical notion members

Fresh complete content and matching admission precede exact Closure/own-instance/First-or-Second/
canonical notion joins. Original loans and indices survive reorder/multiple instances;typed missing
and quota refusals preserve their first causes. Focused Closure6/Pocket2,API3,arithmetic1,strict
library/affected-target lint,formatting and book build pass. Owned test panic/indexing lint defects
are fixed with checked loans,typed failures and explicit query detection. Copy/source/reference
and complete native/cohort integration remain pending;G1stays6/18 In Progress.

## STITCHCAD-G1-0957 — retain complete closed protocols before physical relations

Eight exact Git intervals retain whole closed original factory/acceptance and recent relation
protocols plus complete committed journals fromfb02c244. Independent Git/hash/base64/public-reader
proof precedes narrative retirement. Every original live task identity/status/heading remains;
fixed limits,old seals,protected stores and product behavior stay unchanged.

[Whole earlier ledger and navigation](docs/history/stitchcad-devnotes-part1093.md) retains exact committed bytes fromfb02c244.
