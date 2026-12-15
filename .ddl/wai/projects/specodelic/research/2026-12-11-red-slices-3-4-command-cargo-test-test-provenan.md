---
tags: [pipeline-run:tdd-ro5-2026-12-11-add-requirement-provenance, pipeline-step:green]
---

RED slices 3+4: command=cargo test --test provenance against slice-2-green HEAD. Slice 3 red: provenance_paraphrased_quotes_are_findings + provenance_intent_rows_must_be_stated fail exit Some(0)/zero findings (quote check + intent-row check absent); provenance_quote_across_linebreak_passes passes vacuously (normalization guard, documented). Slice 4 red: provenance_assumed_rows_are_listed_per_layer (clean case) + provenance_leftover_reference_warns_without_failing fail — advisories array is [] (assumed + unresolved_reference checks absent); fully_listed case passes vacuously. Fixture amendment: clean table gained stated row demo.prov.layer.model.confirmed so unlisted = exactly p1 + held (tasks 0.1/4.1); applied to all mutant copies, single-deviation property preserved.
