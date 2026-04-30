# full-target-5 Conformance Matrix

**Milestone:** `full-target-5`
**Evaluator Status:** `passed`
**Closure Status:** `passed`

Upgrade And Migration

## Implemented

| Capability | Status |
| --- | --- |
| strata.upgrade.v1 is admitted for a narrow type-checked upgrade path | implemented |
| schema transition and upgrade observability are emitted | implemented |
| upgrade admission preserves or narrows authority and refuses replay-based recovery | implemented |

## Mechanical Checks

| Check | Status |
| --- | --- |
| `upgrade_accept_success` | verified |
| `upgrade_without_profile_rejection_success` | verified |
| `upgrade_authority_widening_rejection_success` | verified |
| `upgrade_archive_break_rejection_success` | verified |
| `repository_possession_as_upgrade_authority_rejection_success` | verified |
| `protocol_boundary_without_admission_rejection_success` | verified |
| `upgrade_migration_arm_coverage_rejection_success` | verified |
| `upgrade_replay_rejection_success` | verified |

## Rejected

| Scenario | Status |
| --- | --- |
| upgrade.unsupported_feature.full-target-5.without-profile-declaration.str | rejected |
| upgrade.authority_denied.full-target-5.migration-widens-authority.str | rejected |
| upgrade.archive_validation_failed.full-target-5.archive-compatibility-break.str | rejected |
| upgrade.authority_denied.full-target-5.repository-possession-as-upgrade-authority.str | rejected |
| upgrade.feature_declaration_mismatch.full-target-5.protocol-boundary-without-admission.str | rejected |
| upgrade.runtime_invariant_failed.full-target-5.missing-admitted-state-migration-arm.str | rejected |
| upgrade.runtime_invariant_failed.full-target-5.replay-accepted-messages-as-recovery.str | rejected |

## Deferred

| Surface | Status |
| --- | --- |
| federation remains rejected until full-target-6 | deferred |

## Source-To-Runtime Execution Gate

Upgrade evidence must apply to source-declared actor behavior on the source-to-runtime path. A runtime upgrade fixture does not satisfy the gate unless the admitted upgrade is derived from checked `.str` source and the executable transition remains observable.

## Spec Alignment Check

Upgrade is explicit, typed, policy-admitted, observable, and unable to widen authority or replay already accepted messages.
