---
reviews: ro5u-review-5ef1a17a05.md
verdict: pass
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-bindings-lksd, pipeline-step:fix-review]
---

# RO5U review — 5ef1a17a05 (scenario bindings, specodelic-lksd)

Reviewer: reviewer subagent, 2026-12-01. Scope: HEAD diff, corpus docs, change specs, pinned slugify reference.

## Findings

- **Critical:** none.
- **High 1:** binding rows pulled into `single_root_reachable`'s scan and their edges into the connectivity graph — contradicts D4; a spec-legal all-empty binding row hard-fails as an orphaned island. Fixed in bd6d53d125 (scan filter + edge skip, RED-first test `an_all_empty_binding_row_is_not_a_reachability_island`).
- **Medium 2:** `vacuous_invariant` RULE_TABLE semantics accidentally truncated to a literal `…` — restored tail (advisory-never-gates + content_advisories pointer).
- **Medium 3:** two never-double-report assertions used bare rule ids that can never match `linter.`-prefixed `rule_id` — prefixed; the composition claim is now actually pinned.
- **Low 4:** `families_composed_equal_the_flat_pass` did not compose `lint_scenario_bindings_family` — added.
- **Low 5:** ambiguous-slug finding named only a count, not the colliding headings (drift vs the change spec's scenario) — `ScenarioLayer.titles` (index-aligned raw headings) added; the ≥2 arm quotes them (RED-first test `an_ambiguous_slug_finding_names_the_colliding_headings`).
- **Low 6:** stale "closed five"/walk-order doc comments in acset/schema.rs and lint/graph.rs — updated to the closed six + D4 note.

## Verdict

All six findings fixed in bd6d53d125; none deferred. Evidence: cargo test 1349 passed / 0 failed; pretender 0.12.0 gate 35 known / 0 new; spk lint openspec 0 issues.

