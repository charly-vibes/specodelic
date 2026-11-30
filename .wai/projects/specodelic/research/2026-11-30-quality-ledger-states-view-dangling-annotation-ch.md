---
tags: [pipeline-run:tdd-ro5-2026-11-30-states-view-dangling-annotation, pipeline-step:quality-ledger]
---

QUALITY LEDGER states-view-dangling-annotation. Changed: src/graph.rs (DanglingRef struct + GraphReport.dangling_refs, populated at both dangling sites; states renderers annotate dangling refs; states_projection skips empty endpoints; renderers skip half-folded edges), src/human.rs (initializer fields + test import), tests/cli/graph_states_view.rs (two new RED-first dangling tests + no-phantom assertions). Verified: graph_states_view 6/6; clippy -D warnings 0 errors; cargo fmt applied; clean-corpus --view states render byte-identical to pre-fix; just test-smart affected selection passed. Review: RO5U pass 1 found the phantom-node defect (HIGH), fixed and pinned by regression assertions. Closes specodelic-szen.
