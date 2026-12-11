# Proposal: add-requirement-provenance

## Intent

Let agents define requirements with less human involvement. The human states
the intent of a change once, in the change itself, in words a reader with no
conversation history can understand. Every requirement the change adds shows
whether it comes from that intent, from existing specs and decisions, or from
an agent assumption. Assumptions are accepted by default until proven wrong,
and the human reviews only the list of assumptions.

### Provenance

| row | basis | ref |
|-----|-------|-----|
| [[requirement.provenance.layer]] | stated | Every requirement the change adds shows whether it comes from that intent, from existing specs and decisions, or from an agent assumption |
| [[requirement.provenance.layer.intent_section_parseable]] | stated | The human states the intent of a change once, in the change itself |
| [[requirement.provenance.layer.stated_quotes_intent]] | stated | whether it comes from that intent |
| [[requirement.provenance.layer.derived_from_corpus]] | stated | from existing specs and decisions |
| [[requirement.provenance.layer.no_self_derivation]] | derived | openspec/decisions/2026-11-18-scope-a-specification-tool.md |
| [[requirement.provenance.layer.intent_rows_stated]] | stated | The human states the intent of a change once |
| [[requirement.provenance.layer.assumed_listed]] | stated | the human reviews only the list of assumptions |
| [[requirement.provenance.layer.cold_read_advisory]] | stated | in words a reader with no conversation history can understand |
| [[requirement.provenance.layer.refs_resolve]] | derived | [[specodelic.total_refs]] |
| [[requirement.provenance.layer.read_only_model_free]] | derived | openspec/decisions/2026-11-18-scope-a-specification-tool.md |

## Why

The 2026-12-11 trace study (`.wai/projects/specodelic/research/2026-12-11-title-spk-usage-across-pi-omp-codex-traces-gr.md`)
found that the human's intent is never recorded in a change (none of 884
openspec proposals across 80 repos carries it), and that the EARS
`statement` of a spec is already an agent's interpretation. Nothing shows
which requirements the human asked for and which ones an agent filled in, so
a human has to read everything to find the few rows that need judgment.

The autonomy idea behind this change (from the catitas "intent compiler"
discussion): the human states intent and accepts results, agents do the rest,
and no agent gets credit for a requirement merely because it satisfies
criteria the same agent invented. Specodelic's part is small: make the
authority of each requirement visible and checkable, so the human's review
shrinks to the assumptions, and the assumptions shrink as the corpus grows.

This replaces the withdrawn `add-intent-decision-record` and
`add-intent-cold-read-gate`, which recorded conversations (transcript
pointers, hashes, option menus) instead of the intent itself.

## What Changes

- **A `## Intent` section in a change's `proposal.md`.** One paragraph of the
  human's intent, written so it reads cold, with an optional
  `### Provenance` table (`row | basis | ref`):
  - `stated`: `ref` is a verbatim quote from the Intent paragraph;
  - `derived`: `ref` is a `[[link]]` to a deployed spec row or the path of a
    decision record under `openspec/decisions/`;
  - a change row with no provenance row is **assumed**. Nothing has to be
    written for it.
- **New command `spk provenance <change-dir>`.** Mechanical checks only:
  - the table shape and the `basis` vocabulary are closed;
  - every listed row exists in the change's layer files;
  - `stated` quotes appear verbatim in the Intent paragraph;
  - `derived` refs resolve to the deployed corpus or a decision record, and
    never to a row the same change defines (no self-derivation);
  - each layer's intent row is `stated`;
  - an advisory lists the assumed rows per layer: the human's review list;
  - an advisory flags leftover references ("this", "as above", "option 2")
    in the Intent paragraph and the layer intent statements, the mechanical
    half of a cold read.

## Capabilities

### New Capabilities
- `requirement-provenance`: the change-level Intent section, the provenance
  grade (stated / derived / assumed) of each row a change adds, and the
  checks over them. Lands at `openspec/specs/requirement-provenance/`.

### Modified Capabilities
- None.

## Impact

- **Dual-format protocol: not touched.** No format Revision and no new spec
  file: provenance lives in the change's `proposal.md` and is archived with
  it. Once a change is archived, its rows are accepted corpus, and later
  changes cite them as `derived`.
- **Lint rules: not touched.** Findings are a new `provenance.*` family,
  encoded by the `requirement-provenance` layer rows.
- **Code:** a new `src/provenance.rs` (section parser, checks; reuses the lint
  reference resolver) and a `provenance` subcommand; an explain topic.
- **Out of scope:**
  - recording conversations, transcripts or chat messages;
  - the semantic cold read (can a reader restate the intent?) and showing the
    assumed list to the human: a wai pipeline gate (`specodelic-l2pb`);
  - making the Intent section mandatory: a wai pipeline policy;
  - judging whether an assumption is correct.
- **Scope A (2026-11-18 decision):** consistent. It makes interpretation
  drift visible and graded, with no runner and no independence claim.
