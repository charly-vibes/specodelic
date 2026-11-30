#!/usr/bin/env python3
"""Book link-resolution check (specodelic-zbzq).

mdbook renders only the chapters docs/src/SUMMARY.md lists — a prose link
whose target exists under docs/src/ but is not a SUMMARY chapter is a 404
on the deployed site even though the file is right there in the source
tree (the four corpus prose companions USAGE/STATUS/theory/CHANGELOG were
copied into docs/src/specs by the docs build and linked from the book's
prose, but never listed in SUMMARY.md).

This gate fails on every relative .md link in the book's pages whose
resolved target is NOT a SUMMARY-listed chapter. Fenced code blocks are
stripped first — the docs embed fenced markdown examples whose sample
links are not real book links. Generated-but-tracked pages (release.md,
graph-views.md) are SUMMARY chapters themselves, so no allowlist is
needed: the check compares against SUMMARY, not against the filesystem,
and existence is verified separately so a SUMMARY entry can never point
at a ghost file.

Runs inside `just docs-build` and the Docs workflow, after the corpus
copy step (docs/src/specs is materialized by the build, not tracked).

Follows the stdlib-only, fails-closed guard pattern
(check_summary_completeness.py).

Usage: check_book_links.py [DOCS_SRC]   (default: docs/src)
Exit 0 = every relative .md link resolves to a rendered chapter;
exit 1 = at least one link would 404 (or inputs missing/unreadable).
"""

import os
import re
import sys
from pathlib import Path

# Inline markdown link inside prose: [text](target)
LINK = re.compile(r"\]\(([^)\s]+)\)")

# Fenced code block: ```...``` or ~~~...~~~ (strip before scanning)
FENCE = re.compile(r"^(?:```|~~~)")


def strip_fences(text: str) -> str:
    out: list[str] = []
    inside = False
    for line in text.splitlines():
        if FENCE.match(line.strip()):
            inside = not inside
            continue
        if not inside:
            out.append(line)
    return "\n".join(out)


def summary_chapters(summary: Path) -> set[str]:
    """Normalized link targets SUMMARY.md lists — the rendered set."""
    chapters = set()
    for target in LINK.findall(summary.read_text(encoding="utf-8")):
        chapters.add(normalize(target))
    return chapters


def normalize(target: str) -> str:
    """A link target reduced to a docs/src-relative path: anchors dropped,
    `.`/`..` collapsed against the linking page's directory (done by the
    caller via os.path.normpath; SUMMARY targets never use ../)."""
    path = target.split("#", 1)[0]
    while path.startswith("./"):
        path = path[2:]
    return path


def check(docs_src: Path) -> list[str]:
    summary = docs_src / "SUMMARY.md"
    if not summary.is_file():
        return [f"missing {summary} — cannot verify rendered chapters (fails closed)"]
    try:
        pages = sorted(p for p in docs_src.rglob("*.md") if p != summary)
    except OSError as e:
        return [f"unscannable {docs_src}: {e}"]
    chapters = summary_chapters(summary)

    problems: list[str] = []
    for page in pages:
        rel = page.relative_to(docs_src)
        try:
            text = strip_fences(page.read_text(encoding="utf-8"))
        except (OSError, UnicodeDecodeError) as e:
            problems.append(f"unreadable {rel}: {e}")
            continue
        for target in LINK.findall(text):
            if "://" in target or target.startswith("#") or not target.endswith(".md"):
                continue
            # Resolve against the LINKING PAGE's directory, as mdbook
            # does, then collapse . and ..; a result above docs/src is
            # genuinely outside the book.
            resolved = Path(
                os.path.normpath(os.path.join(rel.as_posix(), "..", target.split("#", 1)[0]))
            ).as_posix()
            if resolved.startswith(".."):
                problems.append(
                    f"{rel} links to {target} — resolves above docs/src, "
                    "outside the book; fix the link (docs link check)"
                )
                continue
            if not (docs_src / resolved).is_file():
                problems.append(
                    f"{rel} links to {target} — no such file under "
                    "docs/src (docs link check)"
                )
                continue
            if resolved not in chapters:
                problems.append(
                    f"{rel} links to {target} — the file exists but is not "
                    f"a SUMMARY.md chapter, so the deployed page is a 404 "
                    "(docs link check); add a SUMMARY.md entry or drop the link"
                )
    return problems


def main() -> int:
    docs_src = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("docs/src")
    problems = check(docs_src)
    if problems:
        for p in problems:
            print(f"book-links: {p}", file=sys.stderr)
        print(
            f"{len(problems)} book link(s) do not resolve to a rendered "
            "chapter",
            file=sys.stderr,
        )
        return 1
    print("book-links: every relative .md link resolves to a SUMMARY chapter (0 broken)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
