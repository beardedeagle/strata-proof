# full-target-5 Evidence Summary

Evaluator status: `passed`
Closure status: `passed`

## Evidence-Derived Checks

- `upgrade_accept_success`: passed
- `upgrade_without_profile_rejection_success`: passed
- `upgrade_authority_widening_rejection_success`: passed
- `upgrade_archive_break_rejection_success`: passed
- `repository_possession_as_upgrade_authority_rejection_success`: passed
- `protocol_boundary_without_admission_rejection_success`: passed
- `upgrade_migration_arm_coverage_rejection_success`: passed
- `upgrade_replay_rejection_success`: passed

## Source-To-Runtime Execution Gate

Upgrade evidence must apply to source-declared actor behavior on the source-to-runtime path. A runtime upgrade fixture does not satisfy the gate unless the admitted upgrade is derived from checked `.str` source and the executable transition remains observable.

## Spec Alignment Check

Upgrade is explicit, typed, policy-admitted, observable, and unable to widen authority or replay already accepted messages.

## Claim Boundary

The milestone is complete only when the run result is generated from evaluator checks, not from static artifact labels, and when the source-to-runtime execution gate for the full-target band is satisfied by checked `.str` actor source executing through Mantle.
