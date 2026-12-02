---
tags: [pipeline-run:tdd-ro5-2026-12-02-add-binding-status-and-h2-revision-24-bindings-status-cell-h2-placement-specodelic-ebdg-specodelic-kbrg, pipeline-step:green]
---

GREEN: smallest changes — (1) row_shape.rs BASE_ROW_FIELDS scenario_binding {id,status}; (2) rules.rs status walk inside lint_scenario_bindings_family (Issue channel; empty cell counts as absent=draft — caught by an_absent_status_passes_as_draft); (3) mod.rs RULE_TABLE entry + sb-status fixture (3 constraints keep citation proportionate) so catalog test stays equal; (4) guide.rs FORMAT_REVISION 24; (5) message strings reworded heading-agnostic + reconciliation assertion updated; (6) spec.rs doc comments. Pre-existing row_shape_rule_fires_on_an_undeclared_column pinned the old contract (status undeclared) — updated exemplar to kind (still undeclared). Evidence: cargo test --test scenario_bindings 20/20; --lib scenario 31/31; catalog 1/1; conformance_matrix 1/1.
