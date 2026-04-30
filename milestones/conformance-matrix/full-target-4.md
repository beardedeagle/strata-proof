# full-target-4 Conformance Matrix

**Milestone:** `full-target-4`
**Evaluator Status:** `passed`
**Closure Status:** `passed`

Broader IFC, Constant-Time, And Revocation Profiles

## Implemented

| Capability | Status |
| --- | --- |
| broader IFC policy evidence is tied to declared component, archive, node, and cluster boundaries | implemented |
| constant-time evidence is bound to a declared backend model and preserves network timing non-claims | implemented |
| revocation propagation and lease evidence includes causal observability | implemented |

## Mechanical Checks

| Check | Status |
| --- | --- |
| `ifc_boundary_accept_success` | verified |
| `ct_declared_backend_accept_success` | verified |
| `revocation_causal_propagation_success` | verified |
| `security_profiles_source_runtime_bound_success` | verified |
| `ifc_illegal_transfer_rejection_success` | verified |
| `ifc_policy_without_declaration_rejection_success` | verified |
| `network_constant_time_claim_rejection_success` | verified |
| `attested_ct_without_evidence_rejection_success` | verified |
| `secret_dependent_index_rejection_success` | verified |
| `future_use_after_revocation_rejection_success` | verified |
| `revocation_propagation_without_evidence_rejection_success` | verified |

## Rejected

| Scenario | Status |
| --- | --- |
| ifc.ifc_violation.full-target-4.illegal-widened-boundary-transfer.str | rejected |
| ifc.unsupported_claim_surface.full-target-4.policy-without-declaration.str | rejected |
| ct.unsupported_claim_surface.full-target-4.network-constant-time-claim.str | rejected |
| ct.attestation_verification_failed.full-target-4.attested-profile-without-evidence.str | rejected |
| ct.constant_time_violation.full-target-4.secret-dependent-index.str | rejected |
| revocation.revocation_observed_denied.full-target-4.future-use-after-observation.str | rejected |
| revocation.unsupported_claim_surface.full-target-4.propagating-without-evidence.str | rejected |

## Deferred

| Surface | Status |
| --- | --- |
| upgrade and migration remain rejected until full-target-5 | deferred |
| federation remains rejected until full-target-6 | deferred |

## Source-To-Runtime Execution Gate

IFC, constant-time, and revocation claims must attach to the same checked `.str` actor source-derived runtime path. Security-profile evidence cannot close by proving isolated checker or runtime fixtures that are disconnected from executable `.str` actor source. Current status: verified.

## Spec Alignment Check

IFC, constant-time, and revocation claims expand only where checker, runtime, harness, and publication non-claims agree.
