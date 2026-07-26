#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

PROJECT="$TMP_DIR/project"
STATE_HOME="$TMP_DIR/state"
mkdir -p "$PROJECT" "$STATE_HOME"
PROJECT="$(cd -- "$PROJECT" && pwd -P)"
KEY="$(python3 - "$PROJECT" <<'PY'
import hashlib
import os
import sys
print(hashlib.sha256(os.fsencode(os.path.realpath(sys.argv[1]))).hexdigest()[:20])
PY
)"
CONTROL="$STATE_HOME/code-observatory/projects/$KEY/control"
mkdir -p "$CONTROL"
cat > "$CONTROL/agent-access.json" <<'JSON'
{"mode":"cooperative","generation":1,"updated_at":"2026-01-01T00:00:00Z","note":"test"}
JSON

CODE_OBSERVATORY_STATE_HOME="$STATE_HOME" \
  "$ROOT_DIR/scripts/with-agent-access.sh" \
  --project "$PROJECT" --write sh -c 'printf passed > wrapper-marker'

[[ -f "$PROJECT/wrapper-marker" ]]
[[ ! -e "$PROJECT/.observatory" ]]
[[ -f "$CONTROL/project-write.lock" ]]

cat > "$CONTROL/agent-access.json" <<'JSON'
{"mode":"observe_only","generation":2,"updated_at":"2026-01-01T00:00:01Z","note":"test"}
JSON
set +e
CODE_OBSERVATORY_STATE_HOME="$STATE_HOME" \
  "$ROOT_DIR/scripts/with-agent-access.sh" \
  --project "$PROJECT" --write sh -c 'exit 0' >"$TMP_DIR/stdout" 2>"$TMP_DIR/stderr"
status=$?
set -e
[[ "$status" -eq 77 ]]
grep -Fq 'Agent writes are denied' "$TMP_DIR/stderr"

mkdir -p "$PROJECT/internal-state"
set +e
CODE_OBSERVATORY_STATE_HOME="$PROJECT/internal-state" \
  "$ROOT_DIR/scripts/with-agent-access.sh" \
  --project "$PROJECT" --write sh -c 'exit 0' >"$TMP_DIR/inside-stdout" 2>"$TMP_DIR/inside-stderr"
inside_status=$?
set -e
[[ "$inside_status" -eq 78 ]]
grep -Fq 'inside the inspected project' "$TMP_DIR/inside-stderr"

python3 - "$ROOT_DIR" <<'PY'
from pathlib import Path
import sys

root = Path(sys.argv[1])
for relative in [
    "crates/observatory-config/src/io.rs",
    "crates/observatory-guard/src/access.rs",
    "crates/observatory-guard/src/baseline.rs",
    "crates/observatory-engine/src/history.rs",
    "crates/observatory-engine/src/validation.rs",
]:
    text = (root / relative).read_text(encoding="utf-8")
    if 'root.join(".observatory' in text or 'snapshot.root.join(".observatory' in text:
        raise SystemExit(f"project-local Observatory state remains in {relative}")
PY

printf 'Project isolation passed.\n'
