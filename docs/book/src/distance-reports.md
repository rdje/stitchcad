# Reports on distance to the product

[The distance table](availability.md) should rise as the product gets built. If 50 commits pass without an
exit clause counting as met, the next commit is refused until a report here says what stands in the way.

A report is one dated section with three things: what was worked on, why no clause moved, and what will
move one next.

## 2026-12-04

G4 reviewed the local profile model and handed application work to G5. The
native shells displayed saved drafts on macOS and Linux. The browser opened
saved folders and images, exported drafts and reopened browser copies. Both
shells added viewport navigation, exact measurements, piece selection, draft
labels and checked cut instructions. MCP now also exposes saved material
assignments with the same checks as release preview. [Native desktop](spec/native-desktop.md), [browser app](spec/browser-capabilities.md), [pattern inspection](spec/api-and-mcp.md)

G5 remains at zero of six exit clauses. The Windows build check still needs a
display run and hosted confirmation. The full UX still needs piece fields,
grading, the Profile Editor, uncertainty review and export. Workflow parity,
native interaction, installations, language coverage and the factory quote
pack each have their own remaining checks. G4's hosted oracle, plotter
reference and sewing-expert session also remain open. [Distance table](availability.md)

The next product work is to show the checked material assignments in both
shells and finish the piece manager, then implement the other G5 panels. The
first platform clause can move once the Windows display and hosted builds are
verified. The full UX clause will need the completed panels and their checks.
