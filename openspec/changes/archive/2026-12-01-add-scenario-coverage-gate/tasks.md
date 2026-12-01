# Tasks: add-scenario-coverage-gate

## 1. Rules

- [x] 1.1 Shared citation walk in `src/lint/rules.rs`: `cites_own_row`,
  `cited_own_constraints`, `cited_own_transitions`
- [x] 1.2 `scenario_binding_table_absent` — one file-level hint on the
  table-less early-return path
- [x] 1.3 `scenario_binding_unbound_scenario` — one hint per declared
  scenario slug with no binding row, table-carrying files only
- [x] 1.4 `scenario_binding_covers_constraint` — verifies ∩ own-file
  Constraint rows ≠ ∅, naming the scenario slug
- [x] 1.5 `scenario_binding_uninformative` — pinned 5/2 integer
  comparison plus the every-Transition on arm, one advisory per row

## 2. Catalog and meter plumbing

- [x] 2.1 Four RULE_TABLE entries (house-style semantics lines citing
  `openspec/specs/linter-scenario_bindings/spec.md`)
- [x] 2.2 `lint::is_scenario_coverage_hint` classifier
- [x] 2.3 Fixture `demo.sb3` in `fixture_corpus` so the catalog
  coverage test sees the saturation rule emitted

## 3. Tests

- [x] 3.1 New module `src/lint/tests/scenario_coverage.rs` (8 tests,
  RED-first): coverage fires/clean, per-scenario vs file-level hints,
  table-less single hint, saturation fire/clean both arms, channel test
- [x] 3.2 Update `tests/scenario_bindings.rs`
  `table_less_corpus_produces_zero_binding_findings` for the meter
- [x] 3.3 Hint exemptions: conformance matrix `run_case`,
  `fully_mapped_checklist_passes`, differential reach, fuzz, skill
  pack, reference oracle, CLI lint/parse_misc/tlc_observability

## 4. Spec delta (this change)

- [x] 4.1 `specs/linter-scenario_bindings/spec.md` delta
- [x] 4.2 `specs/linter-scenario_bindings/layer.md` sidecar
