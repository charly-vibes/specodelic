---
reviews: 2026-12-01-ro5u-review-of-specodelic-pxjn-scenario-coverage.md
verdict: pass
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-coverage-gate-specodelic-pxjn-three-advisory-rules-in-the-scenario-bindings-family, pipeline-step:fix-review]
---

RO5U review of specodelic-pxjn (scenario coverage gate) — scope: src/lint/rules.rs pxjn additions, src/lint/mod.rs (RULE_TABLE, is_scenario_coverage_hint, sb3 fixture), src/lint/tests/scenario_coverage.rs, openspec/changes/add-scenario-coverage-gate/, hint-exemption call sites.

CRITICAL: none.

HIGH:
1. src/lint/mod.rs referential_findings(): the engine-side entry builds a Report, calls lint_scenario_bindings_family (which now pushes report.warnings), then returns report.issues — pxjn findings are silently dropped on that path, so orchestrate.rs's checker entry and the envelope can disagree about what fired. Evidence: fn body returns report.issues only; family is advisory-by-contract. Concrete fix: return the Report (or add referential_findings_with_warnings) so run_lint_stage can surface them on the stage's warnings; defer the signature change to Main if out of scope. Not a correctness bug (advisories never gate).

MEDIUM:
2. src/lint/rules.rs cited_own_constraints/cited_own_transitions: O(links x rows) scans per binding row via inner find; fine at file scale (corpus files are hundreds of rows) but quadratic in the worst case. Concrete fix if ever needed: precompute a per-file set of constraint-id prefixes once per file instead of per link.
3. tests/cli/lint.rs lint_corpus_is_fully_clean: the pinned files_linted count (51) will drift again at the next archive; the count is re-pinned per companion landing. Concrete fix: derive the count from the tree (walk openspec/specs) or move the pin into a generated fixture, so archives stop editing this assert.

LOW:
4. src/lint/rules.rs also carries a peer's concurrent working-diff additions (crate::conform::ScenarioTrace import + specodelic-vkxv reconciliation pass) inside the same file — not pxjn's; reviewed by its owner.
5. Message strings embed the ticket id (specodelic-pxjn); consistent with house style, no action.

Pins verified in-code: 5/2 integer comparison (named consts), strict >40%, on-arm requires a non-empty Model, one advisory per row when both arms fire, table-less => exactly one hint, warnings-only (channel test asserts failures()==0). cargo fmt clean; full-tree cargo test 1387 passed / 0 failed, twice.

