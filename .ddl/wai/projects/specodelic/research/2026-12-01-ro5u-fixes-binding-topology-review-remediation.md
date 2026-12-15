---
tags: [pipeline-run:tdd-ro5-2026-12-01-binding-topology-view-hh64, pipeline-step:fix-review]
---

# RO5U-FIXES: binding topology review remediation

All Critical/High/Medium findings fixed; Low deferred (cheap but blocked by the 300-line script ratchet — tracked here instead):
- CORR-001 (Critical) FIXED: labels now ride view_common.mermaid_escape (same contract as src/graph.rs) in _node_lines and the hub table; annotation appends after escaping. Regression test test_labels_escape_arbitrary_contract_text pins the quote-payload case.
- CORR-002 (High) FIXED differently than proposed — the review's probe premise was wrong for the live corpus: 15 scenario slugs legitimately recur across domains (pack scenarios), so refusing duplicates would fail the live corpus. Real cure: scenario node identity is the CONTRACT FILE (relative path), duplicate-slug labels disambiguate with the path; nothing merges, nothing refuses. Test renamed test_duplicate_ids_render_as_distinct_nodes. Consequence: distinct bindings over the live corpus = 791 = raw entries (the earlier 773/18-duplicate split was itself a slug-join artifact); hub list unchanged (corpus_passes_reference_oracle 30 still tops it).
- EDGE-001 (Medium) FIXED: config.toml exclusion is root-only (p != root / CONFIG_NAME); a sub-directory contract named config.toml is a contract. Test test_subdir_config_toml_is_a_contract_not_skipped.
- EDGE-002 (Medium) FIXED: load_contract wraps UnicodeDecodeError/OSError into the labeled artifact_invalid refusal. Test test_unreadable_contract_file_is_labeled_refusal.
- EXCL-001 (Medium) FIXED: _hub_keys(proj) is the single source of the hub threshold+order for the render's table, the node annotations and the envelope's hub_tests.
- CLAR-001 (Low) DEFERRED: proj stays a dict — a dataclass would fit only by fighting the 300-line script-role ratchet; revisit if the module is promoted out of scripts/.

Verification after fixes: unittest scripts suite 264/264 OK; pretender check → 35 known (baselined), 0 new (binding_topology.py project() cyclomatic 11 = advisory yellow only); cargo test --test pretender_gate 4 passed; live-corpus render byte-identical across two runs; envelope 687 scenarios / 398 tests / 791 bindings / 14 hubs (the count rose from 13: slug-join merging had undercounted fan-out; per-file counting is the correct one).

