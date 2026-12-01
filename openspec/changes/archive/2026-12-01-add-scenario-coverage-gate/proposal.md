# Change: Add the scenario coverage gate — three advisory rules (ticket specodelic-pxjn)

## Why

Revision 23 (specodelic-lksd) gave the format a structured scenario→model
binding table and two labeled rules, but nothing answers the coverage
question: does a bound scenario actually claim compliance against its
file's Constraints? Day 0 the corpus has zero binding tables, so the
labeled rules never fire and adoption has no meter. Coverage must stay
advisory while adoption is per file — gating before there is data would
fail the whole corpus for not having adopted a feature yet.

## What Changes

Three new rules in the existing `linter-scenario_bindings` family
(`lint_scenario_bindings_family`), all deterministic, all on the
warnings channel (exit 0), never in `issues`:

- **`scenario_binding_covers_constraint`** — for each binding row in a
  file that carries the table: the `verifies` cell must cite at least
  one Constraint row of the row's own file. **FILE-SCOPED v1 — pinned,
  do not widen.** Anti-goal (quoted): *citing unrelated constraints
  merely to silence this advisory is NOT a pass* — file-scope precision
  is a known accepted v1 weakness; the requirement-scoped upgrade is
  ticket specodelic-dsyk.
- **`scenario_binding_unbound_scenario` / `scenario_binding_table_absent`**
  — the rollout meter. In a file WITH the table: every
  `#### Scenario:` heading whose slug has no binding row gets exactly
  one per-scenario hint. A file with NO table gets exactly ONE
  file-level hint — this deliberately ends lksd's zero-findings day 0.
  The warnings channel keeps exit 0 and the lint baseline gate green
  (it reads `issues` only). Callers whose contract is "this surface
  adds no findings of its own" (checklist pass, generated corpora, the
  conformance matrix) exempt exactly these two hint rule ids via
  `lint::is_scenario_coverage_hint` — never the labeled rules or the
  advisories, which only fire where a table lives.
- **`scenario_binding_uninformative`** — the saturation guard. A
  binding whose `verifies` cell cites MORE than 40% of the file's
  Constraint rows, or whose `on` cell cites EVERY declared Transition
  of the file's Model, checks nothing. The threshold is a named const
  pair (`UNINFORMATIVE_VERIFIES_NUMERATOR/DENOMINATOR` = 5/2) and the
  exact comparison is pinned integer arithmetic:
  `distinct_cited * 5 > total * 2` — never floats. Small-file behavior
  follows from the same comparison and is pinned here: a file with 1–2
  Constraint rows makes ANY own-constraint citation saturating; from 3
  rows on a single citation is clean. The on arm requires a non-empty
  Model (an empty `on` cell never fires) and both arms together fire
  ONE advisory per row. The guard shares the binding walk with the
  coverage rule (`cited_own_constraints` / `cited_own_transitions`).

The citation join is ONE helper (`cites_own_row`): a target cites an
own-file row when it is bare (`row`), file-qualified
(`<intent-id>.row`), or a member of either. Both rules walk lazily and
keep the family's composition contract — resolution and target-kind
stay `total_refs`/`ref_kind_compatible`'s beat.

## Impact

- Specs: `openspec/specs/linter-scenario_bindings/spec.md` (via this
  change's delta + `just archive-change`).
- Code: `src/lint/rules.rs` (the three rules + shared walk),
  `src/lint/mod.rs` (four RULE_TABLE entries,
  `is_scenario_coverage_hint`, fixture sb3), `src/lint/tests/scenario_coverage.rs`
  (new test module), and the hint-exemption updates in the test
  surfaces whose contracts said "zero warnings" (conformance matrix,
  differential reach, fuzz, skill pack, reference oracle, CLI lint).
- Consumers unchanged: warnings never trip the strict baseline gate or
  the orchestrator's checker verdicts.
