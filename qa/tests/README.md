# System tests

`run-all.sh` is the single master validation command. Cross-crate integration tests should be added here when they require a real temporary Git repository or full GUI-independent engine run.

`launcher.sh` verifies zero-argument startup, optional path forwarding, paths containing spaces, and fail-fast handling for invalid paths without compiling the GUI.
