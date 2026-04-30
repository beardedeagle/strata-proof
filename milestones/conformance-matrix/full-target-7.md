# full-target-7 Conformance Matrix

**Milestone:** `full-target-7`
**Evaluator Status:** `passed`
**Closure Status:** `passed`

Full-Target Closure

## Implemented

| Capability | Status |
| --- | --- |
| all full-target milestones are aggregated into one closure bundle | implemented |
| feature declaration, provenance, attestation, metrics, oracle results, redaction, and non-claims are bound to the same evidence set | implemented |
| publication language is limited to the exact evidenced feature declaration | implemented |

## Mechanical Checks

| Check | Status |
| --- | --- |
| `prior_full_target_milestones_evidenced_success` | verified |
| `closure_attestation_verification_success` | verified |
| `source_to_runtime_execution_closure_success` | verified |
| `metrics_reproducibility_success` | verified |
| `oracle_reproducibility_success` | verified |
| `redaction_policy_success` | verified |
| `non_claims_explicit_success` | verified |
| `publication_boundary_success` | verified |
| `recursive_trust_artifact_binding_success` | verified |
| `missing_milestone_evidence_rejection_success` | verified |
| `claim_without_run_result_rejection_success` | verified |
| `unverifiable_provenance_rejection_success` | verified |
| `unreproducible_metric_or_oracle_rejection_success` | verified |
| `redacted_material_included_rejection_success` | verified |
| `missing_source_runtime_evidence_rejection_success` | verified |
| `known_non_claim_omitted_rejection_success` | verified |

## Rejected

| Scenario | Status |
| --- | --- |
| publication.feature_declaration_mismatch.full-target-7.missing-milestone-evidence.str | rejected |
| publication.feature_declaration_mismatch.full-target-7.claim-without-run-result.str | rejected |
| publication.attestation_verification_failed.full-target-7.unverifiable-provenance.str | rejected |
| publication.runtime_invariant_failed.full-target-7.unreproducible-metric-or-oracle.str | rejected |
| publication.runtime_invariant_failed.full-target-7.redacted-material-included.str | rejected |
| publication.feature_declaration_mismatch.full-target-7.known-non-claim-omitted.str | rejected |
| publication.feature_declaration_mismatch.full-target-7.missing-source-runtime-evidence.str | rejected |

## Deferred

| Surface | Status |
| --- | --- |
| No later full-target milestone remains open in this branch. | deferred |

## Source-To-Runtime Execution Gate

Closure gate: `full-target-7` cannot publish a full-target claim unless the closure bundle includes provenance-bound evidence that a checked `.str` actor program executed through Mantle and produced observable success/failure evidence. Current status: verified.

## Spec Alignment Check

Closure publishes only the exact feature declaration supported by accumulated source, artifact, runtime, profile, upgrade, federation, harness, provenance, attestation, metric, oracle, redaction, and non-claim evidence. Closure is invalid if the source-to-runtime execution gate is absent, even when all generated artifacts are well shaped.
