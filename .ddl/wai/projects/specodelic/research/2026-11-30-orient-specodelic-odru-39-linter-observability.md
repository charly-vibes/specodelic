---
tags: [pipeline-run:tdd-ro5-2026-11-30-specodelic-odru-observe-the-39-unobserved-effect-constraints-errors-hub-intra-file-observers, pipeline-step:orient]
---

ORIENT: specodelic-odru — 39 linter.observability warnings (effect constraints with no observes reference). Remediation: errors.single_labeled_failure carries a set-valued observes cell for the 33 error-riding effects whose files ride the compile/model-check dogfood set (tests/common corpus_dirs); acset-writer, check, parse and refactor carry intra-file observers (hub targets outside corpus_dirs dangle in the dogfood compile and in conform's isolated fixture gate). RED was spk lint's 39 warnings; GREEN is lint issues:0 / observes-warnings:0, dogfood-subset compile ok, ah check 112 passed. Remaining: conform_lifecycle consumes_never_writes fixture passes the corpus context via run_with since errors.md is now corpus-referential by design.
