---
tags: [pipeline-run:tdd-ro5-2026-11-30-specodelic-odru-observe-the-39-unobserved-effect-constraints-errors-hub-intra-file-observers, pipeline-step:red]
---

RED: command=cargo test --test conform_lifecycle consumes_never_writes. observed failure=panicked unwrap_p on Err: ConformError { stage: artifact_gate, message: the file has lint findings — conform requires a lint-clean spec ... (33 checker issue(s): dangling reference [[compile.emission_failure]] from constraints.observes — target not defined in any spec file) }. Expected: the fixture gate lints the isolated single-spec slice, so the hub's corpus-referential observes cell dangles — the fixture must be gated within the corpus context (run_with + CorpusContext from the real specs tree), matching production discovery. Test-only change in tests/conform_lifecycle.rs; no production code.
