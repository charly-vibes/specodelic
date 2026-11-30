# Change: Add the cross-machine precedence view (`spk graph --view precedence`)

## Why

The corpus composes through guards: 7 of its 313 guard edges reach across
file boundaries, and each is a temporal claim — transition T in file A may
only fire once machine B has entered state S. No existing view renders that
claim as time. The wiring view shows static `satisfies` coupling; the states
view crops at file boundaries (the slice problem, specodelic-szen); the raw
projection renders guards as dotted arrows with no lifelines and no order.
A reviewer asking "in what order can capabilities run, and who is waiting on
whom" — the question the 2026-11-30 corpus-comparison session turned out to
be asking — must reconstruct the answer by hand from three views.

The data is already extracted: cross-file State-target guards are edge rows
plus the target state's position in its own machine's Model. Under D1
(views derive from artifacts alone) a precedence projection is a transform,
not a new extraction. The v1 corpus is small (3 State-guard edges), which is
the right time to fix the contract: the view's value grows with the corpus,
and retrofitting semantics after many corpora depend on them is the
expensive direction.

## What Changes

- `spk graph --view precedence`: a new view over the existing text
  projections, same three-format contract as `--view wiring` (edges TSV,
  dot, mermaid).
  - Lifelines are capability files; each cross-file guard whose target is
    a **State** renders one precedence arrow (mermaid `->>`, dot solid)
    from the target machine to the guarded transition's owning file,
    labeled per the delta's phrase template —
    `reaches <state stem> — <transition> may fire`.
  - Cross-file guards whose target is a **Constraint** render as labeled
    precondition note-frames ("invariant holds"), never as arrows — a
    Constraint citation is always-or-never, not a moment in time; drawing
    it as an arrow would assert an ordering the format does not specify.
  - Guard edges dangling in the rendered corpus render as red-dashed
    annotation elements per D3 (the specodelic-szen rule, same contract
    class as the states view).
- View-selection value set grows by one (`wiring`, `precedence`); no
  change to any existing view's output — the states/wiring/raw projections
  are byte-unchanged.
- Out of scope (named rejections): message-sequence semantics (no actor or
  message vocabulary exists in the Reference Typing table — filing the
  driving corpus case precedes any Schema extension); mining ordering from
  EARS prose (a `derived_views_only` violation by construction).

## Impact

- **Affected specs**: `openspec/specs/graph-views/spec.md` (view-selection
  value set + one new requirement family).
- **Affected code**: `src/graph.rs` (pure projection core + three
  renderers, mirroring the wiring/states pattern), `src/main.rs`
  (one `GraphView` variant).
- **Unaffected**: all existing projections and views byte-for-byte; the
  Reference Typing table; the linter.
