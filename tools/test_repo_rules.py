#!/usr/bin/env python3
"""Unit tests for undertale-overed mechanical repository rules."""
from __future__ import annotations

import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_repo_rules as rules


def _write(base: Path, rel: str, content: str) -> Path:
    path = base / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    return path


class UndertaleRepoRulesTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_vanilla_reference_and_sync(self) -> None:
        sha = "b" * 64
        valid = {"source": {"app_id": 391540}, "files": {"data.win": {"size": 62921978, "sha256": sha}}}
        _write(self.root, "vanilla-reference.json", json.dumps(valid))
        _write(self.root, "tools/build_and_verify.py", f'VANILLA_SHA256 = "{sha}"\n')
        _write(
            self.root,
            "installer/src/patch.rs",
            f'pub const VANILLA_V108_SHA256: &str = "{sha}";\npub const VANILLA_V108_SIZE: u64 = 62_921_978;\n',
        )
        self.assertEqual(rules.check_vanilla_reference(self.root), [])

        _write(self.root, "tools/build_and_verify.py", f'VANILLA_SHA256 = "{"c" * 64}"\n')
        self.assertTrue(rules.check_vanilla_reference(self.root))

    def test_personal_paths_markdown_assets_and_syntax(self) -> None:
        _write(self.root, "README.md", "[License](LICENSE)\n")
        _write(self.root, "CHANGELOG.md", "# Changelog\n")
        _write(self.root, "LICENSE", "MIT\n")
        _write(self.root, "installer/src/steam.rs", 'let p = "' + "/" + 'home/deck/.local/share/Steam";\n')
        _write(self.root, "tools/ok.py", "x = 1\n")
        self.assertEqual(rules.check_no_personal_paths(self.root), [])
        self.assertEqual(rules.check_no_stray_markdown(self.root), [])
        self.assertEqual(rules.check_markdown_links(self.root), [])
        self.assertEqual(rules.check_no_forbidden_assets(self.root), [])
        self.assertEqual(rules.check_python_syntax(self.root), [])

        _write(self.root, "tools/leak.py", 'p = "' + "/" + 'home/alice/secret"\ndef broken(:\n')
        self.assertTrue(rules.check_no_personal_paths(self.root))
        self.assertTrue(rules.check_python_syntax(self.root))

        _write(self.root, "AGENTS.md", "# Stray\n")
        self.assertTrue(rules.check_no_stray_markdown(self.root))

        _write(self.root, "README.md", "![Shot](images/missing.jpg)\n")
        self.assertTrue(rules.check_markdown_links(self.root))

        _write(self.root, "mod/data.win", "FORM")
        self.assertTrue(rules.check_no_forbidden_assets(self.root))


if __name__ == "__main__":
    unittest.main()
