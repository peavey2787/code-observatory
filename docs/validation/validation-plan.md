# Validation plan

## Automated gates

The master script runs:

1. repository structure and source-size policy;
2. launcher, external project-state isolation, and modular Observe architecture harnesses;
3. `cargo fmt --check`;
4. workspace check across targets and features;
5. Clippy with warnings denied;
6. unit and integration tests;
7. documentation with warnings denied.

## Required integration tests before a hardened release

- real temporary Git repository with adds, deletes, renames, conflicts, and binary files;
- concurrent safe-write race between two processes, including executable permission preservation;
- simulated crash before and after destination replacement;
- structure baseline additions, removals, and dependency-edge drift;
- watcher burst coalescing, ignored-state filtering, and missed-event reconciliation;
- persisted metric-history append, reload, truncation, and regression threshold behavior;
- validation-command timeout, output bounds, nonzero exits, and shell-metacharacter handling;
- Bubblewrap read-only wrapper behavior and clear failure when the sandbox is unavailable;
- LCOV path normalization across Unix and Windows-style paths;
- every Tree-sitter query pack against representative and malformed fixtures;
- large-repository performance and memory ceilings;
- Wayland and X11 GUI smoke tests;
- agent wrapper denial/allowance for every mode.

## Accuracy validation

Cross-reference quality should be measured against compiler/LSP ground truth on a multilingual corpus. Precision and recall must be reported separately by language and confidence level. A target such as “90%” is a hypothesis until measured; the application does not hard-code that claim.
