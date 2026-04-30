# full-target-0 Conformance Matrix

**Milestone:** `full-target-0`
**Status:** scoping baseline
**Depends on:** `mvp-4`

## Summary

This matrix covers the first post-MVP planning gate. It does not broaden the
implementation. It records the map from the current MVP single-cluster evidence
to the full-target obligations that remain under Strata v0.16.0, Mantle v0.12.0,
and the Strata Evaluation Harness v0.3.0.

## Implemented

| Area | Status | Notes |
|---|---|---|
| post-MVP gap map | implemented | `gap-map.json` records deferred surfaces, first milestone owners, current MVP status, and spec sources |
| claim ledger | implemented | `claim-ledger.json` keeps the public claim at `mvp` and records no full-target publication before closure |
| scope lock | implemented | `scope-lock.json` locks the first post-MVP action to scoping artifacts only |
| scoping feature declaration | implemented | `feature-declaration.json` preserves the MVP-supported claim families and keeps upgrade, federation, and performance rejected |
| scoping run result and observability | implemented | `run-result.json` and `observability.jsonl` are generated from evaluator checks before `full-target-7` closure consumes this milestone |
| reopening rules | implemented | gap map and ledger require earlier milestones to reopen if later evidence proves an earlier claim too broad |
| harness ownership check | implemented | the harness checks required `full-target-0` files and deferred-surface owner coverage |

## Rejected

| Area | Status | Notes |
|---|---|---|
| implementation broadening before the gap map | rejected | `full-target-1` and later work must wait until this scoping gate exists and is reviewed |
| full-target publication before closure | rejected | publication stays unavailable until `full-target-7` closes |
| marking a deferred obligation implemented without evidence | rejected | implemented statuses require evidence paths and the current scoping artifacts do not create new runtime evidence |
| treating scenario comments as runtime proof | rejected | post-MVP source and runtime evidence must exercise admitted syntax and runtime paths |

## Deferred

| Area | Status | First owner |
|---|---|---|
| real distributed Strata source syntax | deferred | `full-target-1` |
| protocol, port, and component source boundaries | deferred | `full-target-1` |
| semantic store, diagnostics, equivalence, and edit-plan tooling | deferred | `full-target-2` |
| artifact schemas, policies, repository admission, provenance, and attestation broadening | deferred | `full-target-2` |
| Mantle runtime profile breadth and richer single-cluster distributed behavior | deferred | `full-target-3` |
| broader IFC, constant-time, and revocation profiles | deferred | `full-target-4` |
| upgrade and migration | deferred | `full-target-5` |
| federation and cross-cluster administrative-domain boundaries | deferred | `full-target-6` |
| harness metrics, oracles, nondeterminism controls, redaction, and publication closure | deferred | `full-target-7` |

## Not In Claim

- Full Strata conformance.
- Full Mantle conformance.
- Full-target publication.
- Production repository distribution.
- Production deployment hardening.
- Broad benchmark or performance claims.

## Exit Gate Reminder

`full-target-0` is complete when the gap map, claim ledger, scope lock,
scoping feature declaration, run result, observability stream, reports, and
harness checks exist and all deferred MVP surfaces have a first post-MVP
milestone owner.

This scoping matrix cannot satisfy or reduce any implementation-bearing
requirement owned by `full-target-1` through `full-target-7`. Later milestones
must still prove their source syntax, checker behavior, runtime behavior,
artifact validation, and publication boundaries against the final Strata,
Mantle, and harness specs.

The full-target band also carries a blocking source-to-runtime execution gate:
before closure, a checked `.str` actor program must execute through Mantle with
observable success/failure evidence. This scoping milestone records that
requirement but does not satisfy it.
