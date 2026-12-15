---
tags: [pipeline-run:tdd-ro5-2026-11-30-specodelic-odru-observe-the-39-unobserved-effect-constraints-errors-hub-intra-file-observers, pipeline-step:refactor]
---

REFACTOR: none — the change is three corpus-observable rows per observer site plus one hub cell and one test-fixture correction; nothing duplicated to extract, no behavior expansion. Tidy-first was applied by design: the observer constraints reuse existing rows (errors.single_labeled_failure, check.exit_contract, parse.C-parse-envelope) rather than inventing per-file restatements, per refactor.md's recorded anti-slop decision.
