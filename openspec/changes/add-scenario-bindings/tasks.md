# Tasks: add-scenario-bindings

## 1. Red — failing tests first

- [ ] 1.1 Parser test: a fixture file with a `### Scenario bindings`
      table parses `scenario_bindings` rows (`id` = slug; given/on/
      asserts/verifies cells; empty cells stay empty); a file without
      the table parses identically to today (zero rows).
- [ ] 1.2 Parser test: `#### Scenario:` headings record their slugs
      (`Spec.scenario_slugs`) under the pinned slugify algorithm.
- [ ] 1.3 Schema test: `canonical()` accepts `scenario_binding` as a
      sixth object; the four morphisms (given→State, on→Transition,
      asserts→State, verifies→Constraint) classify targets; a binding
      cell citing a wrong-kind row is a typing violation naming the
      column.
- [ ] 1.4 Doc-sync test: the format doc's Reference Typing table
      (Revision 23 wording) compares row-for-row equal to `canonical()`
      — the `schema_matches_typing_table` gate stays green.
- [ ] 1.5 Row-shape test: a binding row carrying an undeclared column
      fires `linter.row_shape_closed`; the declared set passes.
- [ ] 1.6 Slug-rule test: binding row whose id matches no heading fires
      `scenario_binding_targets_declared_scenario`; exactly-one-match
      passes; two headings sharing one slug fire once.
- [ ] 1.7 Own-file test: a binding cell citing a row that resolves only
      in another file fires `scenario_binding_refs_own_file`; the
      file-qualified own row passes.
- [ ] 1.8 Lazy test: the 52 table-less corpus files produce zero
      scenario-binding findings; a table-carrying file with violations
      produces exactly the expected ones.
- [ ] 1.9 Corpus test: `spk lint openspec/specs` stays clean with the
      Revision 23 doc + kinds edits in place (the gate the whole change
      must end on).

## 2. Green — implementation

- [ ] 2.1 `src/spec.rs`: `ScenarioBindings` table kind; `Spec.
      scenario_bindings: Vec<Row>`; `Spec.scenario_slugs: Vec<String>`;
      heading capture + row push; links collected with field
      `scenario_bindings`.
- [ ] 2.2 `src/acset/schema.rs`: sixth closed object; four morphisms
      (`source_rule: AppearsOn`, own-file is the rules' beat, typing is
      the table's).
- [ ] 2.3 `src/acset/instance.rs`: scenario_binding rows instantiate;
      `src/acset/doc.rs`: doc reader accepts the new cells.
- [ ] 2.4 `src/lint/row_shape.rs`: `scenario_binding` base fields;
      `src/lint/rules.rs` + `src/lint/mod.rs`: the two rules, lazy over
      `scenario_bindings`.
- [ ] 2.5 `src/guide.rs`: revision constant → 23; schema export carries
      the new rows (quickstart manifest pins update if they snapshot).

## 3. Format corpus (same change, in place)

- [ ] 3.1 `openspec/specs/specodelic/spec.md`: `## Revision 23` heading;
      four Reference Typing rows (extractor-friendly wording); outbound-
      leaf paragraph extension; slug canonicalization paragraph.
- [ ] 3.2 `openspec/specs/kinds/spec.md`: statement five → six; new
      `scenario_binding_row_shape` constraint; Model guards grow; ≥1
      deriving property per new constraint (coverage).
- [ ] 3.3 This change's `specs/linter-scenario_bindings/` delta + layer
      stay the deployment vehicle for the new checker file.

## 4. Gates

- [ ] 4.1 `just test-smart` green on the affected set.
- [ ] 4.2 `just lint-specs` clean (self-hosting: the corpus lints with
      the new binary).
- [ ] 4.3 `just ci` green (fmt, clippy `-D warnings`, tests, release
      build).
- [ ] 4.4 `openspec validate --strict` on the change.
- [ ] 4.5 Archive via `just archive-change id=add-scenario-bindings`
      (companion recipe — the stock archive destroys the layer), then
      `just lint-specs` again over the deployed checker file.
