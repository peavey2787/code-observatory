# Code Observatory

Code Observatory is a Rust desktop application for understanding and governing a live codebase. It is intentionally not editor-first. The primary workflow is to observe structure, symbols, references, Git changes, quality trends, architectural locks, regressions, and impact before touching source text.

<p align="center">
  <img
    src="assets/code-observatory-logo.png"
    alt="Code Observatory"
    width="760"
  />
</p>

## What is included

- A smooth native GUI built with `eframe`/`egui`.
- A four-layer crawler: physical topology, Tree-sitter symbols, probabilistic cross-references, and Git history.
- A responsive interactive Observe workspace with top-to-bottom physical topology, linked symbol/API neighborhoods, dependency views, breadcrumbs, unlimited branch expansion, sibling parent branches rendered as independent horizontal sections, per-section collapse controls, optional connection lines, one-click folder/README/Rust-and-Cargo views, immediately clickable per-node hiding with selective or complete restore, built-in and custom file groups with project-specific colors and visibility, folder-scoped depth names/descriptions/colors, visually distinct leaf-depth bands, wrapped variable-height nodes, double-click editing, exact Review-to-file navigation, and a pinned Actions section with guarded file management and one-click terminal execution for selected `.sh` files.
- Per-project confidence corrections that retarget or suppress inferred links before impact is calculated.
- Built-in Tree-sitter query packs for Rust, Python, JavaScript, TypeScript/TSX, Go, C++, and C#.
- Optional automatic background review using filesystem notifications plus periodic reconciliation scans, persisted metric history, and configurable regression sensitivity.
- File, function, complexity, readability, duplication, coverage, and repository-size metrics.
- Hunk-aware changed API, behavior, caller, and test impact views with confidence labels, including removed definitions from `HEAD`.
- General structure locks for architecture, test layouts, or any path-defined subsystem.
- Basic and advanced configuration files, so normal use stays simple.
- Cooperative AI-agent access modes, an advisory write lease, a wrapper script, optimistic concurrency checks, backups, and atomic same-directory saves on Unix.
- A safe fallback code editor for deliberate edits.
- Opt-in, shell-free validation commands with timeouts and captured test output.
- A headless scanner example and one-command QA script.

## Start

```bash
./scripts/run-linux.sh
```

The application opens a native folder browser after its window appears. Choosing a startup project on the command line is optional:

```bash
./scripts/run-linux.sh /path/to/project
# or
./scripts/run-linux.sh --project /path/to/project
```

The equivalent Cargo commands are:

```bash
cargo run --release -p code-observatory-app
cargo run --release -p code-observatory-app -- /path/to/project
# or
cargo run --release -p code-observatory-app -- --project /path/to/project
```

The workspace requires Rust 1.88 or newer, uses Cargo resolver 3 for Rust-aware dependency selection, and pins Rust 1.97.1 for reproducible local runs. `rustup` selects that toolchain automatically from `rust-toolchain.toml`. Observatory-owned policies, access state, backups, baselines, history, and view corrections are stored outside the inspected repository under `${XDG_STATE_HOME:-$HOME/.local/state}/code-observatory/projects/<project-id>/`. Source files are only read during analysis, and the inspected tree is not modified unless the user explicitly saves a source edit.

## Agent access boundary

The observatory provides a practical cooperative gate. The wrapper derives the same external per-project state directory as the GUI:

1. `observe_only`: read-only agent sessions use Bubblewrap to mount the filesystem read-only; write sessions are denied.
2. `cooperative`: write sessions launched through `scripts/with-agent-access.sh` obtain the same project advisory lease used by the safe editor, serializing cooperating writers.
3. `locked`: the observatory holds the lease and the wrapper refuses agent access.

No user-space application can prevent an unrelated process with the same operating-system permissions from ignoring an advisory protocol. For strong isolation, run agents in a container, VM, restricted account, or filesystem sandbox. The GUI makes this trust boundary explicit instead of pretending an advisory lock is a security boundary.

## Tree-sitter scope

Tree-sitter standardizes parsing and query execution, but grammar node names are not fully standardized across languages. This repository therefore keeps language-specific knowledge in small declarative query packs rather than handwritten parsers or regular expressions. All indexing logic, graph construction, metrics, impact analysis, and UI behavior are shared.

## Repository structure

```text
crates/     Rust components
docs/       specifications, implementation notes, validation, project records
qa/         CI, fuzzing, tools, vectors, and system tests
examples/   runnable examples
external/   third-party integration notes
scripts/    development and runtime automation
```

## Validation

```bash
./qa/tests/run-all.sh
```

The validation script runs responsive-GUI and project-isolation harnesses, formatting, workspace checks, Clippy with warnings denied, tests, docs, and repository policy checks.

## Current engineering boundary

The repository is a complete, extensible application baseline. Probabilistic cross-language symbol resolution is intentionally identified as probabilistic; exact type resolution requires optional compiler/LSP integrations. Coverage is imported from LCOV when available. Project-specific test or validation commands can be added under `[[validation_commands]]` in the advanced policy; they execute directly without a shell. See `docs/project/build-report.md` and `docs/roadmap.md` for the validation boundary and next hardening steps.
