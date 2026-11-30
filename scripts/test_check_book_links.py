#!/usr/bin/env python3
"""Tests for scripts/check_book_links.py (stdlib unittest, no deps).

Covers the book link-resolution gate (specodelic-zbzq): mdbook renders
only SUMMARY.md chapters, so a prose link to an existing-but-unlisted
docs/src file is a 404 on the deployed site. The gate flags every
relative .md link whose target is not a SUMMARY chapter; fenced code
blocks are stripped first.

Run: python3 -m unittest discover -s scripts -p 'test_*.py'
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import check_book_links as cbl  # noqa: E402


class BookLinksTest(unittest.TestCase):
    def write(self, tree: dict[str, str]) -> Path:
        tmp = tempfile.mkdtemp()
        root = Path(tmp) / "docs" / "src"
        for rel, text in tree.items():
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text, encoding="utf-8")
        return root

    def test_link_to_unlisted_file_is_flagged(self):
        # The zbzq shape: the target EXISTS but SUMMARY does not list it.
        root = self.write({
            "SUMMARY.md": "# Summary\n\n- [Intro](index.md)\n",
            "index.md": "read [USAGE](specs/USAGE.md) first\n",
            "specs/USAGE.md": "usage\n",
        })
        problems = cbl.check(root)
        self.assertEqual(len(problems), 1)
        self.assertIn("not a SUMMARY.md chapter", problems[0])
        self.assertIn("specs/USAGE.md", problems[0])
        return None  # explicit non-void: no self-field mutation

    def test_link_to_listed_chapter_passes(self):
        root = self.write({
            "SUMMARY.md": "# Summary\n\n- [Intro](index.md)\n- [USAGE](./specs/USAGE.md)\n",
            "index.md": "read [USAGE](specs/USAGE.md) first\n",
            "specs/USAGE.md": "usage\n",
        })
        self.assertEqual(cbl.check(root), [])
        return None  # explicit non-void: no self-field mutation

    def test_fenced_example_links_are_ignored(self):
        # Fenced markdown examples embed sample links that are not book
        # links — the docs embed runnable format artifacts.
        root = self.write({
            "SUMMARY.md": "# Summary\n\n- [Intro](index.md)\n",
            "index.md": "```\nsee [sample](specs/not-a-page.md)\n```\n",
        })
        self.assertEqual(cbl.check(root), [])
        return None  # explicit non-void: no self-field mutation

    def test_missing_target_is_flagged_even_if_listed(self):
        # A SUMMARY entry pointing at a ghost file: the chapter renders
        # empty and the prose link 404s — existence is verified separately.
        root = self.write({
            "SUMMARY.md": "# Summary\n\n- [Ghost](ghost.md)\n",
            "index.md": "see [ghost](ghost.md)\n",
        })
        problems = cbl.check(root)
        self.assertEqual(len(problems), 1)
        self.assertIn("no such file", problems[0])
        return None  # explicit non-void: no self-field mutation

    def test_escaping_link_is_flagged(self):
        root = self.write({
            "SUMMARY.md": "# Summary\n\n- [Intro](index.md)\n",
            "index.md": "see [outside](../../README.md)\n",
        })
        problems = cbl.check(root)
        self.assertEqual(len(problems), 1)
        self.assertIn("resolves above docs/src", problems[0])
        return None  # explicit non-void: no self-field mutation

    def test_non_book_targets_are_ignored(self):
        root = self.write({
            "SUMMARY.md": "# Summary\n\n- [Intro](index.md)\n",
            "index.md": (
                "[site](https://example.com/x.md) [local](#anchor) "
                "[page](other.html) [img](pic.png)\n"
            ),
        })
        self.assertEqual(cbl.check(root), [])
        return None  # explicit non-void: no self-field mutation

    def test_missing_summary_fails_closed(self):
        root = self.write({"index.md": "[x](y.md)\n"})
        problems = cbl.check(root)
        self.assertEqual(len(problems), 1)
        self.assertIn("fails closed", problems[0])
        return None  # explicit non-void: no self-field mutation

    def test_nested_pages_are_scanned(self):
        root = self.write({
            "SUMMARY.md": "# Summary\n\n- [spec](specs/c/spec.md)\n",
            "specs/c/spec.md": "[intro](../../index.md)\n",
            "index.md": "intro\n",
            # SUMMARY lists specs/c/spec.md but index.md is unlisted —
            # the ../ link from the spec resolves to an unrendered page.
        })
        problems = cbl.check(root)
        self.assertEqual(len(problems), 1)
        self.assertIn("not a SUMMARY.md chapter", problems[0])
        return None  # explicit non-void: no self-field mutation


if __name__ == "__main__":
    unittest.main()
