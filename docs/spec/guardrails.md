# Guardrails and generic locks

## Basic policy

The basic file intentionally exposes only common team choices:

- maximum lines per file;
- maximum functions per file;
- maximum lines per function;
- maximum estimated complexity per function;
- minimum readability score;
- minimum imported coverage;
- maximum estimated duplication;
- review debounce and Git history depth.

These defaults are opinions, not universal truths. Every subjective threshold is configurable.

## Advanced policy

The advanced file contains less frequently changed controls:

- include/exclude globs;
- maximum analyzed file size;
- periodic reconciliation interval;
- readability weights;
- impact breadth;
- per-language threshold overrides;
- metric-regression sensitivity;
- opt-in direct validation commands and timeouts;
- structure locks.

## Generic structure locks

A structure lock is a named projection of the repository. It consists of roots, optional include/exclude globs, and independent controls for additions, removals, and dependency edges. The same mechanism can protect:

- architecture boundaries;
- test layouts;
- generated interfaces;
- deployment manifests;
- documentation structure;
- any path-defined subsystem.

Capturing a baseline writes JSON under `.observatory/locks/`. Future snapshots compare the current projection against that baseline. The baseline is reviewable and can be committed when team policy calls for it.

## Metric interpretation

Complexity and readability are heuristic when compiler semantics are unavailable. Duplication is based on normalized five-line shingles both within and across files. Coverage is exact only relative to the imported LCOV report. These values are signals for review, not mathematical proofs of maintainability.
