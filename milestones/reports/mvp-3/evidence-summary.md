# mvp-3 Evidence Summary

`mvp-3` adds distributed IFC, distributed CT boundary claims, and cluster-observed revocation evidence for the admitted subset.

Evidence:

- `ifc.accept.cluster.archive-boundary-preserved.str` covers distributed IFC boundary acceptance.
- `ifc.reject.cluster.illegal-remote-label-transfer.str` covers distributed IFC rejection.
- `ct.accept.cluster.admitted-backend-boundary.str` covers distributed CT boundary acceptance.
- `ct.unsupported_claim_surface.cluster.backend-outside-declaration.str` rejects undeclared backend claims.
- `revocation.revocation_observed_denied.cluster.future-use.str` proves `revocation_observed_denied` for future use after observed cluster revocation.
- `backend-model.json` declares the distributed CT backend model.
- `revocation.state-transition.cluster.future-use-denied.json` records the revocation state transition.

Boundary:

- This milestone claims only the admitted single-cluster boundary.
- Broader IFC lattices, network constant-time guarantees, and richer revocation modes remain deferred.
