# Design: add-scenario-card

## Context

Revision 23 made the scenario→model binding data (bindings table,
heading slugs, the pinned slug canonicalization) and hh64 rendered the
scenario→test topology over the contract TOMLs. The card is the view
that joins them per slug: one binding row is the join key; everything
else hangs off it. The v1 corpus has zero binding tables in `openspec/`
— adoption starts now, so the card ships before the corpus grows
bindings it cannot see.

## Decisions

### D1 — Parse-level boundary, pinned

The card consumes the parsed [`Spec`]s and the derived graph report
alone: "requires parsed, not linted". A binding row renders while its
file is lint-red mid-change — the fixtures in the acceptance tests are
deliberately lint-dirty (a `status` column the row-shape rule would
flag, empty guard cells) and must render. Value-set and target-kind
enforcement stay the linter's beat; the card grades and renders. No
view output is ever written to the worktree.

### D2 — Three pinned confidence tiers

`unconfirmed` (status absent or `draft`): hatched (dot:
`style=dashed, color=gray30`; mermaid: `stroke:gray30,
stroke-dasharray:6 3`) + an `[unconfirmed]` badge. `confirmed` (status
`confirmed`, no oracle evidence): plain + `[confirmed]` — its own
middle tier, so a confirmed claim never reads as either draft or
attested. `attested` (status `confirmed` AND ≥1 conform verdict record
for the slug): the strongest tier + `[attested: permitted 2, unknown
1]` — the badge carries the verdict breakdown so attestation is always
auditable against what the oracle actually said. Only the exact
`confirmed` spelling leaves the unconfirmed floor; any other value
grades draft. Evidence = records exist for the slug (any verdict):
a record that says `forbidden` is evidence too — it must surface, not
silently upgrade the tier.

The oracle records come from `--oracle <scenarios.jsonl>`:
`conform::parse_corpus` + `conform::classify_traces` against the
binding's own file — parse-level by construction (no lint gate, no
compiled artifacts), reusing the conform engine's taxonomy rather than
inventing a second one. `no_conform_records` is the labeled absence.

### D3 — The contract join is hh64's, verbatim

The layers render in ALL THREE formats — present layers as labeled
annotation elements (the TSV rows' text), absent layers as their
labeled red-dashed `no_*` elements — the same all-format honesty every
view's absences follow (`no_wiring`, `no_states`, `no_precedence`).

`load_contracts` re-implements scripts/binding_topology.py's walk in
the card: every `*.toml` beneath `--contracts` (default
`.espectacular`), the dir-root `config.toml` alone excluded, zero
contracts refused, `id` required non-empty, scalar cells string-checked
(status, superseded_by, archetype), `[[tests.<runner>]]` entries
carrying a non-empty `command` or `flags` (command preferred). Join by
exact contract `id` == slug (ids are authored already-slugified; hh64
joins ids, and the corpus keeps id == file stem). Active-only
contribution (`status` active and not superseded); an inactive matching
contract renders a `contract_inactive` annotation — never silently
omitted, never refused (hh64's rule). Malformed artifacts refuse with
labeled hints (`contracts_dir` / `contract_invalid`) BEFORE any output
— an unreadable contract must never read as an absent layer. The two
layers are independent: tests render under a `no_archetype` element.

### D4 — The slug joins first; ambiguity refuses

Zero binding rows for the slug → the labeled `no_projection` element,
exit 0, before any contract or oracle input is even read (the join key
is the card's contract; the other inputs are refinements). More than
one binding row → exit 2, labeled, naming every binding file: the card
projects exactly one claim, and a silent lexicographic first-pick would
render a claim the corpus never picked. Narrowing the corpus with an
explicit path is the remediation.

### D5 — Citations highlight; dangles draw nothing

Binding cells resolve through the graph report (the same
`resolve_link` derivation every consumer shares — no second resolver).
A citation claims only when it resolves in the binding row's OWN file
— a foreign frame has no lifeline (Revision 23's own-file
restriction), so a cross-file-resolving cell rides the dangle list,
annotated, never highlighted. Resolved `given`/`asserts` states join
the machine's node set (qualified row ids — `graph::build` records
from/to edges qualified, the states view's node convention) with a
dotted claim edge from the binding node; resolved `on` transitions
bold their folded edges (the transitions are edges, not nodes — an
on-citation draws no claim edge, which would phantom a transition
node); `verifies` constraints render one gray note frame per
constraint attached to the binding node
(`constraint_guards_are_frames` precedent — an invariant has no
position on the machine). Unresolved citations render red-dashed
naming the unresolved target and draw NO edge and NO node — the
specodelic-szen class, applied to the binding layer. The machine
context renders the states view's conventions byte-for-byte (folding,
fan-in suffixes, guard annotations, dangling annotations), reused from
`graph::states_projection` and its helpers — the card does not
re-decide machine rendering, it highlights it.

### D6 — Card grammar extensions are this view's own

The corpus-wide D8 grammar (solid = machine, dashed = guards, dotted =
traceability, red dashed = violations) is inherited; the card adds
five pinned mermaid classes — `claimed` (bold highlights),
`unconfirmed` (the hatch), `attested` (darkgreen, strongest tier),
`violation` (the corpus-wide red dash), `inactive` (gray dash,
non-contributing contract) — and the dot equivalents inline. Claim
edges ride D8's dotted traceability style.

### D7 — The slug rides the `--view` option

`--view scenario <slug>` names the slug as the option's second value
(`scenario=<slug>` is the equivalent single-value spelling). A trailing
slug POSITIONAL after the variadic paths is a clap mis-assignment trap
(the low-index-multiples rule hands the first value to the trailing
positional whenever a flag follows), so the slug rides the option.
Every breach — slug on a non-scenario view, bare `scenario` without a
slug, a slug-looking second value on another view, `--contracts`/
`--oracle` outside the scenario view, an unknown view — is a labeled
exit-2 refusal before anything parses or renders. Dispatch wires
through `src/commands/corpus.rs`; the view logic lives in
`src/graph_scenario.rs` (src/graph.rs stays the shared projection core
the future Turtle emission builds on — the card only widens the
visibility of the helpers it reuses).

### D8 — Exit codes inherit the projection mapping

Typing violations are findings (exit 1) riding annotation rows;
`no_projection` is exit 0; invocation errors and refusals (ambiguous
slug, broken contracts input, unreadable oracle, corpus parse errors)
are exit 2 with labeled envelopes on stderr — the raw-text channel's
documented Output::emit exception stays scoped to `--format` stdout.

## Risks / Trade-offs

- [The acset instance builder needed Revision 23 parity: binding rows
  were never interned, so `graph::build` panicked on any binding-carrying
  corpus] → fixed in `src/acset/instance.rs` (rows interned + cells
  noted like the other five row kinds). The card is the first
  `build()` consumer over binding tables; the linter's path never hit
  the builder. Flagged to the orchestrator as an out-of-target root
  cause.
- [The `status` cell is outside the six-column schema today] → the card
  reads it mechanically and grades; admitting the column is a Schema
  change (its own revision), not a view concern.
- [Contracts default to `.espectacular` relative to cwd] → matches the
  hh64 prototype's contract; `--contracts` names any dir explicitly.

## Migration Plan

Additive view; no data migration. Red-first tests land with the
implementation in one edit set; the orchestrator runs the gates
(`cargo fmt`, `clippy -D warnings`, the suite, `spk lint` over the
layer, `openspec validate --strict`), then `just archive-change
id=add-scenario-card` once implementation is complete.

## Open Questions

- Should the card ever render the scenario's heading TITLE (the
  `#### Scenario:` prose) as the binding node's label? v1: no — the
  slug is the join key and the label; the heading is prose the view
  never parses (derived_views_only). Revisit only if a corpus needs
  prose disambiguation between same-slug headings, which the slug rule
  already refuses.
