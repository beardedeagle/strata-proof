# full-target-3 Conformance Matrix

**Milestone:** `full-target-3`
**Evaluator Status:** `passed`
**Closure Status:** `passed`

Mantle Runtime Profiles, Distributed Supervision, Partition, And Reconciliation

## Implemented

| Capability | Status |
| --- | --- |
| runtime feature declarations cover process, mailbox, transport, membership, heartbeat, partition, causality, resource, and performance envelope evidence | implemented |
| distributed supervision outcomes are typed and observable | implemented |
| partition, duplicate survival, unreachable child, and reconciliation outcomes fail closed where unsupported | implemented |

## Mechanical Checks

| Check | Status |
| --- | --- |
| `runtime_profile_breadth_success` | verified |
| `source_to_runtime_execution_success` | verified |
| `source_to_runtime_failure_observed` | verified |
| `partition_visible_reconciliation_success` | verified |
| `mailbox_overflow_rejection_success` | verified |
| `scheduler_non_progress_observability_success` | verified |
| `resource_exhaustion_rejection_success` | verified |
| `effect_driver_denial_visible_success` | verified |
| `silent_timeout_rejection_success` | verified |
| `unsupported_partition_semantics_rejection_success` | verified |
| `heartbeat_suppression_rejection_success` | verified |
| `transport_mismatch_rejection_success` | verified |
| `membership_validity_window_rejection_success` | verified |
| `reconciliation_authority_widening_rejection_success` | verified |
| `duplicate_survival_observability_success` | verified |
| `cross_cluster_without_federation_rejection_success` | verified |

## Rejected

| Scenario | Status |
| --- | --- |
| mailbox.runtime_invariant_failed.full-target-3.overflow-presented-as-success.str | rejected |
| scheduler.runtime_invariant_failed.full-target-3.non-progress-hidden.str | rejected |
| resource.runtime_invariant_failed.full-target-3.exhaustion-as-success.str | rejected |
| effect-driver.authority_denied.full-target-3.denial-hidden.str | rejected |
| partition.runtime_invariant_failed.full-target-3.silent-timeout-success.str | rejected |
| partition.unsupported_feature.full-target-3.operation-without-partition-semantics.str | rejected |
| heartbeat.unsupported_feature.full-target-3.suppression-without-profile-outcome.str | rejected |
| transport.feature_declaration_mismatch.full-target-3.downgrade-or-wire-mismatch.str | rejected |
| membership.authority_denied.full-target-3.validity-window-violation.str | rejected |
| reconciliation.authority_denied.full-target-3.handler-widens-authority.str | rejected |
| supervision.runtime_invariant_failed.full-target-3.duplicate-survival-hidden.str | rejected |
| supervision.unsupported_feature.full-target-3.cross-cluster-without-federation.str | rejected |
| runtime.runtime_invariant_failed.full-target-3.source-runtime-type-failure.str | rejected |

## Deferred

| Surface | Status |
| --- | --- |
| broader IFC, CT, and revocation profile expansion remains owned by full-target-4 | deferred |
| upgrade and federation stay unavailable until full-target-5 and full-target-6 | deferred |

## Source-To-Runtime Execution Gate

Required gate: a checked `.str` actor program must follow `parse -> check -> typed IR -> interpreter/codegen/lowering -> Mantle source-runtime execution -> observable success/failure evidence`. Current status: verified.

## Spec Alignment Check

Runtime evidence keeps local and remote references, typed failure behavior, explicit profile declaration, fail-closed resource handling, and observability ownership separate. This milestone is not closed unless a checked `.str` actor program is lowered or interpreted into Mantle execution and produces observable runtime evidence.
