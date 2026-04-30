# full-target-4 Evidence Summary

Evaluator status: `passed`
Closure status: `passed`

## Evidence-Derived Checks

- `ifc_boundary_accept_success`: passed
- `ct_declared_backend_accept_success`: passed
- `revocation_causal_propagation_success`: passed
- `security_profiles_source_runtime_bound_success`: passed
- `ifc_illegal_transfer_rejection_success`: passed
- `ifc_policy_without_declaration_rejection_success`: passed
- `network_constant_time_claim_rejection_success`: passed
- `attested_ct_without_evidence_rejection_success`: passed
- `secret_dependent_index_rejection_success`: passed
- `future_use_after_revocation_rejection_success`: passed
- `revocation_propagation_without_evidence_rejection_success`: passed

## Source-To-Runtime Execution Gate

IFC, constant-time, and revocation claims must attach to the same checked `.str` actor source-derived runtime path. Security-profile evidence cannot close by proving isolated checker or runtime fixtures that are disconnected from executable `.str` actor source. Current status: verified.

## Spec Alignment Check

IFC, constant-time, and revocation claims expand only where checker, runtime, harness, and publication non-claims agree.

## Claim Boundary

The milestone is complete only when the run result is generated from evaluator checks, not from static artifact labels, and when the source-to-runtime execution gate for the full-target band is satisfied by checked `.str` actor source executing through Mantle.
