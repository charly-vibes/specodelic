---
tags: [pipeline-run:tdd-ro5-2026-11-30-docs-404-summary-companions, pipeline-step:orient]
---

ORIENT: specodelic-zbzq docs 404 fix. The book's prose (faq.md, index.md) links specs/{USAGE,STATUS,theory,CHANGELOG}.md; the docs build copies them into docs/src/specs but SUMMARY.md never lists them, so mdbook does not render them - 404 on the deployed site. Plan: add a Project Reference part to SUMMARY.md with the four companions; add scripts/check_book_links.py (every relative .md link in the book must resolve to a SUMMARY-listed chapter, fenced blocks stripped), wired into just docs-build + the Docs workflow after the corpus copy (lockstep), with unittest file test_check_book_links.py. RED first: checker run against the current tree must flag the four companions as exists-but-not-rendered.
