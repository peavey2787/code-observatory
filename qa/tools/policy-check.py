#!/usr/bin/env python3
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REQUIRED_TOP_LEVEL = {"crates", "docs", "qa", "examples", "external", "scripts"}
ALLOWED_TOP_LEVEL = REQUIRED_TOP_LEVEL | {".git", ".github"}
ALLOWED_FILES = {
    ".gitignore",
    "Cargo.toml",
    "Cargo.lock",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "README.md",
    "observatory.toml",
    "observatory.advanced.toml",
    "rust-toolchain.toml",
}
MAX_RUST_LINES = 500
MAX_FILES_PER_DIRECTORY = 20

errors: list[str] = []
entries = {path.name for path in ROOT.iterdir()}
missing = REQUIRED_TOP_LEVEL - entries
if missing:
    errors.append(f"missing required top-level directories: {sorted(missing)}")
for path in ROOT.iterdir():
    if path.is_dir() and path.name not in ALLOWED_TOP_LEVEL:
        errors.append(f"unexpected top-level directory: {path.name}")
    if path.is_file() and path.name not in ALLOWED_FILES:
        errors.append(f"unexpected top-level file: {path.name}")

for directory in [path for path in ROOT.rglob("*") if path.is_dir()]:
    if any(part in {"target", ".git"} for part in directory.parts):
        continue
    direct_files = [path for path in directory.iterdir() if path.is_file()]
    if len(direct_files) > MAX_FILES_PER_DIRECTORY:
        errors.append(
            f"directory exceeds {MAX_FILES_PER_DIRECTORY} direct files: "
            f"{directory.relative_to(ROOT)} ({len(direct_files)})"
        )

for path in ROOT.rglob("*.rs"):
    if any(part in {"target", ".git"} for part in path.parts):
        continue
    line_count = len(path.read_text(encoding="utf-8").splitlines())
    if line_count > MAX_RUST_LINES:
        errors.append(f"Rust file exceeds {MAX_RUST_LINES} lines: {path.relative_to(ROOT)} ({line_count})")

for forbidden in ("TODO:" + " remove later", "deprecated compatibility" + " shim", "legacy" + " fallback"):
    for path in ROOT.rglob("*"):
        if not path.is_file() or any(part in {".git", "target"} for part in path.parts):
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        if forbidden in text:
            errors.append(f"forbidden placeholder `{forbidden}` in {path.relative_to(ROOT)}")

if errors:
    print("Repository policy failed:", file=sys.stderr)
    for error in errors:
        print(f"- {error}", file=sys.stderr)
    raise SystemExit(1)
print("Repository policy passed.")
