# System tests

`run-all.sh` is the single master validation command. Cross-crate integration tests should be added here when they require a real temporary Git repository or full GUI-independent engine run.

- `launcher.sh` verifies zero-argument startup, optional path forwarding, paths containing spaces, and fail-fast handling for invalid paths without compiling the GUI.
- `project-isolation.sh` verifies external per-project state and agent-wrapper path isolation.
- `startup-responsiveness.sh` ensures the native Linux folder browser cannot block the egui event loop and rejects the warning patterns fixed after the first real launch.
- `responsive-ui.sh` enforces scrollable application pages, responsive navigation, vertical Observe layering, breadcrumbs, project-specific semantic colors, and manual/automatic review behavior.
- `observe-workspace.sh` enforces one modular Observe workspace, all three projections, persistent corrections, stable inference identities, correction ordering, and the shared fail-closed project boundary.

- `observe-actions.sh` enforces the responsive selection-actions panel, asynchronous clipboard exports, guarded file management, external trash, root-first progressive topology expansion, hidden-line mode, and double-click-to-edit.
- `../tools/rust-lexical-check.py` provides a reproducible pre-compiler delimiter, comment, and string integrity check for every Rust source file.
