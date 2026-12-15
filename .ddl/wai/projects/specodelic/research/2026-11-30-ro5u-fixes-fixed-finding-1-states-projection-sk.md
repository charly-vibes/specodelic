---
tags: [pipeline-run:tdd-ro5-2026-11-30-states-view-dangling-annotation, pipeline-step:fix-review]
---

RO5U-FIXES: fixed finding 1 — states_projection skips empty from/to in states+fan-in insertion; mermaid/dot edge loops skip half-folded transitions (no phantom blank node, no fake edge — verified over /tmp/dangcorp: machine renders s1 alone + dangling annotation edge). Regression assertions added to states_view_annotates_dangling_state_reference. Gates: graph_states_view 6/6, clippy -D warnings 0 errors, clean-corpus render byte-identical.
