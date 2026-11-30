---
tags: [pipeline-run:tdd-ro5-2026-11-30-states-view-dangling-annotation, pipeline-step:red]
---

RED: cargo test --test cli graph_states_view — states_view_annotates_dangling_guard and states_view_annotates_dangling_state_reference fail on missing 'dangling' annotation (silent-clean output); the 4 pre-existing tests stay green. Failure is the missing behavior, not setup.
