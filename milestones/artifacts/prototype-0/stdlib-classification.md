# Prototype-0 Standard-Library Classification

This classification is intentionally tiny. If a surface is not listed here, it is not admitted in the first slice.

| Surface | Exact effects | May-behaviors | Determinism | Notes |
|---|---|---|---|---|
| `send_local` | `send` | none | `nondet` | mailbox acceptance is runtime-observable |
| `spawn_local` | `spawn`, `alloc` | none | `nondet` | process creation allocates runtime-managed state |
| `issue_lease` | `alloc` | none | `det` | local revocation wrapper allocation |
| `revoke` | none | none | `det` | local-only revocation state transition |
| `archive_derive` | `alloc` as needed | none | `det` | admitted generic archive surface only |
| `archive_validate` | `alloc` as needed | none | `det` | fail before typed access on invalid bytes |

## Excluded From This Classification

- filesystem operations
- network operations
- environment and arguments
- stdio
- clock and randomness
- foreign interfaces
