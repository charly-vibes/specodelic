---
tags: [pipeline-run:tdd-ro5-2026-12-02-add-binding-status-and-h2-revision-24-bindings-status-cell-h2-placement-specodelic-ebdg-specodelic-kbrg, pipeline-step:red]
---

RED: command=cargo test --test scenario_bindings status. Failures: a_status_cell_parses_into_the_row_cells + closed_statuses_pass -> linter.row_shape_closed 'scenario_binding row carries the field status, which the scenario_binding row shape does not declare' (fields exactly {asserts, given, id, on, verifies}); status_rule_fires_on_a_value_outside_the_vocabulary -> left:0 right:1 (rule does not exist). an_absent_status_passes_as_draft passes pre-change (absent cell trivially clean - guard test). Failure mode is the expected missing behavior, not setup breakage.
