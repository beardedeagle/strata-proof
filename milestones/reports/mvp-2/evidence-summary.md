# mvp-2 Evidence Summary

`mvp-2` adds typed partition visibility, minimal distributed supervision, and distributed observability.

Evidence:

- `partition.partition_observed.cluster.visible-failure.str` proves typed partition failure evidence.
- `supervision.accept.cluster.distributed-baseline.str` proves minimal distributed supervision observation.
- `partition.runtime_invariant_failed.cluster.silent-timeout-presented-as-success.str` prevents silent timeout success.
- `supervision.unsupported_feature.cluster.out-of-subset-distributed-supervision.str` preserves the admitted subset boundary.
- `observability.schema.json` records the required typed partition event surface.

Boundary:

- The local profile uses fixed heartbeat and per-pair partition detection.
- Rich SWIM, gossip, quorum, and reconciliation handler behavior remain deferred.
