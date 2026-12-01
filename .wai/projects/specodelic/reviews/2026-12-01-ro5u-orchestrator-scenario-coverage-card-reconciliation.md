# RO5U review — scenario coverage gate + scenario card + conform reconciliation (orchestrator, 2026-12-01)

Scope: git diff src/ (lint/mod.rs, lint/rules.rs, graph_scenario.rs, graph.rs, commands/corpus.rs, main.rs, acset/instance.rs) + three change deltas. Verdict: PASS — no Critical/High findings; two Medium hardening notes filed as follow-ups.

## Critical
(none)

## High
(none)

## Medium
1. src/lint/mod.rs — CONFORM_RECORDS process-local carrier has no RAII guard. Evidence: set/clear are paired only by convention at main.rs:1457-1460 (capture `code`, clear, return) — correct today on every path including errors, but any future early `return`/`?` between set and clear silently leaks records into later in-process lint runs (library consumers of lint_corpus). Fix: a `ConformRecordsGuard` implementing Drop that restores absence, used at the main.rs call site.
2. src/lint/mod.rs — saturation threshold edge: with 1-2 Constraint rows in a file, ANY single verifies citation is saturating (`distinct_cited * 5 > total * 2` → 1*5 > 2*2). Evidence: RULE_TABLE scenario_binding_uninformative semantics pins this ("small-file behavior follows the same comparison — 1-2 constraint rows make any citation saturating"); it is documented, deterministic, and matches the cite-everything exploit's shape, but it also warns on a lone honest citation in a tiny file. Fix: accepted as pinned v1 semantics; revisit only with rollout data (wlkt.1 meter) — no code change now.

## Low
3. src/lint/mod.rs — is_scenario_coverage_hint hardcodes two rule-id strings duplicating RULE_TABLE keys. Evidence: a rename in RULE_TABLE would leave the exemption silently dead (no compile error). Fix: derive both from consts shared with the table entries.
4. src/graph_scenario.rs:315-319 — strip_prefix(...).unwrap_or(&path) fallback is unreachable (paths all come from collect_toml under root); harmless. No action.

## Cross-cutting checks (evidence)
- Warnings-channel discipline: all seven new rules push report.warnings only; channel test scenario_coverage_findings_never_land_in_issues + reconciliation_findings_never_land_in_issues pin it.
- Exact-match join pinned (near-miss/case tests); parse-level boundary of the card pinned (phantom test on lint-dirty fixture).
- instance.rs fix is symmetric with the other five row kinds (nodes + note_row with shared seen/collisions).
- Determinism: byte-identical rerun tests on the card; sorted BTreeSet layer joins.
