# Architecture

## Workspace components

| Crate | Responsibility |
|---|---|
| `observatory-domain` | Stable data contracts shared by analysis, engine, examples, and GUI |
| `observatory-project-state` | Canonical project identity, external state paths, Observe preferences/colors, and user reference corrections |
| `observatory-config` | Basic and advanced policy loading from external per-project state |
| `observatory-languages` | Tree-sitter grammar registry and declarative query packs |
| `observatory-analysis` | Crawling, metrics, duplication, coverage, references, guardrails, and impact |
| `observatory-git` | Git status, diff, recent history, and temporal coupling |
| `observatory-guard` | Agent access state, advisory lease, safe writes, external backups, and structure baselines |
| `observatory-engine` | Background watcher, correction application, debounce, reconciliation, and snapshot assembly |
| `code-observatory-app` | Native GUI, interactive Observe canvas, responsive selection actions, guarded file management, and explicit user actions |

## Dependency direction

```text
app ───────► engine ───────► analysis ───────► languages
 │             │                │
 │             ├──────────────► git
 │             ├──────────────► guard
 │             └──────────────► project-state
 ├──────────► config/guard
 └──────────► project-state/domain

config/guard/engine ───────► project-state
every operational crate ──► domain
```

The domain crate has no dependencies on operational crates. Project state depends only on domain contracts and filesystem primitives. Language query packs know syntax node names, while graph and metric logic remain language-neutral.

## Project isolation

The canonical project root is hashed into an external state directory:

```text
${XDG_STATE_HOME:-$HOME/.local/state}/code-observatory/projects/<project-id>/
```

This directory contains policies, Observe settings and corrections, access state, the project lease, backups, structure baselines, validation captures, and metric history. A shared project-boundary predicate rejects absolute paths, parent traversal, and `.observatory` paths across crawling, Git status, diff parsing, and temporal history. The engine performs fail-closed checks both before derived analysis and after impact calculation, the GUI rejects snapshots whose canonical root differs from the currently open project, and state-home paths inside the inspected project are refused. Atomic source-write scratch files use a reserved path namespace rejected by the same boundary. Observatory state therefore cannot appear as inspected source, a changed file, or impact evidence.

## Snapshot lifecycle

1. The initial project open always requests one review.
2. When automatic review is enabled, `notify` reports filesystem changes and periodic reconciliation supplies a second trigger.
3. The engine waits for the configured debounce interval and drains duplicate events.
4. The crawler performs transient reads and builds file/symbol records in parallel.
5. Duplication and coverage are applied.
6. Calls/imports are linked to candidate targets with confidence labels and stable edge identifiers.
7. Git status, diff, and temporal coupling are attached with Observatory-owned paths excluded.
8. A fail-closed project-boundary pass validates all source, symbol, reference, Git, and history records.
9. Structure baselines and quality guardrails generate alerts.
10. Saved user corrections suppress, retarget, or reclassify inferred edges.
11. Impact is calculated from corrected references, changed hunks, symbol ranges, and test candidates.
12. A final fail-closed boundary validates derived impact before publication.
13. Metrics are compared with external history and regression alerts are emitted.
14. Configured validation commands run directly without a shell and attach bounded output.
15. An immutable snapshot is sent to the GUI over a channel.

Periodic reconciliation protects against missed watcher events. High-churn generated directories are excluded from watcher-triggered rescans.

## Observe rendering

Observe rendering is split by responsibility. The workspace composes four explicit responsive sections—filters/settings, actions, breadcrumbs, and graph—and keeps graph geometry separate from painting:

- topology projection builds exact folder/file containment in vertical depth layers, carries folder-scoped band metadata, and marks terminal bands from the physical inventory;
- symbol projection builds Tree-sitter containment plus bounded incoming, outgoing, and unresolved reference neighborhoods for the selected file;
- dependency projection performs bounded breadth-first neighborhood expansion;
- breadcrumbs handle ancestor navigation without losing current context;
- the palette maps project-specific semantic categories to user-editable colors;
- the canvas handles pan, zoom, node/link hit testing, confidence rendering, and directional links;
- selection actions handle navigation, safe editing, asynchronous clipboard exports, guarded file management, and persisted corrections;
- Observatory Trash stores removed project items outside the inspected repository and supports an immediate undo path.

## Resolution confidence

- `exact` — direct fact, such as filesystem or syntax-tree containment, or a user-confirmed link;
- `high` — unique symbol-name target or import-supported target;
- `medium` — ambiguous name resolved by directory/import evidence;
- `low` — unresolved or weakly inferred call name retained for visibility.

The UI displays both the category and numeric score and never presents probabilistic links as compiler-proven facts.
