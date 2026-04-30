# full-target-2 Evidence Summary

Evaluator status: `passed`
Closure status: `passed`

## Evidence-Derived Checks

- `repository_admission_accept_success`: passed
- `semantic_evidence_bound_success`: passed
- `semantic_equivalence_witness_bound_success`: passed
- `semantic_diff_bound_success`: passed
- `unsigned_artifact_rejection_success`: passed
- `stale_artifact_rejection_success`: passed
- `typehash_mismatch_rejection_success`: passed
- `repository_possession_as_execution_authority_rejection_success`: passed
- `policy_denial_rejection_success`: passed
- `stale_semantic_edit_plan_rejection_success`: passed
- `authority_manifest_match_success`: passed
- `authority_manifest_mismatch_rejection_success`: passed
- `protocol_manifest_mismatch_rejection_success`: passed
- `diagnostic_set_catalog_coverage_success`: passed
- `diagnostic_set_without_catalog_rejection_success`: passed

## Source-To-Runtime Execution Gate

Repository, semantic, provenance, and attestation artifacts must bind the same source identity that later executes. Artifact possession, semantic manifests, and edit plans do not satisfy the source-to-runtime execution gate by themselves.

## Spec Alignment Check

Semantic artifacts describe and validate canonical identity, but they do not authorize execution without repository, policy, provenance, and attestation admission.

## Claim Boundary

The milestone is complete only when the run result is generated from evaluator checks, not from static artifact labels, and when the source-to-runtime execution gate for the full-target band is satisfied by checked `.str` actor source executing through Mantle.
