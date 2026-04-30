# mvp-2 Conformance Matrix

## Implemented

- Minimal heartbeat profile declaration: `mantle.heartbeat.fixed.v1`.
- Minimal partition profile declaration: `mantle.partition.per_pair.v1`.
- Typed partition failure evidence through `partition_observed`.
- Minimal distributed supervision observation for a remote child.
- Distributed observability baseline and `observability.schema.json`.

## Rejected

- Silent timeout presented as success.
- Partitioned operation accepted without admissible semantics.
- Out-of-subset distributed supervision treated as implemented.

## Deferred

- SWIM and phi-accrual heartbeat profiles.
- Gossip and quorum partition profiles.
- Full reconciliation handler execution.

## Not In Claim

- Consensus partition detection.
- Cross-cluster supervision.
- Production failure detector tuning.
