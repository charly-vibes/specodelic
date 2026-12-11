---
tags: [pipeline-run:tdd-ro5-2026-12-11-add-requirement-provenance, pipeline-step:green]
---

RED slice 2: command=cargo test --test provenance; expected failure=provenance_bad_refs_are_findings + provenance_self_derived_refs_are_findings fail with exit Some(0) and empty findings (unknown_row/ref_unresolved/self_derived/self_derived_redefined mutants produce no refs findings — the row_unknown/ref_unresolved/self_derived checks do not exist yet); the 4 slice-1 tests pass.
