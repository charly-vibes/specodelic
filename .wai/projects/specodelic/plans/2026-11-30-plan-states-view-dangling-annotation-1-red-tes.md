---
tags: [pipeline-run:tdd-ro5-2026-11-30-states-view-dangling-annotation, pipeline-step:plan]
---

PLAN states-view-dangling-annotation: (1) RED: tests in graph_states_view.rs — slice corpus with guard [[absent.row]] and transition to undeclared state; assert states view output annotates both dangling cases (no silent clean). (2) GREEN: GraphReport gains structured dangling refs (dangling_refs: Vec<DanglingRef{file,anchor,column,target,message}>), populated at both dangling sites; states renderers filter to machine files, render red-dashed annotations + TSV rows. (3) re-verify: full-corpus render byte-identical (corpus is total_refs-clean), clippy, test-smart.
