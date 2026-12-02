# Tasks: add-binding-status-and-h2

## 1. Red — failing tests first

- [ ] 1.1 Parse test (`tests/scenario_bindings.rs`): a six-column
      table (`id | status | given | on | asserts | verifies`) parses
      the `status` cell into `Row::cells`; a five-column table
      without it parses unchanged.
- [ ] 1.2 Rule test: a binding row with `status = "confrimed"` fires
      exactly one `scenario_binding_status_closed` Issue naming the
      row and the value.
- [ ] 1.3 Rule test: `draft` and `confirmed` rows produce zero status
      findings AND zero `row_shape_closed` findings (the declared
      set passes).
- [ ] 1.4 Rule test: an absent status cell produces zero status
      findings (absent ≡ draft).
- [ ] 1.5 Catalog fixture (`fixture_corpus`): a status fixture so
      `catalog_covers_every_rule_the_linter_can_emit` stays true once
      the rule joins `RULE_TABLE`.

## 2. Green — implementation

- [ ] 2.1 `src/lint/row_shape.rs`: `BASE_ROW_FIELDS["scenario_binding"]
      = ["id", "status"]`.
- [ ] 2.2 `src/lint/rules.rs`: the status walk inside
      `lint_scenario_bindings_family` (Issue channel, after the slug
      walk).
- [ ] 2.3 `src/lint/mod.rs`: `RULE_TABLE` entry for
      `scenario_binding_status_closed`; the catalog fixture from 1.5.
- [ ] 2.4 `src/guide.rs`: `FORMAT_REVISION` → `specodelic.md
      Revision 24`.
- [ ] 2.5 Message strings quoting `### Scenario bindings` reworded to
      the heading-agnostic `Scenario bindings` table
      (`src/lint/mod.rs`, `src/lint/rules.rs`, +
      `src/lint/tests/scenario_reconciliation.rs` assertion).
- [ ] 2.6 `src/spec.rs` doc comments: Revision 24 wording (status
      cell + h2 placement).

## 3. Format docs (edited in place per the format-revision precedent)

- [ ] 3.1 `openspec/specs/specodelic/spec.md`: `## Revision 24`
      section (status cell + h2 placement); checker-ownership row
      gains `scenario_binding_status_closed`.
- [ ] 3.2 `openspec/specs/kinds/spec.md`: `scenario_binding_row_shape`
      states {`id`, `status`} + both placements.

## 4. Change artifacts

- [ ] 4.1 Delta + layer sidecar (this change's
      `specs/linter-scenario_bindings/`).
- [ ] 4.2 Contract TOMLs for the three new scenarios
      (`.espectacular/linter-scenario_bindings/`).

## 5. Gates

- [ ] 5.1 `just lint-specs` exit 0 (issues empty).
- [ ] 5.2 `ah check` 0 findings.
- [ ] 5.3 `just lint-deltas` clean over the change tree.
- [ ] 5.4 `just test-smart` + `just ci` green.
- [ ] 5.5 `just scenario-view-gate` byte-stable.

## 6. Corpus adoption (post-archive)

- [ ] 6.1 `just archive-change id=add-binding-status-and-h2`.
- [ ] 6.2 Deployed `linter-scenario_bindings` gains its h2 bindings
      table (18 rows, binding-on-touch); graph-views' 16 rows move to
      `id | status | given | on | asserts | verifies` with
      `confirmed` (wlkt.1's recorded HITL confirmation).
- [ ] 6.3 Re-run 5.1–5.4 on the final corpus state.

## 7. Close

- [ ] 7.1 `spk init --force` refreshes the embedded AGENTS.md block
      (Revision 24); `spk doctor` clean.
- [ ] 7.2 Close specodelic-ebdg + specodelic-kbrg with evidence;
      commit + push.
