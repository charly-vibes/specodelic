---
reviews: 2026-11-30-ro5u-docs-404.md
verdict: pass
tags: [pipeline-run:tdd-ro5-2026-11-30-docs-404-summary-companions, pipeline-step:fix-review]
---

# RO5U review: docs-404-summary-companions

Diff reviewed: SUMMARY.md (Project Reference + Project Status entries), 4 docs pages + 2 corpus prose files de-linkified, scripts/check_book_links.py + 8-case unittest, justfile docs-build + docs.yml wiring.

**Verdict: PASS — 0 Critical, 0 High, 0 Medium, 2 Low.**

## Low

- **L1** `check_book_links.py` `strip_fences`: fence detection toggles on any line starting with ``` or ~~~; indented (4-space) code blocks containing markdown link syntax would be scanned as prose. No live instance in the current book (checker green). Known limitation.
- **L2** Reference-style link definitions (`[text]: path`) are not scanned — only inline `](...)` links. SUMMARY and all book prose use inline style. Known limitation.

## Verified (stage B)

- Resolution joins the linking page's dir then normpath — matches mdbook semantics.
- Above-book escapes flagged; ghost SUMMARY targets flagged (existence checked separately from render membership).
- Gate wired after the corpus copy in both build paths (just docs-build + Docs workflow, lockstep).
- Corpus companions re-copied after the de-linkify edits, so the checked tree matches the openspec sources.
- Gate lesson recorded: pretender gate summary misattributed the new verdict; bd ticket filed.

Review only — L1/L2 tracked as known limitations, no fixes applied.
