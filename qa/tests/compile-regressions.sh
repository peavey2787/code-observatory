#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

FILE_MANAGER='crates/observatory-app/src/app/observe/file_manager.rs'
ACTIONS='crates/observatory-app/src/app/observe/actions.rs'
APP='crates/observatory-app/src/app.rs'
FILTERS='crates/observatory-app/src/app/observe/filters.rs'

# These checks protect the exact two compiler failures reported by the Linux build.
grep -Fq 'path::{Component, Path, PathBuf}' "$FILE_MANAGER"
grep -Fq 'Some(Component::Normal(_))' "$FILE_MANAGER"
grep -Fq 'pub(crate) fn poll_observe_clipboard' "$ACTIONS"
grep -Fq 'self.poll_observe_clipboard(context);' "$APP"

# `VisualNode` is used only by the nested test module in filters.rs. Import it
# inside that module so warning-denied production builds remain clean.
if sed -n '1,/^#\[cfg(test)\]/p' "$FILTERS" | grep -Fq 'VisualNode'; then
  printf 'filters.rs imports or uses VisualNode before its test module.\n' >&2
  exit 1
fi

# Rust does not allow implicit named capture inside a format string produced by
# concat!. Keep generated/combined format strings positional and explicit.
python3 - <<'PY'
from pathlib import Path
import re

pattern = re.compile(
    r'(?:format|format_args)!\s*\(\s*concat!\((?P<body>.*?)\)\s*,',
    re.DOTALL,
)
named_capture = re.compile(r'(?<!\{)\{[A-Za-z_][A-Za-z0-9_]*\}(?!\})')
violations = []
for path in Path('.').rglob('*.rs'):
    text = path.read_text(encoding='utf-8')
    for match in pattern.finditer(text):
        if named_capture.search(match.group('body')):
            line = text.count('\n', 0, match.start()) + 1
            violations.append(f'{path}:{line}')
if violations:
    raise SystemExit(
        'implicit named capture inside concat!-generated format strings:\n'
        + '\n'.join(violations)
    )
PY

printf 'Reported compile-regression checks passed.\n'
