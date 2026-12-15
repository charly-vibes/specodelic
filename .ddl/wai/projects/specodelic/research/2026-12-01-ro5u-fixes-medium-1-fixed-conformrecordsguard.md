---
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-coverage-gate-specodelic-pxjn-three-advisory-rules-in-the-scenario-bindings-family, pipeline-step:fix-review]
---

RO5U-FIXES: Medium 1 fixed — ConformRecordsGuard (Drop restores absence) returned by set_conform_records; main.rs holds it across cmd_lint (src/lint/mod.rs, src/main.rs:1457). Low 3 fixed — SCENARIO_COVERAGE_HINT_RULES single source + drift test the_hint_rule_consts_resolve_in_the_rule_table (17/17 scenario tests green, clippy -D warnings 0). Medium 2 DEFERRED with reason: 40% threshold small-file behavior is pinned v1 semantics in RULE_TABLE — documented, deterministic, revisit only with wlkt.1 rollout data. Low 4 tracked in review text (unreachable fallback, no action).
