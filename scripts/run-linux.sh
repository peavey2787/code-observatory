#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

usage() {
  cat <<'USAGE'
Usage:
  ./scripts/run-linux.sh
  ./scripts/run-linux.sh /path/to/project
  ./scripts/run-linux.sh --project /path/to/project

With no project path, Code Observatory opens a native folder browser after the
window appears. Supplying a path remains an optional startup shortcut.
USAGE
}

PROJECT=""
case "$#" in
  0)
    ;;
  1)
    if [[ "$1" == "--help" || "$1" == "-h" ]]; then
      usage
      exit 0
    fi
    PROJECT="$1"
    ;;
  2)
    if [[ "$1" != "--project" ]]; then
      usage >&2
      exit 2
    fi
    PROJECT="$2"
    ;;
  *)
    usage >&2
    exit 2
    ;;
esac

command -v cargo >/dev/null 2>&1 || {
  printf 'cargo was not found. Install Rust with rustup, then run this script again.\n' >&2
  exit 69
}

ARGS=()
if [[ -n "$PROJECT" ]]; then
  if [[ ! -d "$PROJECT" ]]; then
    printf 'Project path is not a directory: %s\n' "$PROJECT" >&2
    exit 66
  fi
  PROJECT="$(cd -- "$PROJECT" && pwd -P)"
  ARGS+=("$PROJECT")
fi

cd "$ROOT_DIR"
exec cargo run --release -p code-observatory-app -- "${ARGS[@]}"
