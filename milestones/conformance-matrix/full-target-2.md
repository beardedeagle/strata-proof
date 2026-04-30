# full-target-2 Conformance Matrix

**Milestone:** `full-target-2`
**Evaluator Status:** `passed`
**Closure Status:** `passed`

Artifact, Policy, Repository, And Semantic Evidence Substrate

## Implemented

| Capability | Status |
| --- | --- |
| repository fetch and admission are explicit artifact boundaries | implemented |
| artifact identity, schema, typehash, freshness, and policy admission are checked before execution | implemented |
| semantic, authority, protocol, component, diagnostic, schema, query, diff, edit, and equivalence evidence is bound to canonical source identity | implemented |
| trust and build policy summaries are bound to provenance and attestation evidence | implemented |

## Mechanical Checks

| Check | Status |
| --- | --- |
| `repository_admission_accept_success` | verified |
| `semantic_evidence_bound_success` | verified |
| `semantic_equivalence_witness_bound_success` | verified |
| `semantic_diff_bound_success` | verified |
| `unsigned_artifact_rejection_success` | verified |
| `stale_artifact_rejection_success` | verified |
| `typehash_mismatch_rejection_success` | verified |
| `repository_possession_as_execution_authority_rejection_success` | verified |
| `policy_denial_rejection_success` | verified |
| `stale_semantic_edit_plan_rejection_success` | verified |
| `authority_manifest_match_success` | verified |
| `authority_manifest_mismatch_rejection_success` | verified |
| `protocol_manifest_mismatch_rejection_success` | verified |
| `diagnostic_set_catalog_coverage_success` | verified |
| `diagnostic_set_without_catalog_rejection_success` | verified |

## Rejected

| Scenario | Status |
| --- | --- |
| repository.artifact_admission_denied.full-target-2.unsigned-artifact.str | rejected |
| repository.artifact_admission_denied.full-target-2.stale-metadata.str | rejected |
| archive.typehash_mismatch.full-target-2.fetch-typehash-mismatch.str | rejected |
| authority.authority_denied.full-target-2.repository-possession-as-execution-authority.str | rejected |
| policy.policy_denied.full-target-2.admission-denial-disguised-as-success.str | rejected |
| semantic.runtime_invariant_failed.full-target-2.stale-semantic-edit-plan.str | rejected |
| authority.feature_declaration_mismatch.full-target-2.authority-manifest-mismatch.str | rejected |
| protocol.feature_declaration_mismatch.full-target-2.protocol-manifest-mismatch.str | rejected |
| diagnostic.feature_declaration_mismatch.full-target-2.diagnostic-set-without-catalog-entry.str | rejected |

## Deferred

| Surface | Status |
| --- | --- |
| richer runtime profile breadth remains owned by full-target-3 | deferred |
| broader security profiles remain owned by full-target-4 | deferred |
| upgrade, federation, and publication closure remain later milestones | deferred |

## Source-To-Runtime Execution Gate

Repository, semantic, provenance, and attestation artifacts must bind the same source identity that later executes. Artifact possession, semantic manifests, and edit plans do not satisfy the source-to-runtime execution gate by themselves.

## Spec Alignment Check

Semantic artifacts describe and validate canonical identity, but they do not authorize execution without repository, policy, provenance, and attestation admission.
