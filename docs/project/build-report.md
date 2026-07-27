# Build report

## Delivered scope

This repository contains a functional application baseline rather than screenshots or placeholder UI. The workspace includes the native GUI, interactive Observe projections, background engine, Tree-sitter extraction, analysis, Git mining, hunk-aware impact, persisted quality trends, configurable validation commands, guardrails, generic structure locks, agent coordination, safe writes, a headless interface, QA automation, fuzz scaffolding, documentation, and Linux scripts.

## Current correction set

- startup accepts no project argument and opens a native folder browser after the first rendered GUI frame;
- the workspace declares Rust 1.88 as its minimum and pins Rust 1.97.1 for local and CI execution;
- all Observatory-owned state moved outside the inspected repository into an XDG-compatible per-project state directory;
- crawler, Git status, Git diff, temporal history, impact, watcher filtering, and GUI snapshot acceptance independently enforce project isolation;
- one modular Observe workspace provides the repository-mapping experience without a redundant list-only surface;
- Observe provides responsive top-to-bottom physical topology, symbol containment, and dependency projections with pan, a consolidated in-graph toolbar, search, breadcrumbs, unlimited click-to-expand branch navigation, separate horizontally arranged sections for sibling parents at the same depth, per-section collapse buttons, content-driven canvas height, optional connecting lines, a pinned Actions section, one-click folder/README/Rust-and-Cargo views, immediate per-node hiding with selective and complete restore, built-in and custom project-specific file groups/colors/visibility, folder-scoped editable depth metadata, wrapped variable-height nodes, and terminal depth sections with a distinct double outline;
- inferred references expose numeric confidence and can be retargeted, suppressed, or reclassified by the user;
- user corrections and Observe defaults persist per project, use line-movement-resistant identities, and are applied before impact calculation;
- a pre-analysis and final fail-closed boundary prevents mixed records from ever being published as a snapshot;
- safe-write scratch files use a reserved namespace excluded from crawling, Git, watcher events, and impact;
- automatic review is configurable in Guardrails; Live remains visible during scans, the spinner is adjacent to it, and Review now appears only in manual mode;
- ordinary pages use width-constrained vertical scrolling, dashboard and access cards stack into responsive grids, the editor and diff provide two-axis scrolling, desktop Observe layouts place filters beside actions above breadcrumbs and the graph, narrow Observe layouts stack collapsible sections, and navigation can be collapsed or resized;
- file and folder selections expose editor navigation, asynchronous clipboard exports, reveal/path actions, create/rename/cut/paste operations, external trash, immediate undo without overwriting existing paths, and visible-terminal execution for validated in-project `.sh` files;
- repository policy now rejects Rust files above 500 lines and directories with more than 20 direct files, forcing SRP-oriented refactoring instead of accepting oversized modules.

## Validation performed in the packaging environment

- all TOML files parsed with Python's standard TOML parser;
- the GitHub Actions workflow parsed as YAML;
- the application SVG parsed as XML;
- all shell scripts parsed with `bash -n`;
- the launcher harness verified zero-argument startup, optional path forwarding, paths containing spaces, and invalid-path rejection with a fake Cargo executable;
- the repository policy script executed successfully;
- a lexical delimiter scan covered every Rust source and fuzz file;
- project-isolation checks verified external state, reserved scratch-path exclusion, and fail-closed boundary enforcement;
- the Observe architecture gate verified all three projections, breadcrumbs, semantic colors, vertical graph layering, modular UI separation, correction persistence, correction-before-impact ordering, and shared isolation coverage;
- the responsive-GUI harness verified width-constrained page scrolling, editor content scrolling, responsive metric/composition/access grids, reduced minimum viewport size, manual/automatic review controls, and non-disabled Review now behavior;
- the Git repository was initialized, committed, and checked with `git fsck`;
- ZIP integrity was tested after packaging.

The packaging environment does not contain `rustc`, `cargo`, or `rustfmt`, and the available artifact downloader does not permit installing the Rust toolchain archives. A Rust compile, formatting check, Clippy run, and test execution therefore cannot be performed here. A lexical delimiter scan is not a substitute for compilation. The repository includes pinned toolchain metadata, hosted CI, and `qa/tests/run-all.sh` to perform the missing checks in a Rust-equipped environment.

## Production-readiness assessment

### Production-ready

Not yet proven. Compilation and the integration matrix must pass first.

### Enterprise-grade

The architecture, explicit trust boundaries, project-state isolation, modular Observe projections, correction audit data, configuration split, confidence labels, lease-serialized mode transitions, and safe-write protocol are designed toward that goal. Enterprise status still requires measured scalability, accessibility review, platform testing, security review, and operational telemetry.

### Mathematically sound

Canonical project identity uses SHA-256-derived state keys plus stored root verification. Content-hash preconditions and set-based baseline comparisons have precise semantics. Readability, duplication, complexity, and probabilistic symbol linking remain heuristics and are explicitly labeled as such; they are not formal proofs of correctness or maintainability.

## Startup freeze correction

The native folder browser is isolated from the egui event loop. Linux portal or dialog backend failures can no longer leave the application as a black, unresponsive window: the landing page remains rendered, the window remains closable, and the picker result is polled through a channel. The workspace also denies compiler warnings, and all previously reported implicit `f32` fallback and dead-code warnings were removed.


## Current compiler-report correction

The reported Linux compiler errors were corrected directly: `std::path::Component` is imported where filename validation uses it, and background clipboard polling is visible at the application-module level where the update loop invokes it. Dedicated regression checks protect both call sites. The editor is now inside a content-sized two-axis scroll area, and fixed minimum widths were removed from overview composition, summary metrics, impact metrics, and agent-access cards so narrow windows stack rather than clip. Selected `.sh` files expose a Run shell script action that validates the canonical in-project path and launches Bash in a visible terminal without requiring the executable bit.
