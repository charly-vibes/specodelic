---
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-bindings-lksd, pipeline-step:orient]
---

# ORIENT: scenario bindings (lksd)

Claimed specodelic-lksd (P2, core of the scenario-bindings initiative). Full design note re-read (2026-12-01-scenario-bindings-w3c-design.md). Change proposal written FIRST per repo workflow (openspec/changes/add-scenario-bindings: proposal/design/tasks + linter-scenario_bindings delta+layer, openspec validate --strict ✓), then code under this tdd-ro5 run.

Codebase facts established (file:line): parse_str state machine (src/spec.rs:216) — TableKind enum + SectionCtx::on_h2/on_h3 dispatch; push_table_row requires an `id` cell (src/spec.rs:377) → binding rows use `id` = slug (design D1; deviation from the sketch's `scenario` header, recorded). total_refs iterates spec.links generically (src/lint/graph.rs:594) and ref_kind_compatible dispatches off the Schema-as-data — new cells get resolution+typing for free; the OWN-FILE restriction needs its own rule (design D3). canonical() morphisms are the typing table as data (src/acset/schema.rs:188); acset/doc.rs extracts the doc table verbatim (schema_matches_typing_table compares row-for-row). CLOSED_OBJECTS:5 grows to 6 (append_only under Revision 23). row_shape BASE_ROW_FIELDS gains scenario_binding:{id}. Espectacular's slugify (espectacular/src/openspec.rs:19) pinned verbatim as THE canonicalization.

Corpus edits landed: specodelic/spec.md (4 typing rows, leaf-paragraph extension, Revision 23), kinds/spec.md (statement six objects, scenario_binding_row_shape, guards+disjunct, 2 units, Revision 8), graph/spec.md (total_extraction enumeration + Notes). Change doc added to the wai ledger.

