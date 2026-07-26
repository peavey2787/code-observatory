# System tests

`run-all.sh` is the single master validation command. Cross-crate integration tests should be added here when they require a real temporary Git repository or full GUI-independent engine run.

`launcher.sh` verifies zero-argument startup, optional path forwarding, paths containing spaces, and fail-fast handling for invalid paths without compiling the GUI.

`project-isolation.sh` verifies external per-project state and agent-wrapper path isolation.

- `observe-workspace.sh` enforces one modular Observe workspace, all three projections, persistent corrections, stable inference identities, correction ordering, and the shared fail-closed project boundary.
