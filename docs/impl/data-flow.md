# Data flow

```text
filesystem events ─► engine debounce ─► crawler ─► parsed files
                                             │
                                             ├─► metrics / duplication / LCOV
                                             ├─► symbol and call graph
Git status/diff/history ──────────────────────┤
external policy / baselines / corrections ───┤
                                             ▼
                              fail-closed project boundary
                                             │
                              corrected impact calculation
                                             │
                              final fail-closed boundary
                                             ▼
                                  immutable ProjectSnapshot
                                             │
                                  channel to GUI / JSON example
```

Snapshots are immutable after publication. The UI can safely retain an older snapshot while a new scan runs. The next snapshot replaces it as one unit, avoiding partially updated panels. A snapshot is accepted only when its canonical root matches the project currently open in the GUI.

## Project-owned versus Observatory-owned data

Project source, tests, manifests, and Git metadata remain under the selected root. Observatory policies, access state, backups, metric history, validation output, structure baselines, view preferences, and reference corrections live under the external per-project state directory. The watcher observes only the project root, while explicit settings changes request a new review directly.

## Continuous regression and validation lane

After corrected references and Git impact are assembled, the engine records a distinct metric snapshot under the external project cache. The previous and current points are compared using advanced regression thresholds. Optional `[[validation_commands]]` execute as direct processes without a shell, with null stdin, bounded output retention, and a configured timeout. Non-passing runs become review alerts and remain available in Continuous Review.
