# full-target-6 Evidence Summary

Evaluator status: `passed`
Closure status: `passed`

## Evidence-Derived Checks

- `federation_accept_success`: passed
- `cross_cluster_without_profile_rejection_success`: passed
- `federation_without_policy_rejection_success`: passed
- `cross_cluster_delegation_widening_rejection_success`: passed
- `federation_ifc_rejection_success`: passed
- `federation_revocation_visibility_rejection_success`: passed
- `federation_membership_window_rejection_success`: passed
- `federation_protocol_negotiation_rejection_success`: passed

## Source-To-Runtime Execution Gate

Federation evidence must apply to source-declared cross-cluster actor behavior on the source-to-runtime path. Transport or policy fixtures do not satisfy the gate unless the admitted federation operation is derived from checked `.str` source and executable runtime boundaries.

## Spec Alignment Check

Cross-cluster authority is explicit policy admission, not a consequence of transport connectivity.

## Claim Boundary

The milestone is complete only when the run result is generated from evaluator checks, not from static artifact labels, and when the source-to-runtime execution gate for the full-target band is satisfied by checked `.str` actor source executing through Mantle.
