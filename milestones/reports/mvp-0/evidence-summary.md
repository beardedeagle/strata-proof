# mvp-0 Evidence Summary

`mvp-0` establishes the narrow distributed trust substrate.

Evidence:

- `transport.accept.cluster.mtls-basic.str` exercises mutually authenticated encrypted transport under `mantle.transport.strict.mtls-local.v1`.
- `transport.transport_auth_failed.cluster.unauthenticated-peer.str` proves unauthenticated peer rejection.
- `transport.transport_auth_failed.cluster.downgraded-mode.str` proves downgraded-mode rejection.
- `transport.auth.success.json` records accepted transport authentication.
- `transport.auth.denied.json` records `transport_auth_failed` evidence.
- `observability.jsonl` records accepted and rejected transport events.

Boundary:

- This is a local deterministic single-cluster evidence fixture.
- It does not claim production certificate lifecycle or richer transport profile support.
