# full-target-6 Conformance Matrix

**Milestone:** `full-target-6`
**Evaluator Status:** `passed`
**Closure Status:** `passed`

Federation And Cross-Cluster Boundaries

## Implemented

| Capability | Status |
| --- | --- |
| strata.dist.federation.v1 is admitted for a narrow cross-cluster path | implemented |
| federation policy and cross-cluster observability distinguish admission from denial | implemented |
| single-cluster and cross-cluster claims remain separate in the feature declaration | implemented |

## Mechanical Checks

| Check | Status |
| --- | --- |
| `federation_accept_success` | verified |
| `cross_cluster_without_profile_rejection_success` | verified |
| `federation_without_policy_rejection_success` | verified |
| `cross_cluster_delegation_widening_rejection_success` | verified |
| `federation_ifc_rejection_success` | verified |
| `federation_revocation_visibility_rejection_success` | verified |
| `federation_membership_window_rejection_success` | verified |
| `federation_protocol_negotiation_rejection_success` | verified |

## Rejected

| Scenario | Status |
| --- | --- |
| federation.unsupported_feature.full-target-6.cross-cluster-spawn-without-profile.str | rejected |
| federation.authority_denied.full-target-6.without-policy-admission.str | rejected |
| federation.authority_denied.full-target-6.delegation-widens-authority.str | rejected |
| federation.ifc_violation.full-target-6.label-flow-not-permitted-by-policy.str | rejected |
| federation.revocation_observed_denied.full-target-6.revocation-not-visible-at-boundary.str | rejected |
| federation.membership_denied.full-target-6.membership-window-violation.str | rejected |
| federation.feature_declaration_mismatch.full-target-6.protocol-negotiation-mismatch.str | rejected |

## Deferred

| Surface | Status |
| --- | --- |
| full-target publication remains owned by full-target-7 | deferred |

## Source-To-Runtime Execution Gate

Federation evidence must apply to source-declared cross-cluster actor behavior on the source-to-runtime path. Transport or policy fixtures do not satisfy the gate unless the admitted federation operation is derived from checked `.str` source and executable runtime boundaries.

## Spec Alignment Check

Cross-cluster authority is explicit policy admission, not a consequence of transport connectivity.
