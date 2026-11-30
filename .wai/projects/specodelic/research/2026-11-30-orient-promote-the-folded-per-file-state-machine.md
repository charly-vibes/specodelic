---
tags: [pipeline-run:tdd-ro5-2026-11-30-graph-states-view, pipeline-step:orient]
---

ORIENT: promote the folded per-file state-machine view (scripts/state_view.py, docs-only today) to a first-class spk graph --view states projection in the Rust CLI, following the wiring-view pattern: pure core plus edges/dot/mermaid renderers, violations annotated (D3), no_transitions labeled note, distinct-source fan-in per the specodelic-3xc ruling. Tests red-first in tests/cli/.
