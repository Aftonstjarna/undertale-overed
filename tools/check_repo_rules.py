#!/usr/bin/env python3
"""Mechanical repository rules and hygiene checks for undertale-overed."""
from __future__ import annotations

import argparse
import ast
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]

SKIP_DIRS = {".git", "build", "dist", "target", "taste", "__pycache__"}
ALLOWED_MARKDOWN_FILES = {"README.md", "CHANGELOG.md"}
FORBIDDEN_ASSET_EXTS = {
    ".win",
    ".exe",
    ".dll",
    ".nsp",
    ".ogg",
    ".wav",
    ".mp3",
    ".flac",
    ".m4a",
    ".kpf",
    ".pak",
    ".wad",
}
TEXT_SUFFIXES = {
    ".rs",
    ".toml",
    ".py",
    ".sh",
    ".yml",
    ".yaml",
    ".json",
    ".md",
    ".txt",
    ".ini",
    ".gml",
    ".csx",
}

PERSONAL_PATH_RE = re.compile(
    "(/" + "home/[a-zA-Z0-9._-]+|/var/" + "home/[a-zA-Z0-9._-]+|/tmp/" + "opencode|C:\\\\\\\\Users\\\\\\\\|C:\\\\Users\\\\)"
)
STEAM_DECK_FIXTURE = "/" + "home/deck/"
SHA256_RE = re.compile(r"^[0-9a-f]{64}$")
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)#?\s]+)(?:#[^)\s]*)?\)")
FENCED_CODE_RE = re.compile(r"```.*?```", re.DOTALL)
INLINE_CODE_RE = re.compile(r"`[^`\n]+`")


def _iter_repo_files(root: Path, suffixes: set[str] | None = None) -> list[Path]:
    files: list[Path] = []
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if path.is_file() and (suffixes is None or path.suffix.lower() in suffixes):
            files.append(path)
    return files


def check_vanilla_reference(root: Path) -> list[str]:
    ref_path = root / "vanilla-reference.json"
    if not ref_path.is_file():
        return ["vanilla-reference.json is missing"]
    try:
        data = json.loads(ref_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return [f"vanilla-reference.json invalid JSON: {exc}"]

    errors: list[str] = []
    if data.get("source", {}).get("app_id") != 391540:
        errors.append("vanilla-reference.json: source.app_id must be 391540")
    entry = data.get("files", {}).get("data.win")
    if not isinstance(entry, dict):
        return errors + ["vanilla-reference.json: missing files['data.win'] entry"]

    sha = entry.get("sha256", "")
    size = entry.get("size")
    if not isinstance(sha, str) or not SHA256_RE.match(sha):
        errors.append("vanilla-reference.json: invalid sha256 for data.win")
    if not isinstance(size, int) or isinstance(size, bool) or size <= 0:
        errors.append("vanilla-reference.json: invalid size for data.win")
    if errors:
        return errors

    for rel in ("tools/build_and_verify.py", "tools/extract_console_assets.py", "tools/verify_butterscotch.py"):
        p = root / rel
        if not p.is_file():
            continue
        m = re.search(r'^VANILLA_SHA256\s*=\s*"([0-9a-f]+)"', p.read_text(encoding="utf-8"), re.MULTILINE)
        if not m or m.group(1) != sha:
            errors.append(f"{rel}: VANILLA_SHA256 does not match vanilla-reference.json")

    patch_rs = root / "installer" / "src" / "patch.rs"
    if patch_rs.is_file():
        text = patch_rs.read_text(encoding="utf-8")
        sha_m = re.search(r'pub const VANILLA_V108_SHA256:\s*&str\s*=\s*"([0-9a-f]+)";', text)
        if not sha_m or sha_m.group(1) != sha:
            errors.append("installer/src/patch.rs: VANILLA_V108_SHA256 does not match vanilla-reference.json")
        size_m = re.search(r"pub const VANILLA_V108_SIZE:\s*u64\s*=\s*([0-9_]+);", text)
        if not size_m or int(size_m.group(1).replace("_", "")) != size:
            errors.append("installer/src/patch.rs: VANILLA_V108_SIZE does not match vanilla-reference.json")

    return errors


def check_no_personal_paths(root: Path) -> list[str]:
    errors: list[str] = []
    for path in _iter_repo_files(root, TEXT_SUFFIXES):
        rel = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8", errors="ignore")
        for lineno, line in enumerate(text.splitlines(), 1):
            for match in PERSONAL_PATH_RE.finditer(line):
                token = line[match.start():]
                if rel == "installer/src/steam.rs" and token.startswith(STEAM_DECK_FIXTURE):
                    continue
                errors.append(f"{rel}:{lineno}: personal local path detected")
                break
    return errors


def check_no_stray_markdown(root: Path) -> list[str]:
    errors: list[str] = []
    for path in _iter_repo_files(root, {".md"}):
        rel = path.relative_to(root).as_posix()
        if rel not in ALLOWED_MARKDOWN_FILES:
            errors.append(f"{rel}: stray Markdown file outside ALLOWED_MARKDOWN_FILES")
    return errors


def check_markdown_links(root: Path) -> list[str]:
    errors: list[str] = []
    for path in _iter_repo_files(root, {".md"}):
        rel = path.relative_to(root).as_posix()
        text = INLINE_CODE_RE.sub("", FENCED_CODE_RE.sub("", path.read_text(encoding="utf-8", errors="ignore")))
        for match in LINK_RE.finditer(text):
            target = match.group(1)
            if "://" in target or target.startswith("mailto:") or target.startswith("#"):
                continue
            resolved = (path.parent / target).resolve()
            if not resolved.exists():
                errors.append(f"{rel}: broken relative markdown link '{target}'")
    return errors


def check_no_forbidden_assets(root: Path) -> list[str]:
    errors: list[str] = []
    for path in _iter_repo_files(root):
        if path.suffix.lower() in FORBIDDEN_ASSET_EXTS:
            errors.append(f"{path.relative_to(root).as_posix()}: forbidden game binary or audio asset in repository")
    return errors


def check_python_syntax(root: Path) -> list[str]:
    errors: list[str] = []
    tools_dir = root / "tools"
    if not tools_dir.is_dir():
        return errors
    for path in sorted(tools_dir.glob("*.py")):
        try:
            ast.parse(path.read_text(encoding="utf-8"), filename=path.name)
        except SyntaxError as exc:
            errors.append(f"tools/{path.name}:{exc.lineno}: Python syntax error: {exc.msg}")
    return errors


def run_all_checks(root: Path) -> list[str]:
    errors: list[str] = []
    errors.extend(check_vanilla_reference(root))
    errors.extend(check_no_personal_paths(root))
    errors.extend(check_no_stray_markdown(root))
    errors.extend(check_markdown_links(root))
    errors.extend(check_no_forbidden_assets(root))
    errors.extend(check_python_syntax(root))
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    errors = run_all_checks(args.root.resolve())
    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1
    print("All repo rule checks passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
