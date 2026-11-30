# Change: Backfill the states view into the graph-views spec

## Why

`spk graph --view states` shipped (folded per-file state-machine
projection, tests/cli/graph_states_view.rs 6/6) before its spec surface
landed — the CLI help names it, the tests pin it, but
`openspec/specs/graph-views/spec.md`'s view-selection value set and
requirements do not (specodelic-kl1o). A spec surface that only exists in
code and help text is exactly the drift the graph-views family exists to
prevent. This change is a backfill of shipped behavior, not new behavior:
every requirement below is already pinned by a shipped test.

## What Changes

- `openspec/specs/graph-views/spec.md` gains four requirement families:
  1. Folded per-file state-machine view (one labeled solid edge per
     transition, guards as parenthesized label annotations, one subgraph
     per owning file, canonical ids).
  2. Distinct-source fan-in — the specodelic-3xc ruling: `(fan-in N)`
     suffix counts DISTINCT source transitions; a self-loop counts once.
  3. Violations and dangling references annotate, never silently clean
     (D3; the specodelic-szen contract class — half-folded transitions
     draw no edge and no phantom state).
  4. Empty and deterministic projection — `no_states` note, exit 0,
     byte-identical re-runs, `exit_code_mapping` inheritance.
- View-selection value set grows by `states`.
- No behavior change: the delta restates shipped, tested behavior.

## Impact

- **Affected specs**: `openspec/specs/graph-views/spec.md` only.
- **Affected code**: none.
- **Deploy order**: this change blocks add-precedence-view's delta
  (specodelic-2jwb) — archive first so the graph-views spec merge is
  single-pass; both layers carry the identical `process_lifecycle` row.
