# Design: add-precedence-view

## Context

The 2026-11-30 cross-capability comparison session rendered the corpus's
five richest state machines and surfaced the two cross-file State guards
(`specodelic.parsed` gating both `graph.extract` and
`orchestrate.start_lint`; `graph.queryable` gating `refactor.analyze`).
Graph form loses the direction of time; a sequence-lifeline form carries
it. This change adds that form as a view over the existing graph artifact.

## Decisions

### D1 — State-target guards are arrows; Constraint-target guards are frames

A guard citing a foreign **State** is a happens-before claim: the state's
machine must reach it before the guarded transition may fire. That is
exactly one precedence arrow.

A guard citing a foreign **Constraint** (`rename.accept` on
`linter.graph_shape.acyclic`) is a claim that an invariant holds —
always-or-never, no position in time. Drawing it as an arrow would
fabricate an ordering the format never specified. It renders as a labeled
precondition frame on the guarded file's lifeline instead. (v1 ships the
frame; if a later corpus needs them suppressed, that is a rendering flag,
not a format change.)

Rejected alternative: render both as arrows. Fabricates time; violates
the same honesty rule that makes `derived_views_only` forbid prose
mining.

### D2 — Arrow direction: target machine → guarded file

Mermaid sequence arrows read "message flows to". The enabling fact flows
from the target machine (whose state entry does the enabling) to the
guarded file (whose transition it unblocks): `specodelic ->> orchestrate:
reaches parsed — start_lint may fire`. The raw edge points the opposite
way (guard edge: transition → target state); the view flips it and the
label carries both the state and the guarded transition id so the flip is
auditable against `--format edges`.

### D3 — Dangling guards annotate, never clean (specodelic-szen parity)

A guard whose target does not resolve in the rendered corpus renders as a
red-dashed annotation element naming the unresolved target — identical
contract class to the states view's dangling handling. A slice render
never reads as if a guard were absent.

### D4 — One file = one lifeline, derived from the kind index

Lifelines are the corpus's intent files (`report.intents` plus the
owning-file collapse of `owning_file`). A file with no guard-edge
participation still gets its lifeline only if it participates in at least
one precedence relation — the diagram shows the composition, not the
inventory (the trace view owns inventory).

### D5 — Determinism and empty-state honesty are inherited, not restated

Byte-stable rendering (sorted lifelines, sorted arrows, no timestamps),
and a corpus with zero cross-file guards renders the labeled
`no_precedence` element — both are the view-layer conventions
add-graph-views already fixed (D2/D3 of that design); this view inherits
them rather than re-deciding them.

## Risks / Trade-offs

- [Small v1 surface: 4 arrows on the live corpus] → acceptable; the
  contract is the point, and slices exercise the D3 rule immediately.
- [Sequence form invites a message-flow misreading] → label vocabulary
  ("reaches X — T may fire") keeps permission vs message distinct; the
  spec scenarios pin the wording.

## Migration Plan

Additive view; no data migration. Ship behind the normal red-first gate;
spec delta deploys through the dual-format archive recipe (Revision 19)
when implemented.

## Open Questions

- Should intra-file guard chains ever render (a machine's own happy path
  as a self-sequence)? v1: no — the states view already shows it; revisit
  only if a corpus models cross-*machine* intra-file composition.
