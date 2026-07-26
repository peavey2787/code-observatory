#!/usr/bin/env bash
set -Eeuo pipefail

usage() {
  cat >&2 <<'USAGE'
Usage:
  with-agent-access.sh --project PATH --read-only COMMAND [ARG...]
  with-agent-access.sh --project PATH --write COMMAND [ARG...]

Read-only sessions are allowed in observe_only or cooperative mode.
Write sessions are allowed only in cooperative mode and hold the project lease.
Locked mode denies all wrapped agent sessions.
USAGE
  exit 2
}

PROJECT=""
INTENT=""
while (($#)); do
  case "$1" in
    --project)
      (($# >= 2)) || usage
      PROJECT="$2"
      shift 2
      ;;
    --read-only|--write)
      INTENT="${1#--}"
      shift
      break
      ;;
    *) usage ;;
  esac
done

[[ -n "$PROJECT" && -n "$INTENT" && $# -gt 0 ]] || usage
PROJECT="$(cd -- "$PROJECT" && pwd)"
STATE_DIR="$(python3 - "$PROJECT" <<'PY_STATE'
import hashlib
import os
import sys

project = os.path.realpath(sys.argv[1])
base = os.environ.get("CODE_OBSERVATORY_STATE_HOME") or os.environ.get("XDG_STATE_HOME")
if not base:
    home = os.environ.get("HOME")
    if not home:
        raise SystemExit("HOME, XDG_STATE_HOME, and CODE_OBSERVATORY_STATE_HOME are unavailable")
    base = os.path.join(home, ".local", "state")
if not os.path.isabs(base):
    print("The Code Observatory state directory must be absolute.", file=sys.stderr)
    raise SystemExit(78)
base = os.path.realpath(base)
try:
    inside_project = os.path.commonpath([project, base]) == project
except ValueError:
    inside_project = False
if inside_project:
    print(
        f"Refusing Observatory state inside the inspected project: {base}",
        file=sys.stderr,
    )
    raise SystemExit(78)
key = hashlib.sha256(os.fsencode(project)).hexdigest()[:20]
print(os.path.join(base, "code-observatory", "projects", key))
PY_STATE
)"
STATE="$STATE_DIR/control/agent-access.json"
LOCK="$STATE_DIR/control/project-write.lock"

[[ -f "$STATE" ]] || {
  printf 'Agent access state is missing. Open the project in Code Observatory first.\n' >&2
  exit 73
}

MODE="$(python3 - "$STATE" <<'PY'
import json, sys
with open(sys.argv[1], encoding='utf-8') as handle:
    print(json.load(handle).get('mode', 'observe_only'))
PY
)"

if [[ "$MODE" == "locked" ]]; then
  printf 'Agent access is locked by Code Observatory.\n' >&2
  exit 77
fi
if [[ "$INTENT" == "write" && "$MODE" != "cooperative" ]]; then
  printf 'Agent writes are denied while mode is %s.\n' "$MODE" >&2
  exit 77
fi

if [[ "$INTENT" == "read-only" ]]; then
  command -v bwrap >/dev/null 2>&1 || {
    printf 'bubblewrap (bwrap) is required to enforce a read-only project mount.\n' >&2
    exit 69
  }
  exec bwrap \
    --die-with-parent \
    --new-session \
    --ro-bind / / \
    --dev-bind /dev /dev \
    --proc /proc \
    --tmpfs /tmp \
    --chdir "$PROJECT" \
    --setenv CODE_OBSERVATORY_AGENT_MODE read_only \
    --setenv CODE_OBSERVATORY_PROJECT "$PROJECT" \
    -- "$@"
fi

command -v flock >/dev/null 2>&1 || {
  printf 'The flock command is required for cooperative agent writes.\n' >&2
  exit 69
}
mkdir -p "$(dirname -- "$LOCK")"
exec 9>>"$LOCK"
if ! flock --exclusive --nonblock 9; then
  printf 'The project write lease is already held; no agent command was started.\n' >&2
  exit 75
fi

# Close the state/lease race: the mode may have changed after the first read but
# before this process acquired the lease.
MODE_AFTER_LOCK="$(python3 - "$STATE" <<'PY'
import json, sys
with open(sys.argv[1], encoding='utf-8') as handle:
    print(json.load(handle).get('mode', 'observe_only'))
PY
)"
if [[ "$MODE_AFTER_LOCK" != "cooperative" ]]; then
  printf 'Agent writes are no longer allowed; current mode is %s.\n' "$MODE_AFTER_LOCK" >&2
  exit 77
fi

export CODE_OBSERVATORY_AGENT_MODE=cooperative_write
export CODE_OBSERVATORY_PROJECT="$PROJECT"
cd "$PROJECT"
exec "$@"
