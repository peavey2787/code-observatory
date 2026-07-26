# Data flow

```text
filesystem events ─► engine debounce ─► crawler ─► parsed files
                                             │
                                             ├─► metrics / duplication / LCOV
                                             ├─► symbol and call graph
Git status/diff/history ──────────────────────┤
structure baselines / access state ──────────┤
                                             ▼
                                  immutable ProjectSnapshot
                                             │
                                  channel to GUI / JSON CLI
```

Snapshots are immutable after publication. The UI can safely retain an older snapshot while a new scan runs. The next snapshot replaces it as one unit, avoiding partially updated panels.


## Continuous regression and validation lane

After static analysis and Git impact are assembled, the engine records a distinct metric snapshot under `.observatory/cache/metrics.jsonl`. The previous and current points are compared using the advanced regression thresholds. Optional `[[validation_commands]]` execute as direct processes without a shell, with null stdin, bounded output retention, and a configured timeout. Non-passing runs become review alerts and remain available in the Continuous Review view.
