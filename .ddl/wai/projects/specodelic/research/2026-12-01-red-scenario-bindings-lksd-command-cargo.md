---
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-bindings-lksd, pipeline-step:red]
---

# RED: scenario bindings (lksd)

command = `cargo test --test scenario_bindings`
result = FAILED — 12 failed, 1 passed, each failure for the expected missing behavior (sampled panic: `scenario_bindings: null` — the IR field does not exist yet):
- 4 parser/IR tests (rows via serialized Spec, links field, scenario_slugs, slugify pinning) fail on the absent `scenario_bindings`/`scenario_slugs` keys
- canonical-schema test fails: no sixth object, no four morphisms
- format_doc_and_schema_stay_in_lockstep FAILS — the Revision 23 doc rows already lead the code (the schema_matches_typing_table gate is red exactly as designed: doc first, code follows)
- 4 rule tests fail: slug rule (zero/one/two headings), own-file rule, row_shape (undeclared `status` column), composition (total_refs/typing beat) — the rules do not exist and the table is not parsed
- 1 passes: table_less_corpus_produces_zero_binding_findings — the lazy-regression guard is vacuously green today and must STAY green (marked as such in the file; not RED evidence)

Setup checks: `unwrap_p_or_else` does not exist in tests/common (used unwrap_p/match instead); bindings() borrowed a temporary (owned clone). Test file: tests/scenario_bindings.rs (standalone, specodelic:: lib API + lint_corpus).

