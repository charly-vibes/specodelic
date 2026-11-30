---
date: 2026-11-30
project: specodelic
phase: design
---

# Session Handoff

## What Was Done

<!-- Summary of completed work -->

## Key Decisions

<!-- Decisions made and rationale -->

## Gotchas & Surprises

<!-- What behaved unexpectedly? Non-obvious requirements? Hidden dependencies? -->

## What Took Longer Than Expected

<!-- Steps that needed multiple attempts. Commands that failed before the right one. -->

## Open Questions

<!-- Unresolved questions -->

## Next Steps

<!-- Prioritized list of what to do next -->

## Context

### git_status

```
 M src/acset/instance.rs
?? .wai/pipeline-runs/tdd-ro5-2026-11-30-precedence-view.yml
?? .wai/projects/specodelic/designs/2026-11-30-refactor-none-precedence-projection-reuses-owni.md
?? .wai/projects/specodelic/plans/2026-11-30-plan-precedence-view-1-red-tests-graph-preceden-2.md
?? .wai/projects/specodelic/plans/2026-11-30-plan-precedence-view-1-red-tests-graph-preceden.md
?? .wai/projects/specodelic/research/2026-11-30-green-cargo-test-test-cli-graph-precedence-view.md
?? .wai/projects/specodelic/research/2026-11-30-orient-implement-specodelic-2jwb-per-openspec-cha.md
?? .wai/projects/specodelic/research/2026-11-30-quality-ledger-precedence-view-changed-src-graph.md
?? .wai/projects/specodelic/research/2026-11-30-red-cargo-test-test-cli-graph-precedence-view.md
?? .wai/projects/specodelic/research/2026-11-30-ro5u-fixes-fixed-both-review-findings-frames-de.md
?? .wai/resources/pipelines/.last-run
```

### open_issues

```
○ specodelic-47gw P1 [epic] Adopt kaya: research record as the single source of truth
├── ○ specodelic-47gw.1 P1 Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally
├── ○ specodelic-47gw.5 P1 kaya record gates: hooks, CI parity, record-lag
├── ○ specodelic-47gw.6 P1 kaya publication: generated dossier in docs + link check
└── ○ specodelic-47gw.7 P1 kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement
○ specodelic-an79 P1 Research: shift-left ledger — does spec-first discipline reduce back/forth?
○ specodelic-i9th P2 [change] add-kani-proof-harnesses: Kani proof harnesses for verdict-deciding internals
○ specodelic-iao8 P2 [bug] wai binary reinstalls pretender UNPINNED (cargo install pretender), clobbering the repo's 0.10.0 pin
○ specodelic-tf84 P2 decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint
○ specodelic-v64i P2 Fleet compliance: bd-hooks chaining in lefthook + root CHANGELOG.md
○ specodelic-xoz7 P2 pretender 0.12.0 gate: a new linted-language file makes the gate summary attribute the NEW verdict to an unrelated fingerprint
○ specodelic-0xnd P3 import acset.generic as openspec change — schema-parametric incidence core, benchmark-first (external handoff, at/arltificial/renzi)
○ specodelic-20q3 P3 Oracle-validity probes for espectacular contract tests — a green contract test proves scenarios, not that tests would notice a violation (vacuous-pass check)
○ specodelic-2a2g P3 demonstrate staleness on a real evidence pair across one revision (scope A, decision 2026-11-18 section 5.1.3)
○ specodelic-2fp1 P3 docs: preservation recipe — conform twice + verdict diff (simplification review)
○ specodelic-30s5 P3 origin field — authoring-lineage annotation syntax (reserved trigger, add-evidence-record-axes)
○ specodelic-5tm7 P3 experiment E3: composition — state growth inlined vs hand-factored
○ specodelic-7e7b P3 decide: meter spk orchestrate wall-clock before changed-scoping work
○ specodelic-b3nv P3 warrant probe: seeded-defect replay on one module — do the tool's drift classes change when known defects are injected? (decision 2026-11-18 section 5.1.5, optional)
○ specodelic-cgfm P3 chore: backlog hygiene — 39 open issues missing template sections, 42 stale 14+ days, orphans heuristic false-positives
○ specodelic-f046 P3 docs: detection-class table + ladder empirical cross-link (catitas C2+C3)
○ specodelic-f4c6 P3 [bug] pretender 0.12.0 metric quirks: >= boundary reds at the limit (excessive_fields, bool_cluster) and unwrap-density counts unwrap_or* idiom
○ specodelic-fem0 P3 docs: kata-workflow page + FAQ entries (catitas C4+C5)
○ specodelic-g1h8 P3 Parked: Wild contract-bridge experiment (design-substrate report §11)
○ specodelic-glbv P3 verify: routed _props.rs path and end-to-end duplicate-stem verify are untested
○ specodelic-igh6 P3 paired-attempt experiment: next comparable feature tickets run one spec-first, one straight-to-implementation (an79 follow-through)
○ specodelic-izsx P3 experiment E1: law substitution — does law_cases pressure simplify without detection loss
○ specodelic-j64w P3 [bug] openspec: add-py/add-ts fragment-emission deltas carry a MODIFIED header absent from the deployed compile spec
○ specodelic-jwjj P3 extract rust generator-strategy half into its own demand-gated change proposal (l8wp decision a)
○ specodelic-l54a P3 docs: per-file ASCII state-machine views — unblocked by gently-hpd closure
○ specodelic-m69q P3 docs: document single-input generator limitation (catitas A6-doc-half)
○ specodelic-mmwd P3 measure: publish the corpus-lint wall clock (the number the cache decision needs)
○ specodelic-mn77 P3 inconclusive producer — verdict for a run that executes and cannot decide (reserved trigger, add-evidence-record-axes)
○ specodelic-pjyn P3 experiment E4: vacuity-guided elimination on the study's final models
○ specodelic-qz7c P3 claim reasons: composed counterexample shapes still carry none
○ specodelic-uyfi P3 docs: bowling head-to-head evidence case study (catitas C1)
○ specodelic-w6t1 P3 a check run over an unchanged corpus no longer re-lints the whole corpus (corpus-lint cache for the artifact gate)
○ specodelic-yfib P3 binding_kind consumer — check reading sidecar bindings (reserved trigger, add-evidence-record-axes)
○ specodelic-mngq P4 [bug] investigate ah auto-report issue #12: exit-1 error report with no error text (gh-12)

--------------------------------------------------------------------------------
Total: 39 issues (39 open, 0 in progress)

Status: ○ open  ◐ in_progress  ● blocked  ✓ closed  ❄ deferred
Priority: P0–P4 (label only; not a status icon)
```

