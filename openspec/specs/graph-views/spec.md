---
id: graph.views
kind: intent
statement: "WHEN the graph artifact is derived, THE states view SHALL render per owning file a folded state machine in which each transition's from, to, and guard edge rows collapse onto one labeled solid edge with canonical ids, and SHALL count fan-in over distinct source transitions, annotate violations and dangling references, and render the labeled no_states element for a transition-free corpus — a view never cleaner than its artifact."
---

# graph-views Specification

## Purpose
Make the typed reference graph of any specodelic-compliant corpus
thinkable-with rather than merely machine-readable: a deterministic,
pipeline-friendly edge list as the single projection boundary, and
human-readable views (per-file state machines, file-level traceability,
the schema's own shape) rendered from that boundary at build time. Views
are derived facts — never authored, never committed, never cleaner than
the artifact they came from.

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| process_lifecycle | invariant | `the capability advances through its declared lifecycle states under the repo's change process — each stage transition fires only when its stage gate holds` | [[graph.views]] |
| transitions_fold_to_edges | invariant | every transition row's `transitions.from`, `transitions.to`, and `transitions.guard` edge rows render as ONE solid labeled edge (`transition id (guard citations)`) in the transition's owning file's subgraph, with canonical node ids throughout and no raw field edges exposed | [[graph.views]] |
| fan_in_distinct_sources | invariant | a state's `(fan-in N)` suffix counts DISTINCT source transitions — a transition whose from- and to-edges land on the same state counts once (specodelic-3xc) | [[graph.views]] |
| violations_and_dangling_annotated | invariant | typing violations render as red-dashed annotated elements; dangling references render as red-dashed elements naming the unresolved target; a half-folded transition (undeclared from/to cell) draws no solid edge and no phantom state node — a slice render never reads as if a guard were absent | [[graph.views]] |
| states_view_shape | invariant | a corpus with no transition edges renders the labeled `no_states` element and exits 0; re-running over an unchanged corpus is byte-identical; exit codes otherwise inherit the projection `exit_code_mapping` | [[graph.views]] |

## Model

### States
- `proposed`
- `approved`
- `implemented`
- `archived`

### Transitions

| id          | from        | to          | guard                                                                                     |
|-------------|-------------|-------------|--------------------------------------------------------------------------------------------|
| approve     | proposed    | approved    | [[graph.views.process_lifecycle]] ∧ `proposal reviewed and approved by the maintainer`  |
| implement   | approved    | implemented | [[graph.views.process_lifecycle]] ∧ `all tasks.md items complete; spk lint, view tests, and openspec validate --strict pass`  |
| archive     | implemented | archived    | [[graph.views.process_lifecycle]] ∧ `just archive-change id=add-states-view ran with the dual-format recipe`  |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| transitions_folded_checked | unit | [[graph.views.transitions_fold_to_edges]] | `corpus_with_guarded_transition()` | `render contains one solid edge `f1.s1 -->|"f1.t1 (f1.c1)"| f1.s2` ∧ zero `transitions.from` field edges` |
| fan_in_checked | unit | [[graph.views.fan_in_distinct_sources]] | `self_loop_plus_second_transition()` | `state renders (fan-in 2), not 3` |
| dangling_checked | unit | [[graph.views.violations_and_dangling_annotated]] | `refactor_slice_without_graph()` | `render carries a red-dashed element naming graph.queryable ∧ no unguarded folded arrow` |
| empty_and_deterministic_checked | unit | [[graph.views.states_view_shape]] | `transition_free_corpus_rendered_twice()` | `render_1 == render_2 == the labeled no_states element` |
| process_lifecycle_checked | unit | [[graph.views.process_lifecycle]] | `lifecycle_model_present()` | `check(file) == passed` |

## Requirements

### Requirement: Deterministic edge-list projection
The system SHALL provide `spk graph --format edges` emitting a sorted TSV
edge list (source id, source kind, typed reference field, target kind,
target id, annotation) with exactly one row per recorded edge — plus
annotation rows per the violations requirement below — using canonical node IDs (intent IDs and qualified row IDs), byte-identical across re-runs on an unchanged corpus. When
`--format edges` is given, raw TSV goes to stdout, overriding envelope
formatting.

#### Scenario: Projection over a compliant corpus
- **WHEN** `spk graph --format edges` runs over a corpus with ≥1 lint-clean intent
- **THEN** the output is a sorted TSV whose every endpoint is a canonical node ID (intent ID or qualified row ID)

#### Scenario: Re-run determinism
- **WHEN** the projection runs twice over an unchanged corpus
- **THEN** both outputs are byte-identical

#### Scenario: Display labels excluded
- **WHEN** the corpus contains label-qualified pseudo-nodes in the raw graph output
- **THEN** the projection contains only canonical ids — no label-qualified endpoints

### Requirement: Violations never silently hidden
The edge-list projection SHALL include one annotation row per violation in
the graph artifact, and views SHALL render violations as annotated (not
omitted, not silently clean) elements.

#### Scenario: Violation-bearing corpus projects annotated rows
- **WHEN** the graph artifact reports N typing violations
- **THEN** the edge list contains exactly N annotation rows

#### Scenario: Views annotate rather than omit
- **WHEN** a view is rendered from an artifact carrying violations
- **THEN** each violation appears rendered as a dashed/annotated element

### Requirement: Derived per-file state-machine view
The system SHALL derive, per corpus file whose artifact contains
transition edges, a state-machine view from `transitions.from`,
`transitions.to`, and `transitions.guard` edges alone — no re-walking of
markdown.

#### Scenario: State machine from edges only
- **WHEN** a file's spec defines states and guarded transitions
- **THEN** the derived view shows the same states, transitions, and guard annotations as the file's Model tables

#### Scenario: File without transitions skipped cleanly
- **WHEN** a file has no transition edges
- **THEN** no state-machine view is emitted for it and the build succeeds

### Requirement: Derived file-level traceability view
The system SHALL derive a corpus-level view collapsing all edges to intent
(file) granularity, annotating fan-in per intent, from the edge list alone.

#### Scenario: Collapse to intents
- **WHEN** the projection is derived from the specodelic corpus
- **THEN** the view's node set equals the corpus's intent set and edges connect only intents

#### Scenario: Fan-in annotation
- **WHEN** an intent is the target of edges from k distinct intents
- **THEN** the view annotates that intent with fan-in k

### Requirement: Derived revision-labeled schema view
The system SHALL derive the schema view (kinds as nodes, typed reference
fields as typed edges with allowed targets) from the acset `Schema`
value (`acset::schema::canonical()` — the Reference Typing table as
data, lint-gated against `openspec/specs/specodelic/spec.md` by
`schema_matches_typing_table`) and the format revision marker, labeled
with the revision it was derived from.

#### Scenario: Schema from the Schema value
- **WHEN** the schema view is rendered
- **THEN** its nodes and typed edges match the `Schema` value's objects and morphisms, and the format revision is named in the output

### Requirement: The schema export is a typed genesis envelope
`spk guide --schema --json` SHALL provide the schema view through a
genesis envelope whose data contains schema_version 1, format_revision,
sorted object names, and morphisms sorted by source/name. Each morphism
SHALL carry name, column, source, target, refinements (side/kind pairs
sorted by side/kind), source_rule (unchecked, appears_on or same_kind),
and endo_acyclic (boolean or null).

#### Scenario: Schema export connects producer and renderer
- **WHEN** the production exporter serializes canonical Schema and two valid constructed schemas differing in one morphism
- **THEN** its canonical payload matches the source rows and rendering the two constructed exports changes the corresponding edge without a renderer edit

### Requirement: The schema renderer validates the export
The schema renderer SHALL consume the serialized export, display
refinement labels and reject unsuccessful envelopes, missing fields,
unknown versions, duplicate identities and absent endpoints with
schema_export_invalid and a regeneration hint before writing output.
It SHALL neither parse Rust source nor reconstruct schema structure
from corpus edges.

#### Scenario: Invalid schema export is refused
- **WHEN** the renderer receives an unsuccessful envelope or schema data with a missing field, unknown version, duplicate identity or absent endpoint
- **THEN** it fails as schema_export_invalid with a regeneration hint before writing a diagram

### Requirement: The schema export derives from canonical Schema alone
The export SHALL derive directly from canonical Schema; guide typing
constants SHALL NOT supply its rows. Ordinary guide --json SHALL expose
kinds, row shapes and revision independently.

#### Scenario: Revision bump changes the view
- **WHEN** a new Revision adds a Reference Typing field (Schema + corpus doc updated together under the lint gate)
- **THEN** the regenerated schema view includes the new field without any renderer change

### Requirement: Build-time generation, never committed
Rendered views SHALL be generated into the docs build at build time via a
`just docs-graphs` recipe and SHALL NOT be committed to version control;
no hand-edit path exists.

#### Scenario: Build leaves the worktree clean
- **WHEN** `just docs-graphs` runs and the docs build completes
- **THEN** `git status` reports no new or modified tracked files from view generation

#### Scenario: Empty corpus is refused at the transform, clean at the projection
- **WHEN** views are generated over a directory with zero spec files
- **THEN** the scope gate exits non-zero with a remediation hint (`out_of_scope_refused`), while the tool-level projection itself exits 0 with empty output (`empty_corpus_valid`)

### Requirement: Row identity survives raw projection
Raw edge projection SHALL retain canonical intent IDs and qualified row
IDs without collapsing rows to their file. File-level traceability and
wiring views MAY collapse rows to their owning intent; state-machine
views SHALL retain distinct state and transition identities.

#### Scenario: Two states in one file remain distinct
- **WHEN** one file defines transition order.t from order.s1 to order.s2
- **THEN** raw projection retains both distinct state IDs and both edges, and the state-machine view renders two states

### Requirement: Folded per-file state-machine view

`spk graph --view states` SHALL render per owning file one state-machine
subgraph in which each transition's `transitions.from`, `transitions.to`,
and `transitions.guard` edge rows collapse onto ONE solid labeled edge
(`transition id (guard citations)`), with canonical node ids throughout
and no raw field edges exposed.

#### Scenario: Transitions fold to labeled edges

- **WHEN** the corpus carries a transition `f1.t1` from `f1.s1` to
  `f1.s2` guarded by `[[f1.c1]]`
- **THEN** the view renders one solid edge
  `f1.s1 -->|"f1.t1 (f1.c1)"| f1.s2` and no `transitions.from` field
  edge

#### Scenario: One subgraph per owning file

- **WHEN** two files each carry transitions
- **THEN** the view renders two subgraphs, each grouping its own file's
  transitions, with cross-file state references still resolving to the
  same node

### Requirement: Distinct-source fan-in

A state's `(fan-in N)` node suffix SHALL count DISTINCT source
transitions (specodelic-3xc): a transition whose from- and to-edges land
on the same state counts once.

#### Scenario: Self-loop counts once

- **WHEN** one transition's from- and to-edges both target the same
  state, and a second transition also enters it
- **THEN** the state renders `(fan-in 2)`, not 3

### Requirement: Violations and dangling references annotate, never silently clean

Typing violations SHALL render as red-dashed annotated elements;
dangling references (an unresolvable guard or from/to cell) SHALL render
as red-dashed dangling elements naming the unresolved target, and a
half-folded transition SHALL draw no solid edge and no phantom state node
(specodelic-szen).

#### Scenario: Slice render annotates the dangling guard

- **WHEN** the view runs over a slice where a transition's guard citation
  does not resolve
- **THEN** the output carries a red-dashed dangling element naming the
  unresolved target, and the folded edge draws no unguarded arrow

#### Scenario: Undeclared target state draws no phantom

- **WHEN** a transition's `to` cell names a state the file never declares
- **THEN** the machine renders no blank-named state node and no
  pass-through edge; the dangling element carries the event

### Requirement: Empty and deterministic projection

A corpus with no transition edges SHALL render the labeled `no_states`
element and exit 0; re-running over an unchanged corpus SHALL be
byte-identical; exit codes otherwise inherit the projection mapping
(openspec/specs/errors/spec.md `exit_code_mapping`).

#### Scenario: Transition-free corpus

- **WHEN** the view runs over a corpus whose artifact carries no
  transition edges
- **THEN** the output is the labeled `no_states` element and the command
  exits 0

#### Scenario: Byte-stable re-runs

- **WHEN** the view runs twice over an unchanged corpus
- **THEN** both outputs are byte-identical
