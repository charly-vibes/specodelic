---
tags: [pipeline-run:tdd-ro5-2026-11-30-docs-404-summary-companions, pipeline-step:red]
---

RED: command=python3 scripts/check_book_links.py docs/src (after cp of the four companions); expected failure=flags specs/USAGE.md + specs/theory.md links from faq.md/index.md as exists-but-not-a-SUMMARY-chapter; actual=12 findings incl. 3 stale-copy + 7 repo-external anchors, exit 1. Unit suite before fix: 8 tests, 2 failures (stale assertion text + wrong fixture level), now fixed. GREEN: checker exit 0 (0 broken), unittest OK 8/8.
