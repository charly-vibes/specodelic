---
tags: [pipeline-run:tdd-ro5-2026-11-30-precedence-view, pipeline-step:fix-review]
---

RO5U-FIXES: fixed both review findings — frames dedup by (guarded_file, target) in mermaid and dot (live corpus: 2 frames, delta pin holds); empty-case mermaid now declares 'participant none as no_precedence' + note over it (valid syntax). Fixture extended to 2 constraint-guarded transitions to pin the dedup. Verified: graph_precedence_view 4/4, graph_states_view 6/6, clippy 0 errors, live render deterministic, states view byte-unchanged, test-smart passed.
