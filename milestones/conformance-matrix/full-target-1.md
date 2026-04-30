# full-target-1 Conformance Matrix

**Milestone:** `full-target-1`
**Evaluator Status:** `passed`
**Closure Status:** `passed`

Real Distributed Strata Source, Ports, Protocols, And Components

## Implemented

| Capability | Status |
| --- | --- |
| distributed source syntax is parsed, formatted, lowered, checked, and harness-evaluated | implemented |
| remote authority, artifact identity, typed failure paths, protocol boundaries, and component composition reject when missing | implemented |
| unsupported pseudo-statement source remains rejected | implemented |
| accepted source syntax is required to remain consumable by the full-target-3 source-to-runtime execution gate | implemented |

## Mechanical Checks

| Check | Status |
| --- | --- |
| `positive_remote_source_accept_success` | verified |
| `positive_boundary_accept_success` | verified |
| `remote_send_authority_rejection_success` | verified |
| `missing_artifact_identity_rejection_success` | verified |
| `forged_local_identity_rejection_success` | verified |
| `failure_path_rejection_success` | verified |
| `protocol_authority_rejection_success` | verified |
| `component_composition_rejection_success` | verified |
| `pseudo_statement_rejection_success` | verified |

## Rejected

| Scenario | Status |
| --- | --- |
| remote-send.authority_denied.full-target-1.missing-remote-send-authority.str | rejected |
| remote-spawn.feature_declaration_mismatch.full-target-1.missing-artifact-identity.str | rejected |
| remote-reference.unsupported_claim_surface.full-target-1.forged-local-only-identity.str | rejected |
| remote.runtime_invariant_failed.full-target-1.failure-path-represented-as-success.str | rejected |
| protocol.authority_denied.full-target-1.missing-boundary-authority.str | rejected |
| component.feature_declaration_mismatch.full-target-1.missing-component-composition.str | rejected |
| syntax.unsupported_feature.full-target-1.pseudo-statement-masquerading-as-source.str | rejected |

## Deferred

| Surface | Status |
| --- | --- |
| repository fetch and policy substrate remain owned by full-target-2 | deferred |
| richer runtime profile behavior remains owned by full-target-3 | deferred |
| broader IFC, constant-time, and revocation profiles remain owned by full-target-4 | deferred |
| upgrade, federation, and publication closure remain later milestones | deferred |

## Source-To-Runtime Execution Gate

The accepted distributed actor syntax must be a real input to later execution, not a syntax-only endpoint. `full-target-1` cannot be treated as final language progress unless its accepted checked `.str` actor surface lowers into typed IR that the `full-target-3` source-to-runtime execution gate can consume.

## Spec Alignment Check

The milestone expands source syntax only where parser, formatter, typed IR, checker, harness, corpus, diagnostic artifacts, conformance matrix, and reports agree. Syntax admission alone is not completion unless the admitted actor surface can feed the full-target-3 source-to-runtime execution gate.
