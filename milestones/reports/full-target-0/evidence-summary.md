# full-target-0 Evidence Summary

## Scope

This report summarizes the scoping evidence for `full-target-0`.

`full-target-0` does not broaden source syntax, checker behavior, runtime
behavior, repository behavior, upgrade, federation, or publication claims. It
creates the first post-MVP map from the current MVP evidence to the remaining
full-target obligations.

## Present Evidence

- `milestones/conformance-matrix/full-target-0.md`
- `milestones/artifacts/full-target-0/gap-map.json`
- `milestones/artifacts/full-target-0/claim-ledger.json`
- `milestones/artifacts/full-target-0/scope-lock.json`
- `milestones/artifacts/full-target-0/feature-declaration.json`
- `milestones/artifacts/full-target-0/run-result.json`
- `milestones/artifacts/full-target-0/observability.jsonl`
- `milestones/reports/full-target-0/evidence-summary.md`
- `milestones/reports/full-target-0/reproducibility-report.md`
- harness checks in `crates/strata-harness/src/lib.rs`

## What This Evidence Supports

- the current public claim remains `mvp`
- the current claim scope remains `single_cluster_admitted_subset`
- full-target publication remains unavailable before `full-target-7`
- every deferred MVP surface has a first post-MVP milestone owner
- the scoping feature declaration preserves the MVP baseline and rejects
  upgrade, federation, and performance claim families until their owner
  milestones provide evidence
- `full-target-7` closure consumes `full-target-0` run-result evidence before
  publication is admitted
- scoping artifacts name the Strata, Mantle, harness, staging, milestone, and
  roadmap documents used as their review basis
- later implementation work has a mechanical owner map before source or runtime
  broadening begins

## What This Evidence Does Not Yet Support

- `full target` publication
- full Strata conformance
- full Mantle conformance
- new distributed Strata source syntax
- repository-backed artifact fetch
- richer runtime profiles
- broader IFC, constant-time, or revocation profiles
- upgrade or migration
- federation
- production deployment hardening
- broad benchmark or performance claims

## Boundary

This is a planning and verification gate. It exists to prevent deferred
post-MVP work from turning into accidental public claims.

It is not a substitute for implementation. No wording in this report may be used
to treat a later `full-target-*` obligation as complete without source-visible,
runtime-visible, artifact-visible, and evaluator-backed evidence for the final
Strata, Mantle, and harness shape.

In particular, this report does not satisfy the source-to-runtime execution
gate. That gate remains owned by `full-target-3` for implementation and
`full-target-7` for closure.
