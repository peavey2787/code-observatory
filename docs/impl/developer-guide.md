# Developer guide

## Build and run

```bash
./scripts/run-linux.sh
```

With no argument, the GUI opens a native folder browser. A startup path is optional:

```bash
./scripts/run-linux.sh /path/to/project
```

## Component rules

- Domain types do not perform I/O.
- Project-state location and persistence are isolated in `observatory-project-state`.
- Configuration loading does not run analysis.
- Query packs contain syntax knowledge; analysis code does not branch on grammar node names.
- Git operations use short-lived `git` subprocesses and never modify the repository.
- The engine owns watcher timing and snapshot assembly, not UI state.
- The GUI never writes source text with `std::fs::write`; it must use `observatory-guard`.
- Every inferred edge must expose confidence and a stable correction identifier.
- Observatory-owned state must never be written inside the inspected repository.
- New configuration belongs in basic policy only when most teams are likely to use it routinely.

## Adding analysis

Prefer a small module in `observatory-analysis` that consumes existing domain records. Avoid adding language branches unless the information cannot be expressed through Tree-sitter query captures.

## Adding a view

Create a focused module under `crates/observatory-app/src/app/`, implement an `ObservatoryApp` method, add the view enum entry, and keep write actions explicit. Observe projections belong under `app/observe/` and must keep graph construction, canvas interaction, selection actions, clipboard work, and guarded file-management concerns separate. Background work belongs in the engine.
