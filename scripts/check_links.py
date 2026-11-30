#!/usr/bin/env python3
"""Check every relative link in the built book artifact.

Purpose: catch a deployed page that points outside the Pages artifact before
it ships — the research/publication subtrees join the artifact as separate
mdBook renders (specodelic-47gw.6), so a hand-written page may not link into
them by accident and a generated page may not escape `book/`.
Responsibilities: walk `book/**/*.html`, resolve every relative href/src
against its page, and fail naming each unresolved target.
Rationale: the check is internal-only — no network access, no HTML parser
dependency — and it judges exactly the bytes the Docs workflow uploads.
Adapted from charly-vibes/kaya scripts/check-links.py @ v0.4.1.

Runs inside `just docs-publications` and the Docs workflow (same scripts,
both paths — keep in lockstep).
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

LINK = re.compile(r'(?:href|src)="([^"]*)"')


def site_base(book_toml: Path) -> str:
    """The deployed site prefix (`site-url` from book.toml), or ''."""
    try:
        for line in book_toml.read_text(encoding="utf-8").splitlines():
            match = re.match(r'^\s*site-url\s*=\s*"([^"]*)"\s*$', line)
            if match:
                return match.group(1)
    except OSError:
        pass
    return ""


def is_external(target: str) -> bool:
    if not target or target.startswith("#"):
        return True
    if target.startswith("//"):
        return True
    parts = urlsplit(target)
    return bool(parts.scheme)


def resolve(page: Path, target: str, root: Path) -> Path | None:
    """The filesystem target a relative link must reach, or None if absent."""
    parts = urlsplit(target)
    relative = unquote(parts.path)
    if not relative:
        return None
    if relative.startswith("/"):
        candidate = (root / relative.lstrip("/")).resolve()
    else:
        candidate = (page.parent / relative).resolve()
    if not candidate.is_relative_to(root):
        return None
    if candidate.is_file():
        return candidate
    if candidate.is_dir() and (candidate / "index.html").is_file():
        return candidate / "index.html"
    return candidate if candidate.is_file() else None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--book", default="book", help="built book directory")
    args = parser.parse_args()
    root = Path(args.book).resolve()
    if not root.is_dir():
        print(f"check-links: {args.book} is missing; build the book first", file=sys.stderr)
        return 2
    # mdbook emits root-relative links under the deployed site prefix
    # (site-url, e.g. the 404 page's `<base href>` home link); those are
    # correct on the site by construction and outside this artifact.
    base = site_base(root.parent / "book.toml")

    failures = 0
    pages = 0
    for page in sorted(root.rglob("*.html")):
        pages += 1
        text = page.read_text(encoding="utf-8", errors="replace")
        for target in LINK.findall(text):
            if is_external(target):
                continue
            if base and target.startswith(base):
                continue
            if resolve(page, target, root) is None:
                failures += 1
                print(
                    f"unresolved link: {page.relative_to(root)} -> {target}",
                    file=sys.stderr,
                )

    if failures:
        print(f"check-links: {failures} unresolved link(s) in {pages} page(s)", file=sys.stderr)
        return 1
    print(f"check-links: {pages} page(s), 0 unresolved links")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
