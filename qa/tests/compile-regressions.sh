#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

FILE_MANAGER='crates/observatory-app/src/app/observe/file_manager.rs'
ACTIONS='crates/observatory-app/src/app/observe/actions.rs'
APP='crates/observatory-app/src/app.rs'
FILTERS='crates/observatory-app/src/app/observe/filters.rs'
NATIVE_AUDIT='crates/observatory-analysis/src/audit/native/mod.rs'
NATIVE_RESULTS='crates/observatory-analysis/src/audit/native/results.rs'

# These checks protect compiler failures reported by the Linux build.
grep -Fq 'path::{Component, Path, PathBuf}' "$FILE_MANAGER"
grep -Fq 'Some(Component::Normal(_))' "$FILE_MANAGER"
grep -Fq 'pub(crate) fn poll_observe_clipboard' "$ACTIONS"
grep -Fq 'self.poll_observe_clipboard(context);' "$APP"

# Production filtering now evaluates exact node kinds for quick views and
# user-hidden nodes. Keep all required node types imported in one production use.
grep -Fq 'model::{VisualGraph, VisualNode, VisualNodeKind}' "$FILTERS"

# Child-module items declared pub(super) cannot be re-exported through their
# parent at the same visibility, because that widens access by one module. Keep
# the native implementation private and expose only the parent-facing wrapper.
! grep -Eq '^pub\(super\) use ' "$NATIVE_AUDIT"
grep -Fq 'pub(super) fn result(' "$NATIVE_AUDIT"
grep -Fq 'results::result(definition, facts, data)' "$NATIVE_AUDIT"
grep -Fq 'source_facts::SourceFacts' "$NATIVE_RESULTS"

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
