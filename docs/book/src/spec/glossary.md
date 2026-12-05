# Glossary

> **Status:** normative vocabulary, gate **G0** (roadmap §11, G0 exit clause "glossary of construction
> terms"). Every other chapter of this book uses these terms with these meanings; where a chapter needs
> a term this glossary does not carry, the chapter is wrong, not the glossary.

One term, one meaning. A garment word travels between a patternmaker, a sewing expert, a factory's
cutting room, three other CAD systems and an AI agent, and each of them has a word for the same thing
and often the same word for a different thing. This glossary is the place where that ambiguity dies:
it names the concept in plain language, binds it to the canonical object that specifies it, lists what
other people call it, and records the **machine token** the software uses for it.

## How to read an entry

Every entry is a row of five cells in one of the parts below:

| Cell | What it carries |
| --- | --- |
| **Term** | the English headword, with a ⚠ when the term is safety-relevant (see below) |
| **What it means** | enough plain language to use the term correctly — not a restatement of the rule |
| **Canonical object** | the chapter and clause that specifies the concept normatively, or the leaf that will |
| **Also called** | synonyms from factory floors, other CAD systems and other languages; `—` when there are none |
| **Machine token** | the identifier the software uses, or `→ token` when another entry owns it, or `—` when the term has none |

Two conventions make the last two columns trustworthy:

- **An entry that owns a token owns it alone.** Where several terms share one identifier — `button`,
  `buttonhole`, `hook and bar` and `zipper` are all a `Closure` — exactly one entry owns the token and
  the others cross-reference it with `→`. A token that two entries owned would be a token with two
  meanings, which is the defect this chapter exists to prevent.
- **A definition never competes with its chapter.** The glossary says what a word means; the canonical
  object says what must be true. If the two disagree, the chapter wins and the glossary entry is a
  defect.

## The machine-token rule

A **machine token** is the identifier a concept carries in the API, in serialized files, in formulas and
in diagnostics: `dart_intake`, `SeamAllowance`, `seam_allowance_policy`. Tokens are the contract with
machines, and this rule governs them:

1. **A token is never rendered raw to a human.** A user sees the localized term; an artifact carries the
   token only where a machine reads it. A token surfacing in a dialog, a label or a printed tech pack is
   a defect, and the [internationalization chapter](i18n-architecture.md)'s externalization lint (§5) is
   what catches it.
2. **A token has exactly one meaning.** The census below derives this rather than asserting it.
3. **Tokens are locale-independent ASCII.** A decimal comma, a translated field name or a case-folded
   identifier must never change what a file means (roadmap §7.6). Value tokens are `snake_case`; object
   tokens are the `CamelCase` type name; enumerated values are `snake_case` or the code the target
   format itself defines (`V`, `castle`, `CUT`).
4. **A token is declared where it is used.** A chapter that uses a token — a formula, a table, a fixture
   — declares it in a table of its own, so no name is ever used that nothing introduces. The reference
   skirt does this for every measurement, constant, derived value, allowance and span it names.

## Safety-relevant terms

A ⚠ marks a term whose mistranslation or misreading causes a **wrong cut or a factory rejection**, not
merely a confused sentence. Roadmap §7.6 names the two families: notch types, and the sew/cut line
aliases factories use in rejection emails. Those are the minimum; the mark is applied wherever the
confusion is physical.

The consequence is a shipping rule, not a styling one: **a ⚠ term must have a reviewed termbase entry in
every language before that language ships.** Translating the interface around an unreviewed ⚠ term is
how a cutting room receives a pattern whose "seam line" is its cut line. The
[internationalization chapter](i18n-architecture.md) §4 owns the mechanism and §9 the threshold; this
column owns the list.

## The parts, and what each covers

The glossary groups terms by domain so a term sits beside related terms. The book build generates
the A–Z index below from these parts.

| Part | Covers |
| --- | --- |
| [Measurements, ease and sizes](glossary/measurements-and-fit.md) | body measurements and POMs, landmarks and procedures, ease and fit intent, size sets, labels and order, grade rules and their attributes |
| [The recipe and the piece](glossary/recipe-and-pieces.md) | the design as construction recipe, drafting operations, pieces and their geometry, cut and net lines, fold and pair, label data |
| [Seams, sewing and allowances](glossary/seams-and-allowances.md) | seam spans and the sewing graph, ease distribution, `walk` and `true`, seam allowances and the five corner treatments |
| [Marks, closures and finishes](glossary/marks-and-closures.md) | every notch type, grainlines and bias, darts, tucks, pleats and gathers, hems, facings, linings, closures, pockets, notions |
| [The model and its numbers](glossary/model-and-numbers.md) | identity and stable references, the internal unit, the five tolerance classes, determinism, canonicalization |
| [Profiles, uncertainty and release](glossary/profiles-and-release.md) | Factory Profiles and their parameters, the five uncertainty states, evidence, the policy matrix, approval and the release package |
| [Interchange and the envelope](glossary/interchange-and-envelope.md) | artifacts and dialects, DXF layers and metadata blocks, HPGL and PDF, grading interchange, and the supported / rejected / deferred vocabulary |
| [Commands and agent authority](glossary/commands-and-authority.md) | the command bus, atomic groups, preview and commit, revision preconditions, undo granularity, the five agent authority levels |
| [Localization](glossary/localization.md) | the one message system, message identity, the termbase per language, the externalization lint, pseudolocalization, locale-independent files, the review tiers |

## The terms, A–Z

<!-- glossary-index -->

## What this glossary is for, and what it is not

**It is the source termbase.** Roadmap §7.6 asks for a glossary/termbase per language, with the
safety-relevant terms first. This chapter is the English source those termbases are built from: the
term, the token, the ⚠ mark and the canonical object are the four fields a translator needs, and the
"Also called" column is the list of synonyms a translation must not silently merge. The format a
shipped termbase takes is the [internationalization chapter](i18n-architecture.md) §4's decision, not
this chapter's.

**It is not a specification.** Nothing here is normative about behaviour; every rule lives in the
chapter the "Canonical object" column names. A glossary entry that started stating requirements would
become a second, drifting copy of the specification.

**It is not complete by declaration.** Its completeness is derived:

```bash
bash docs/tasks/artifacts/glossary/run_glossary_census.sh
# → glossary census: <terms> terms / <parts> parts / <tokens> tokens / 0 failure(s)
```

The census enforces the structural claims — one meaning per term, one owner per token, every canonical
reference resolving to a chapter clause, a roadmap clause or a real task-tree leaf, every ⚠ the roadmap
requires still in place, this index equal to the one derived from the parts — and it enforces the
coverage claim: every machine token the specification chapters use is either owned here, declared by
the chapter that uses it, or exempted with a written reason. What it cannot judge is whether a
definition is *correct*; that is the domain review, and the seat that performs it is **vacant**
([governance §8.1](../governance.md)).

The bold-span advisory reports complete matching/nonmatching counts and at most the first15
nonmatching samples in its sorted order. It does not classify emphasis as vocabulary or fail a
chapter for emphasis. Large populations retain the same bounded sample without write-error noise.

Coverage failures count token/using-chapter pairs: one undeclared name used in two chapters yields
two rows. Declaration-removal controls retain an independent copied use and require precisely the
actual using-chapter population, rather than assuming every name has one use or one chapter.

## Verification status of the synonyms

- **Object names, tokens and clause references** — *exact*: they are quoted from the specification
  chapters and from `crates/sc-units`, and the census checks each reference resolves.
- **Terms and definitions drawn from the roadmap** — *cited from the roadmap*: the notch-type
  vocabulary, the AAMA and ASTM layer names, SST/PST, `.rul` attributes, the cut/sew swap, the
  tolerance classes and the uncertainty states all come from `ROADMAP.md`, which records its own review
  provenance in its disposition log.
- **Trade synonyms in other languages, and other CAD systems' words for a term** — *general industry
  usage, unverified in this repository*. They are offered as recognition aids for a reader who arrives
  from another system, not as claims about any vendor's documentation or user interface. The domain
  reviewer — a seat governance §8.1 records as **vacant** — confirms or corrects them, and every ⚠ term's
  synonyms are the ones that must be confirmed before a termbase ships.
- **Terms whose precise meaning a later chapter owns** — the entry says which leaf specifies them
  (`stack point`, `fixed perimeter` and `smoothing` are named by the roadmap's grading clause without
  being defined there, and this glossary does not invent a definition for them).
