# Agent and file-safety specification

## Threats addressed

- an AI agent and user editing the same file concurrently;
- stale buffers silently overwriting newer changes;
- a crash during save leaving a partial file;
- a scanner holding source handles or locks for long periods;
- agents writing while the user believes writes are disabled;
- architecture snapshots changing without an alert.

## Safe editor protocol

1. read the file and record a BLAKE3 content hash;
2. acquire the project advisory write lease only for the save operation, unless the GUI already holds it in locked mode;
3. verify the target remains inside the canonical project root;
4. reject symbolic-link targets;
5. re-read and compare the current hash;
6. copy the existing file into a timestamped generation under external per-project state;
7. write a new file in the same directory with `create_new`;
8. flush and `fsync` the temporary file;
9. re-check the original hash while the lease is held;
10. replace the destination atomically on Unix;
11. `fsync` the containing directory;
12. retain the configured number of backup generations.

Any mismatch aborts without modifying the destination. The user's in-memory buffer remains available.

## Analysis protocol

Analysis performs complete reads and immediately closes files. It does not lock source files. A file observed in a temporary syntactically invalid state is reported as a parser gap and re-reviewed after subsequent events or periodic reconciliation.

## Agent modes

- `observe_only`: wrapped read-only sessions run under Bubblewrap with a read-only root filesystem; wrapped write sessions are denied.
- `cooperative`: wrapped write sessions may obtain the project lease, serializing them with the safe editor and other cooperating sessions. Arbitrary agent tools are not automatically given per-file optimistic hash semantics; integrations that replace files must implement the documented hash protocol.
- `locked`: wrapped agents are denied and the GUI holds the project lease.

Mode changes are serialized through the same project lease. A wrapped write session re-reads the access state after acquiring the lease, closing the check-then-lock race before it executes an agent command.

## Security boundary

Advisory locks and access state live outside the inspected repository and coordinate cooperating tools. They cannot prevent a process with the same filesystem permissions from directly opening a source file and ignoring the protocol. Strong prevention requires an OS boundary: a restricted account, container, VM, mount namespace, or access-control policy. The included wrapper is designed to be the only entry point used for AI-agent sessions.
