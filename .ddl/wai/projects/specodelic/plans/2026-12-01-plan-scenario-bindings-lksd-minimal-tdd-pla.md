---
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-bindings-lksd, pipeline-step:orient]
---

# PLAN: scenario bindings (lksd) — minimal TDD plan

Desired behavior: a `### Scenario bindings` table parses into Spec.scenario_bindings rows (id=slug, cells given/on/asserts/verifies, links field="scenario_bindings"); `#### Scenario:` headings record slugs; the Schema grows the sixth object + 4 morphisms; row_shape accepts {id}+4 columns; two new lint rules (scenario_binding_targets_declared_scenario, scenario_binding_refs_own_file) walk lazily; FORMAT_REVISION 22→23.

Test cases (Rust, mirroring repo conventions — fixtures in src/fixtures/specs.rs + tests/cli):
1. parse: table → rows + links; table-less file unchanged; heading slugs captured (slugify pinned cases).
2. canonical: 6 objects; typing classification per column; wrong-kind target → violation naming column.
3. schema_matches_typing_table: doc (Revision 23 wording) == canonical (gate green).
4. row_shape: undeclared column fires; declared set lints clean.
5. slug rule: zero/one/two heading matches → fire once / pass / fire once.
6. own-file rule: foreign target fires; own target passes; dangling stays total_refs' beat.
7. lazy: 52 corpus files zero binding findings; fixture with table + violations → exactly N.
8. corpus: `spk lint openspec/specs` clean end-to-end (coverage, single_root, observability, ears…).

Narrow command: `cargo test --lib acset::schema` / targeted test names; full: `just test-smart` then `just ci`.

Files: src/spec.rs, src/acset/{schema,instance,doc}.rs, src/lint/{row_shape,rules,mod,graph}.rs, src/guide.rs (FORMAT_REVISION), src/fixtures/specs.rs, tests/cli/*.
Out of scope: pxjn coverage/hint, a950 view, 3x5l projections, cross-file bindings, event column.

