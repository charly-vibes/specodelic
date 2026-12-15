---
tags: [pipeline-run:tdd-ro5-2026-12-11-add-requirement-provenance, pipeline-step:green]
---

FIX-REVIEW RED: command=cargo test --test provenance; 3/17 fail for the review-finding reasons: provenance_path_refs_must_live_under_decisions (derived refs to Cargo.toml + /etc/hosts silently pass — decisions-path restriction missing, major), provenance_model_row_self_derivation_is_a_finding (model-row ref misclassified ref_unresolved), provenance_padded_link_cells_stay_clean (padded [[ id ]] false findings — one_link trim missing); guard test provenance_cold_read_covers_option_n_and_layer_statements passes (shipped behavior, was untested); 14 prior tests green.
