#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

section() {
  printf '\n================================================================================\n%s\n================================================================================\n' "$1"
}

section 'Repository policy'
python3 qa/tools/policy-check.py

section 'Launcher behavior'
qa/tests/launcher.sh

section 'Project isolation'
qa/tests/project-isolation.sh

section 'Project switching and Git ownership'
qa/tests/project-switching.sh

section 'Startup responsiveness'
qa/tests/startup-responsiveness.sh

section 'Responsive GUI behavior'
qa/tests/responsive-ui.sh

section 'Reported compiler regressions'
qa/tests/compile-regressions.sh

section 'Observe workspace architecture'
qa/tests/observe-workspace.sh

section 'Observe actions and progressive navigation'
qa/tests/observe-actions.sh

section 'Audit taxonomy and Inspect architecture'
qa/tests/audit-taxonomy.sh

section 'Rust lexical structure'
python3 qa/tools/rust-lexical-check.py

section 'Formatting'
cargo fmt --all --check

section 'Workspace check'
cargo check --workspace --all-targets --all-features

section 'Clippy'
cargo clippy --workspace --all-targets --all-features -- -D warnings

section 'Tests'
cargo test --workspace --all-features

section 'Documentation'
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps

printf '\nAll Code Observatory validation passed.\n'
