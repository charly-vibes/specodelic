---
tags: [pipeline-run:tdd-ro5-2026-11-30-precedence-view, pipeline-step:quality-ledger]
---

QUALITY LEDGER precedence-view. Changed: src/graph.rs (PrecedenceRelation + precedence_projection core; precedence_tsv/dot/mermaid renderers; NO_PRECEDENCE_NOTE; precedence_participant sanitization; frames dedup by (guarded_file,target); DanglingRef column now edge-kind spelling via ResolvedLink::Dangling.kind), src/main.rs (GraphView::Precedence + dispatch), tests/cli/graph_precedence_view.rs (4 contract tests, red-first), tests/cli/main.rs (mod). Verified: graph_precedence_view 4/4; graph_states_view 6/6; clippy -D warnings 0; live-corpus precedence render deterministic with exactly 3 arrows + 2 deduped frames; states view byte-unchanged; just test-smart passed. Implements specodelic-2jwb per openspec/changes/add-precedence-view.
