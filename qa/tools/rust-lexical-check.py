#!/usr/bin/env python3
from __future__ import annotations

import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OPEN_TO_CLOSE = {"(": ")", "[": "]", "{": "}"}
CLOSERS = set(OPEN_TO_CLOSE.values())


@dataclass(frozen=True)
class Delimiter:
    value: str
    line: int


def raw_string_start(text: str, index: int) -> tuple[int, str] | None:
    for prefix in ("br", "cr", "r"):
        if not text.startswith(prefix, index):
            continue
        cursor = index + len(prefix)
        hashes = 0
        while cursor < len(text) and text[cursor] == "#":
            hashes += 1
            cursor += 1
        if cursor < len(text) and text[cursor] == '"':
            return cursor + 1, '"' + ("#" * hashes)
    return None


def char_literal_end(text: str, index: int) -> int | None:
    cursor = index + 1
    if cursor >= len(text) or text[cursor] in "\r\n":
        return None
    escaped = False
    examined = 0
    while cursor < len(text) and examined < 16:
        value = text[cursor]
        if value in "\r\n":
            return None
        if escaped:
            escaped = False
        elif value == "\\":
            escaped = True
        elif value == "'":
            return cursor + 1
        elif value.isspace():
            return None
        cursor += 1
        examined += 1
    return None


def check_file(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    stack: list[Delimiter] = []
    errors: list[str] = []
    index = 0
    line = 1
    block_depth = 0

    while index < len(text):
        value = text[index]
        if value == "\n":
            line += 1

        if block_depth:
            if text.startswith("/*", index):
                block_depth += 1
                index += 2
                continue
            if text.startswith("*/", index):
                block_depth -= 1
                index += 2
                continue
            index += 1
            continue

        if text.startswith("//", index):
            newline = text.find("\n", index + 2)
            if newline < 0:
                break
            index = newline
            continue
        if text.startswith("/*", index):
            block_depth = 1
            index += 2
            continue

        raw = raw_string_start(text, index)
        if raw is not None:
            content_start, terminator = raw
            end = text.find(terminator, content_start)
            if end < 0:
                errors.append(f"{path.relative_to(ROOT)}:{line}: unterminated raw string")
                break
            line += text[index : end + len(terminator)].count("\n")
            index = end + len(terminator)
            continue

        if value == '"':
            cursor = index + 1
            escaped = False
            while cursor < len(text):
                current = text[cursor]
                if current == "\n":
                    line += 1
                if escaped:
                    escaped = False
                elif current == "\\":
                    escaped = True
                elif current == '"':
                    cursor += 1
                    break
                cursor += 1
            else:
                errors.append(f"{path.relative_to(ROOT)}:{line}: unterminated string")
            index = cursor
            continue

        if value == "'":
            end = char_literal_end(text, index)
            if end is not None:
                line += text[index:end].count("\n")
                index = end
                continue

        if value in OPEN_TO_CLOSE:
            stack.append(Delimiter(value, line))
        elif value in CLOSERS:
            if not stack:
                errors.append(
                    f"{path.relative_to(ROOT)}:{line}: unexpected closing delimiter {value}"
                )
            else:
                opened = stack.pop()
                expected = OPEN_TO_CLOSE[opened.value]
                if value != expected:
                    errors.append(
                        f"{path.relative_to(ROOT)}:{line}: {value} closes "
                        f"{opened.value} from line {opened.line}; expected {expected}"
                    )
        index += 1

    if block_depth:
        errors.append(f"{path.relative_to(ROOT)}:{line}: unterminated block comment")
    for opened in reversed(stack):
        errors.append(
            f"{path.relative_to(ROOT)}:{opened.line}: unclosed delimiter {opened.value}"
        )
    return errors


def main() -> int:
    errors: list[str] = []
    files = sorted(
        path
        for path in ROOT.rglob("*.rs")
        if not any(part in {".git", "target"} for part in path.parts)
    )
    for path in files:
        errors.extend(check_file(path))
    if errors:
        print("Rust lexical validation failed:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1
    print(f"Rust lexical validation passed for {len(files)} files.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
