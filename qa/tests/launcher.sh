#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

mkdir -p "$TMP_DIR/bin" "$TMP_DIR/project with spaces"
cat > "$TMP_DIR/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
: "${CAPTURE_FILE:?CAPTURE_FILE is required}"
printf '%s\0' "$@" > "$CAPTURE_FILE"
CARGO
chmod +x "$TMP_DIR/bin/cargo"

assert_capture() {
  python3 - "$CAPTURE_FILE" "$@" <<'PY'
from pathlib import Path
import sys

actual = Path(sys.argv[1]).read_bytes().split(b"\0")
if actual and actual[-1] == b"":
    actual.pop()
actual = [item.decode() for item in actual]
expected = sys.argv[2:]
if actual != expected:
    raise SystemExit(f"launcher arguments differ:\nactual={actual!r}\nexpected={expected!r}")
PY
}

export PATH="$TMP_DIR/bin:$PATH"
export CAPTURE_FILE="$TMP_DIR/capture"

"$ROOT_DIR/scripts/run-linux.sh"
assert_capture run --release -p code-observatory-app --

"$ROOT_DIR/scripts/run-linux.sh" "$TMP_DIR/project with spaces"
assert_capture run --release -p code-observatory-app -- "$TMP_DIR/project with spaces"

"$ROOT_DIR/scripts/run-linux.sh" --project "$TMP_DIR/project with spaces"
assert_capture run --release -p code-observatory-app -- "$TMP_DIR/project with spaces"

set +e
"$ROOT_DIR/scripts/run-linux.sh" "$TMP_DIR/missing" >"$TMP_DIR/stdout" 2>"$TMP_DIR/stderr"
status=$?
set -e
if [[ "$status" -ne 66 ]]; then
  printf 'Expected invalid project path to exit 66, got %s.\n' "$status" >&2
  exit 1
fi
grep -Fq 'Project path is not a directory:' "$TMP_DIR/stderr"

printf 'Launcher behavior passed.\n'
