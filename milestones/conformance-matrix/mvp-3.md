# mvp-3 Conformance Matrix

## Implemented

- Distributed IFC boundary evidence for the admitted archive and remote-operation path.
- Distributed CT boundary evidence for `mvp-local-rust-interpreter-distributed-boundary-v1`.
- Cluster-observed future-use revocation denial.
- Revocation observability through `revocation_observed_denied`.

## Rejected

- Unsupported distributed IFC surface.
- CT claim outside the declared distributed/backend model.
- Future remote capability use after observed cluster revocation.

## Deferred

- Broader IFC lattices.
- Broader backend CT guarantees.
- Rich revocation propagation and lease modes.

## Not In Claim

- Network constant-time guarantees.
- Federation revocation.
- Performance claims.
