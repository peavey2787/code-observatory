#!/usr/bin/env bash
set -Eeuo pipefail

for command in cargo rustc rustup git python3; do
  if ! command -v "$command" >/dev/null 2>&1; then
    printf 'Missing required command: %s\n' "$command" >&2
    exit 1
  fi
done

rustup component add rustfmt clippy

for optional in flock bwrap; do
  if ! command -v "$optional" >/dev/null 2>&1; then
    printf 'Optional command not found: %s (some agent-access modes will be unavailable)\n' "$optional" >&2
  fi
done

printf 'Development environment is ready.\n'
