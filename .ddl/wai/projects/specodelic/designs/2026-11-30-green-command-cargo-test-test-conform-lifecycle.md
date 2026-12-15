---
tags: [pipeline-run:tdd-ro5-2026-11-30-specodelic-odru-observe-the-39-unobserved-effect-constraints-errors-hub-intra-file-observers, pipeline-step:green]
---

GREEN: command=cargo test --test conform_lifecycle — 3 passed, 0 failed. Smallest change: consumes_never_writes now builds CorpusContext from the real specs tree via the test's own snapshot() walker (parse_str per file; unparsable no-frontmatter files land in parse_error_notes, matching parse_batch) and calls run_with(..., Some(&corpus_ctx)) — the production discovery path. The fixture copy stays the conform target; all read-only assertions unchanged. No production code changed in this step (test file only).
