---
tags: [pipeline-run:tdd-ro5-2026-11-30-states-view-dangling-annotation, pipeline-step:green]
---

GREEN: specodelic-szen fixed — GraphReport.dangling_refs (structured DanglingRef{file,anchor,column,target}) populated at both dangling sites (transitions from/to walk + links loop); states renderers annotate dangling refs restricted to machine files (mermaid/dot red-dashed elements anchored to the transition's from-state; TSV dangling:<column> annotation rows). graph_states_view 6/6 incl. two new dangling tests (RED first, confirmed silent-clean failure); clippy -D warnings 0 errors; clean-corpus render byte-identical to pre-fix (/tmp/sv1.txt) — no behavior change where nothing dangles.
