# Threat model

## Protected assets

- source-file integrity;
- user edits in memory;
- structure-lock baselines;
- accuracy labels on inferred relationships;
- repository availability during continuous review.

## Failure modes and controls

| Failure mode | Control |
|---|---|
| stale editor overwrites agent edit | expected content hash checked twice while lease is held |
| process crashes mid-write | temporary same-directory file, flush, sync, replace |
| unexpected replacement target | canonical-root check and symbolic-link rejection |
| watcher misses event | periodic full reconciliation |
| file is temporarily incomplete | parse gap alert, no destructive action, later rescan |
| agent writes while denied | wrapper checks state; locked GUI holds advisory lease |
| non-cooperating process bypasses gate | documented OS-boundary requirement |
| probabilistic edge shown as certain | confidence carried in domain and displayed in UI |
| baseline drifts silently | added/removed path and edge comparison alerts |
| Observatory state appears as project change | external state directory plus crawler/Git/GUI root isolation |
| inferred dependency is wrong | visible confidence plus per-project retarget/suppress correction |
