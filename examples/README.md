# Examples

## Headless scan

Produce the same repository snapshot used by the GUI as JSON:

```bash
cargo run -p observatory-headless -- /path/to/project > snapshot.json
```

This is useful for CI, custom dashboards, or validating guardrails without launching the desktop interface.
