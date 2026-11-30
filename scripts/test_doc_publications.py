#!/usr/bin/env python3
"""Tests for the publication-tree renderer and artifact link check
(specodelic-47gw.6).

Unit tests cover title extraction and link resolution against tmp-tree
fixtures. Wiring tests pin that the docs build actually invokes both
scripts (justfile recipe and Docs workflow), so the generated pages
cannot silently drop out of the deployed artifact.
"""

from __future__ import annotations

import importlib.util
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

REPO = pathlib.Path(__file__).resolve().parent.parent


def load(name: str):
    spec = importlib.util.spec_from_file_location(
        name, REPO / "scripts" / f"{name}.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


build_publications = load("build_publications")
check_links = load("check_links")


class TitleTests(unittest.TestCase):
    def test_first_heading_wins(self):
        page = pathlib.Path(tempfile.mkdtemp()) / "p.md"
        page.write_text("intro\n# The Title\nmore text\n", encoding="utf-8")
        self.assertEqual(build_publications.title_of(page), "The Title")
        return None  # explicit non-void: no self-field mutation

    def test_falls_back_to_stem(self):
        page = pathlib.Path(tempfile.mkdtemp()) / "plain-page.md"
        page.write_text("no heading here\n", encoding="utf-8")
        self.assertEqual(build_publications.title_of(page), "plain-page")
        return None  # explicit non-void: no self-field mutation


class ResolveTests(unittest.TestCase):
    def test_resolves_file_inside_root(self):
        root = pathlib.Path(tempfile.mkdtemp())
        (root / "index.html").write_text("<html></html>", encoding="utf-8")
        (root / "sub").mkdir()
        page = root / "sub" / "page.html"
        page.write_text("<html></html>", encoding="utf-8")
        self.assertEqual(
            check_links.resolve(page, "../index.html", root),
            (root / "index.html").resolve(),
        )
        return None  # explicit non-void: no self-field mutation

    def test_directory_target_needs_index_html(self):
        root = pathlib.Path(tempfile.mkdtemp())
        (root / "sub").mkdir()
        page = root / "index.html"
        page.write_text("<html></html>", encoding="utf-8")
        self.assertIsNone(check_links.resolve(page, "sub", root))
        (root / "sub" / "index.html").write_text("<html></html>", encoding="utf-8")
        self.assertIsNotNone(check_links.resolve(page, "sub", root))
        return None  # explicit non-void: no self-field mutation

    def test_escape_outside_root_is_none(self):
        root = pathlib.Path(tempfile.mkdtemp())
        outside = pathlib.Path(tempfile.mkdtemp()) / "elsewhere.html"
        outside.write_text("x", encoding="utf-8")
        page = root / "index.html"
        page.write_text("<html></html>", encoding="utf-8")
        self.assertIsNone(check_links.resolve(page, "../elsewhere.html", root))
        return None  # explicit non-void: no self-field mutation


class SiteBaseTests(unittest.TestCase):
    def test_site_base_read_from_book_toml(self):
        root = pathlib.Path(tempfile.mkdtemp())
        (root / "book.toml").write_text(
            '[output.html]\nsite-url = "/specodelic/"\n', encoding="utf-8"
        )
        self.assertEqual(check_links.site_base(root / "book.toml"), "/specodelic/")
        return None  # explicit non-void: no self-field mutation

    def test_main_accepts_site_base_prefixed_link(self):
        root = pathlib.Path(tempfile.mkdtemp())
        book = root / "book"
        book.mkdir()
        (book / "404.html").write_text(
            '<a href="/specodelic/">home</a>', encoding="utf-8"
        )
        (root / "book.toml").write_text(
            '[output.html]\nsite-url = "/specodelic/"\n', encoding="utf-8"
        )
        with mock.patch.object(
            sys, "argv", ["check-links.py", "--book", str(book)]
        ):
            self.assertEqual(check_links.main(), 0)
        return None  # explicit non-void: no self-field mutation

    def test_main_flags_unresolvable_link(self):
        root = pathlib.Path(tempfile.mkdtemp())
        book = root / "book"
        book.mkdir()
        (book / "page.html").write_text(
            '<a href="missing.html">x</a>', encoding="utf-8"
        )
        with mock.patch.object(
            sys, "argv", ["check-links.py", "--book", str(book)]
        ):
            self.assertEqual(check_links.main(), 1)
        return None  # explicit non-void: no self-field mutation


class WiringTests(unittest.TestCase):
    """The generated pages join the artifact only if the build runs it."""

    def setUp(self):
        self.justfile = (REPO / "justfile").read_text()
        self.docs = (REPO / ".github" / "workflows" / "docs.yml").read_text()
        return None  # explicit non-void: no self-field mutation

    def test_justfile_publications_recipe_runs_both_scripts(self):
        self.assertIn("docs-publications:", self.justfile)
        recipe = self.justfile.split("docs-publications:", 1)[1]
        self.assertIn("scripts/build_publications.py", recipe)
        self.assertIn("scripts/check_links.py", recipe)
        return None  # explicit non-void: no self-field mutation

    def test_docs_workflow_renders_and_checks(self):
        self.assertIn("scripts/build_publications.py", self.docs)
        self.assertIn("scripts/check_links.py", self.docs)
        return None  # explicit non-void: no self-field mutation


if __name__ == "__main__":
    unittest.main()
