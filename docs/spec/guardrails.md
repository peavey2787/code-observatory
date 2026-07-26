# Guardrails and generic locks

## Basic policy

The basic policy intentionally exposes only common project choices:

- automatic background review on or off;
- maximum lines per file;
- maximum functions per file;
- maximum lines per function;
- maximum estimated complexity per function;
- minimum readability score;
- minimum imported coverage;
- maximum estimated duplication;
- review debounce and Git history depth.

These defaults are opinions, not universal truths. Every subjective threshold is configurable. When automatic review is disabled, the GUI exposes a manual Review now action and ignores duplicate clicks while a review is already running.

## Advanced policy

The advanced policy contains less frequently changed controls:

- include/exclude globs;
- maximum analyzed file size;
- periodic reconciliation interval;
- readability weights;
- impact breadth;
- per-language threshold overrides;
- metric-regression sensitivity;
- opt-in direct validation commands and timeouts;
- structure locks.

Basic and advanced files are saved in external per-project state. Editing policy never creates or changes files inside the inspected repository.

## Generic structure locks

A structure lock is a named projection of the repository. It consists of roots, optional include/exclude globs, and independent controls for additions, removals, and dependency edges. The same mechanism can protect architecture boundaries, test layouts, generated interfaces, deployment manifests, documentation structure, or any path-defined subsystem.

Capturing a baseline writes JSON to the project’s external state directory. Future snapshots compare the current projection against that baseline. The mechanism is local by design; a future explicit export/import workflow is required before sharing baselines between users.

## Metric interpretation

Complexity and readability are heuristic when compiler semantics are unavailable. Duplication is based on normalized five-line shingles both within and across files. Coverage is exact only relative to the imported LCOV report. These values are signals for review, not mathematical proofs of maintainability.
