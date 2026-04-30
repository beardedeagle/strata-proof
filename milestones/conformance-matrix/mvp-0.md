# mvp-0 Conformance Matrix

## Implemented

- Narrow single-cluster identity representation for two local fixture nodes.
- Mutually authenticated encrypted transport represented by `mantle.transport.strict.mtls-local.v1`.
- Runtime feature declaration for the distributed path.
- Explicit `transport_auth_failed` evidence for unauthenticated peers and downgraded modes.

## Rejected

- Unauthenticated peer acceptance.
- Downgraded or policy-denied transport mode.
- Distributed execution without declared remote support.

## Deferred

- Rich transport profile families.
- Session resumption, congestion-control, and operational TLS stack integration.
- Cross-cluster transport.

## Not In Claim

- Federation.
- Performance claims.
- Production certificate lifecycle.
