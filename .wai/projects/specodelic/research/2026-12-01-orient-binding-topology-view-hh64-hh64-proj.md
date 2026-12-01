---
tags: [pipeline-run:tdd-ro5-2026-12-01-binding-topology-view-hh64, pipeline-step:orient]
---

# ORIENT: binding topology view (hh64)

hh64: project the scenario→test bipartite graph from the `.espectacular` contract TOMLs.

Live corpus scan 2026-12-01: 687 contract files, 396 distinct tests (keyed runner+flags/command), 791 raw test entries → 773 distinct (scenario,test) pairs (18 duplicate entries within contracts), all status=active, 0 superseded. Hubs: cargo corpus_passes_reference_oracle 30, error_contract_rows_are_published 28, model_check_reports_no_counterexample_after_compile 22, counterexample_claim_travels_the_whole_chain 18.

Design: scripts/ D1 prototype precedent (state_view.py + graph_views.py CLI, view_common shared helpers, *_cases.py unittest fixtures); render deterministic mermaid (hub `(fan-out N)` annotations + sorted hub comment table, CLRT-001) plus `--json` genesis envelope whose `hub_tests` list IS the probe order for specodelic-20q3. Implementation home (ah upstream vs spk export) stays open; the projection consumes contracts directly so semantics are home-independent. Ticket specodelic-hh64 claimed.

