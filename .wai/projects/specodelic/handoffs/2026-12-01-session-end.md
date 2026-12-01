---
date: 2026-12-01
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
?? .wai/pipeline-runs/tdd-ro5-2026-12-01-scenario-coverage-gate-specodelic-pxjn-three-advisory-rules-in-the-scenario-bindings-family.yml
?? .wai/projects/specodelic/designs/2026-12-01-a950-cross-note-graph-scenario-rs-graph-rs-visi.md
?? .wai/projects/specodelic/designs/2026-12-01-clippy-d-warnings-fix-ups-across-the-union-of-lan.md
?? .wai/projects/specodelic/designs/2026-12-01-green-adjacent-enabling-edit-in-current-green-step.md
?? .wai/projects/specodelic/designs/2026-12-01-green-final-full-tree-cargo-test-1387-passed-0.md
?? .wai/projects/specodelic/designs/2026-12-01-green-scenario-coverage-8-8-lib-481-481-tes.md
?? .wai/projects/specodelic/designs/2026-12-01-green-step-1-edit-src-lint-rules-rs-pxjn-consts.md
?? .wai/projects/specodelic/designs/2026-12-01-refactor-none-required-green-surface-landed-cli.md
?? .wai/projects/specodelic/designs/2026-12-01-vkxv-conform-reconciliation-production-edit-reco.md
?? .wai/projects/specodelic/plans/2026-12-01-plan-pxjn-red-first-new-test-module-src-lint-te.md
?? .wai/projects/specodelic/research/2026-12-01-green-evidence-narrow-cargo-test-lib-lint-test.md
?? .wai/projects/specodelic/research/2026-12-01-orient-specodelic-pxjn-scenario-coverage-gate-t.md
?? .wai/projects/specodelic/research/2026-12-01-quality-ledger-scenario-coverage-gate-pxjn-202.md
?? .wai/projects/specodelic/research/2026-12-01-red-command-cargo-test-lib-lint-tests-scenari.md
?? .wai/projects/specodelic/research/2026-12-01-ro5u-fixes-medium-1-fixed-conformrecordsguard.md
?? .wai/projects/specodelic/research/2026-12-01-ro5u-fixes-pxjn-high-1-fixed-new-pub-fn-lint-r.md
?? .wai/projects/specodelic/research/2026-12-01-ro5u-review-of-specodelic-pxjn-scenario-coverage-2.md
?? .wai/projects/specodelic/research/2026-12-01-ro5u-review-of-specodelic-pxjn-scenario-coverage.md
?? .wai/projects/specodelic/reviews/2026-12-01-ro5u-orchestrator-scenario-coverage-card-reconciliation.md
?? .wai/projects/specodelic/reviews/2026-12-01-ro5u-review-of-specodelic-pxjn-scenario-coverage.md
?? .wai/projects/specodelic/reviews/2026-12-01-test-review-body.md
?? .wai/resources/pipelines/.last-run
```

### open_issues

```
○ specodelic-an79 P1 Research: shift-left ledger — does spec-first discipline reduce back/forth?
○ specodelic-i9th P2 [change] add-kani-proof-harnesses: Kani proof harnesses for verdict-deciding internals
○ specodelic-iao8 P2 [bug] wai binary reinstalls pretender UNPINNED (cargo install pretender), clobbering the repo's 0.10.0 pin
○ specodelic-ibbx P2 [bug] verify/model-check scratch accumulates ~10G per full-suite run in /tmp/specodelic-verify
○ specodelic-tf84 P2 decide: corpus-lint cache design for the artifact gate — a check run now costs a corpus-wide lint
○ specodelic-v64i P2 Fleet compliance: bd-hooks chaining in lefthook + root CHANGELOG.md
○ specodelic-xoz7 P2 pretender 0.12.0 gate: a new linted-language file makes the gate summary attribute the NEW verdict to an unrelated fingerprint
○ specodelic-xw6j P2 Trim the update-check TLS stack from the release binary (~-2.9 MB)
○ specodelic-0xnd P3 import acset.generic as openspec change — schema-parametric incidence core, benchmark-first (external handoff, at/arltificial/renzi)
○ specodelic-20q3 P3 Oracle-validity probes for espectacular contract tests — a green contract test proves scenarios, not that tests would notice a violation (vacuous-pass check)
○ specodelic-2a2g P3 demonstrate staleness on a real evidence pair across one revision (scope A, decision 2026-11-18 section 5.1.3)
○ specodelic-2fp1 P3 docs: preservation recipe — conform twice + verdict diff (simplification review)
○ specodelic-30s5 P3 origin field — authoring-lineage annotation syntax (reserved trigger, add-evidence-record-axes)
○ specodelic-3x5l P3 [parent] W3C projections — DECOMPOSED: schedule the .1/.2/.3 children, never this ticket
├── ○ specodelic-3x5l.1 P2 Turtle graph emission — spk graph --format turtle emits the typed reference graph as RDF triples
├── ○ specodelic-3x5l.2 P2 SCXML compile target — spk compile --format scxml emits valid SCXML 1.0 from the Model section
└── ○ specodelic-3x5l.3 P2 SHACL severity vocabulary + asserts/verifies predicate emission
○ specodelic-5tm7 P3 experiment E3: composition — state growth inlined vs hand-factored
○ specodelic-7e7b P3 decide: meter spk orchestrate wall-clock before changed-scoping work
○ specodelic-b3nv P3 warrant probe: seeded-defect replay on one module — do the tool's drift classes change when known defects are injected? (decision 2026-11-18 section 5.1.5, optional)
○ specodelic-c9x7 P3 discuss: stable requirement-ID headings as downstream coverage anchor (Rev 18/19 post-mortem)
○ specodelic-cgfm P3 chore: backlog hygiene — 39 open issues missing template sections, 42 stale 14+ days, orphans heuristic false-positives
○ specodelic-dsyk P3 Requirement ids + requirement-scoped scenario coverage (format revision follow-up)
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
○ specodelic-wlkt P3 [parent] Rollout: annotations + workflow wiring — DECOMPOSED: schedule wlkt.1/.2
├── ○ specodelic-wlkt.1 P2 Rollout wave 1: annotate graph-views' 29 scenarios with bindings (human-confirmed)
└── ○ specodelic-wlkt.2 P2 Rollout wave 2: workflow wiring + binding-on-touch policy (just recipe, docs, second wave)
○ specodelic-yfib P3 binding_kind consumer — check reading sidecar bindings (reserved trigger, add-evidence-record-axes)
○ specodelic-mngq P4 [bug] investigate ah auto-report issue #12: exit-1 error report with no error text (gh-12)

--------------------------------------------------------------------------------
Total: 45 issues (45 open, 0 in progress)

Status: ○ open  ◐ in_progress  ● blocked  ✓ closed  ❄ deferred
Priority: P0–P4 (label only; not a status icon)
```

