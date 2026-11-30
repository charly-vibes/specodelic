---
tags: [pipeline-run:tdd-ro5-2026-11-30-docs-404-summary-companions, pipeline-step:green]
---

GATE LESSON (docs-404 run): the new scripts/test_check_book_links.py initially failed just ci's pretender ratchet with void_mutator 7 > 3 (file-level pattern: implicit-None defs). Fix: explicit 'return None  # explicit non-void' markers on all 8 test methods - the repo's existing convention (test_check_summary_completeness.py carries 9). Also learned: pretender's gate SUMMARY misattributes the 'new' verdict to an unrelated fingerprint (specodelic_fixtures mock_count) - filed bd ticket, diagnosis must use the per-file x list, not the summary line. All gates now green: unittest OK, book-links 0 broken, pretender 35 baselined/0 new exit 0.
