# mvp-1 Conformance Matrix

## Implemented

- `RemotePid<P>` creation after remote-spawn acceptance.
- Remote send commit-or-return behavior over the admitted local single-cluster fixture.
- Pre-shared artifact admission for signed, fresh, policy-admitted artifacts.
- Explicit `artifact_admission_denied` failures for unsigned, stale, and policy-denied artifacts.

## Rejected

- Remote execution without authenticated transport.
- Remote execution without admitted artifact identity.
- Admission failure disguised as accepted execution.

## Deferred

- Repository-backed artifact fetch.
- Signed-on-demand distribution.
- Rich placement policies.

## Not In Claim

- Upgrade.
- Federation.
- Broad artifact repository operation.
