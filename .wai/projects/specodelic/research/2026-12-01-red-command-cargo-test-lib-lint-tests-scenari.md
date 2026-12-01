---
tags: [pipeline-run:tdd-ro5-2026-12-01-scenario-coverage-gate-specodelic-pxjn-three-advisory-rules-in-the-scenario-bindings-family, pipeline-step:red]
---

RED: command=cargo test --lib lint::tests::scenario_coverage expected failure=6 of 8 fail — missing scenario_binding_covers_constraint / unbound_scenario / table_absent / uninformative warnings (2 vacuous clean-arms pass). Failure is the missing behavior, not setup.
