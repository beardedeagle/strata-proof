# full-target-3 Evidence Summary

Evaluator status: `passed`
Closure status: `passed`

## Evidence-Derived Checks

- `runtime_profile_breadth_success`: passed
- `source_to_runtime_execution_success`: passed
- `source_to_runtime_failure_observed`: passed
- `partition_visible_reconciliation_success`: passed
- `mailbox_overflow_rejection_success`: passed
- `scheduler_non_progress_observability_success`: passed
- `resource_exhaustion_rejection_success`: passed
- `effect_driver_denial_visible_success`: passed
- `silent_timeout_rejection_success`: passed
- `unsupported_partition_semantics_rejection_success`: passed
- `heartbeat_suppression_rejection_success`: passed
- `transport_mismatch_rejection_success`: passed
- `membership_validity_window_rejection_success`: passed
- `reconciliation_authority_widening_rejection_success`: passed
- `duplicate_survival_observability_success`: passed
- `cross_cluster_without_federation_rejection_success`: passed

## Source-To-Runtime Execution Gate

Required gate: a checked `.str` actor program must follow `parse -> check -> typed IR -> interpreter/codegen/lowering -> Mantle source-runtime execution -> observable success/failure evidence`. Current status: verified.

## Spec Alignment Check

Runtime evidence keeps local and remote references, typed failure behavior, explicit profile declaration, fail-closed resource handling, and observability ownership separate. This milestone is not closed unless a checked `.str` actor program is lowered or interpreted into Mantle execution and produces observable runtime evidence.

## Claim Boundary

The milestone is complete only when the run result is generated from evaluator checks, not from static artifact labels, and when the source-to-runtime execution gate for the full-target band is satisfied by checked `.str` actor source executing through Mantle.
