# Architecture

## Workspace components

| Crate | Responsibility |
|---|---|
| `observatory-domain` | Stable data contracts shared by analysis, engine, CLI, and GUI |
| `observatory-config` | Basic/advanced policy loading and project-state initialization |
| `observatory-languages` | Tree-sitter grammar registry and declarative query packs |
| `observatory-analysis` | Crawling, metrics, duplication, coverage, references, guardrails, impact |
| `observatory-git` | Git status, diff, recent history, and temporal coupling |
| `observatory-guard` | Agent access state, advisory lease, safe writes, structure baselines |
| `observatory-engine` | Background watcher, debounce, periodic reconciliation, snapshot assembly |
| `code-observatory-app` | Native GUI and explicit user actions |

## Dependency direction

```text
app ───────► engine ───────► analysis ───────► languages
 │             │                │
 │             ├──────────────► git
 │             └──────────────► guard
 └──────────► config/domain/guard

all components ─────────────► domain
```

The domain crate has no dependencies on operational crates. Language query packs know syntax node names, while graph and metric logic remain language-neutral.

## Snapshot lifecycle

1. `notify` reports a filesystem change.
2. The engine waits for the configured debounce interval and drains duplicate events.
3. The crawler performs transient reads and builds file/symbol records in parallel.
4. Duplication and coverage are applied.
5. Calls/imports are linked to candidate targets with confidence labels.
6. Git status, diff, and temporal coupling are attached.
7. Structure baselines and quality guardrails generate alerts.
8. Impact is calculated from changed hunks, symbol ranges, references, and test candidates.
9. The current metrics are compared with persisted history and regression alerts are emitted.
10. Configured validation commands run directly without a shell and attach bounded output.
11. Metric history is appended under `.observatory/cache/`, and an immutable snapshot is sent to the GUI over a channel.

Periodic reconciliation protects against missed watcher events. High-churn generated directories and Observatory state are excluded from watcher-triggered rescans.

## Tree-sitter boundary

Tree-sitter provides a standard parser and query API. It does not guarantee identical node names in every grammar. The architecture confines those differences to query constants in `observatory-languages/src/registry.rs`. Adding a language does not require changes to traversal, graph, metrics, Git, engine, or UI code.

## Resolution confidence

- `exact`: direct fact, such as a changed public definition.
- `high`: unique symbol-name target or import-supported target.
- `medium`: ambiguous name resolved by directory/import/history evidence.
- `low`: unresolved call name retained for visibility.

The UI never silently presents probabilistic links as compiler-proven facts.
