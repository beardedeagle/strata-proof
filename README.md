# Strata Proof

Strata Proof is the proof, evidence, and specification repository for the Strata
language and the Mantle runtime. It is not the active implementation repository
for a usable Strata compiler and Mantle runtime.

The repository preserves the specification set, corpus material, generated
milestone evidence, and Rust evaluator/harness scaffolding created for Strata
and Mantle. It should be used to audit claims, preserve historical context, and
harvest reviewed pieces into a new implementation only after they are checked
against the real language/runtime contract.

The active product implementation should live in a separate `strata` repository.
That repository's first acceptance gate should be direct source-to-runtime use:
a user writes a `.str` program, compiles or lowers it into a Mantle-loadable
artifact, and executes it through Mantle. Generated proof artifacts in this
repository do not satisfy that product gate by themselves.

See `docs/PROJECT_BOUNDARY.md` for the repository split and migration rules.

This repository implements the generated, evaluator-backed milestone evidence
path beyond the local `prototype-0` through `prototype-7` band and the
single-cluster `mvp-0` through `mvp-4` band.

`full-target-0` is preserved as the reviewed scope, gap-map, and claim-ledger baseline that gates that proof/evidence work.

The public claim can move to `full target` only for regenerated and verified artifacts produced by this repository; it does not imply production hardening or an operational SLA.

The specification files listed below are the project contract. Roadmap, README,
milestone, and generated-evidence wording may clarify sequencing or add stricter
gates, but it must not weaken the final Strata, Mantle, or harness obligations,
nor reclassify an implementation requirement as satisfied by wording alone. If
the implementation, evaluator, or evidence disagrees with the specs, the
implementation path must be fixed rather than narrowing the specs or the
milestone bar.

## Repository Layout

- `docs/` — specifications, implementation cut sheets, decisions, roadmap material, and project-boundary records
- `language/` — historical/planned Strata language proof surfaces and selected implementation fragments
- `runtime/` — Mantle runtime proof scaffolding, local runtime fragments, and scenario evaluators
- `harness/` — evaluation harness and proof-generation implementation work
- `schemas/` — machine-readable schema and artifact-shape material
- `corpus/` — conformance and rejection corpus inputs
- `examples/` — small example programs and specimen inputs
- `tests/` — repository-owned test surfaces
- `crates/` — Rust workspace members for the proof/evidence implementation
- `milestones/` — ordered milestone artifacts, conformance matrices, and reports
- `artifacts/` — generated evidence and run outputs
- `tools/` — helper scripts and developer workflows

Strata source files use the `.str` extension and the `text/x-strata` content type. See `docs/tooling/source-file-associations.md` for editor and MIME association details.

## Current Spec Set

- `docs/spec/strata_v0.16.0_spec.md`
- `docs/spec/mantle_v0.12.0_spec.md`
- `docs/spec/strata_evaluation_harness_v0.3.0_spec.md`
- `docs/spec/strata_mantle_prototype_mvp_staging_v0.2.0.md`
- `docs/spec/strata_mantle_milestone_matrix_v0.2.0.md`

## Current Milestone State

Milestone evidence is organized around:

- `docs/implementation/prototype-0.md` for the admitted subset and rejection vocabulary
- `docs/roadmap/post-mvp-to-full-target-plan.md` for the ordered post-MVP path through `full-target-7`
- `milestones/corpus/` for accepted and rejected source inputs
- `milestones/conformance-matrix/` for milestone-level claim status
- `milestones/artifacts/` for generated evidence records
- `milestones/reports/` for evidence summaries and reproducibility notes

The current `full-target-1` through `full-target-7` evidence band is generated from `strata_harness::full_target_expected_outputs()` and contributes source-visible, scenario-backed corpus cases, artifact and policy admission, runtime profile behavior, broader IFC/constant-time/revocation behavior, upgrade, federation, and closure evidence before the reports and publication artifacts are considered current. This is a proof/evidence boundary, not a claim that this repository is the active Strata product implementation.

`full-target-0` remains the reviewed scoping baseline and is covered by dedicated harness checks plus emitted scoping records.

The `full-target-0` scoping boundary does not reduce the work required for
`full-target-1` through `full-target-7`. Those milestones remain
implementation-bearing and must materially advance the code, runtime behavior,
artifact validation, and evaluator-backed evidence toward the final Strata and
Mantle specifications.

The decisive full-target gate is source-to-runtime execution: a checked `.str`
actor program must lower or interpret into Mantle runtime execution and produce
observable success/failure evidence. `full-target-3` owns the first executable
path, and `full-target-7` cannot publish closure without that evidence.

## Rust Workspace

The repository includes a Rust workspace rooted at `Cargo.toml`. The current members are:

- `strata-ast`
- `strata-diagnostics`
- `strata-typed-ir`
- `strata-parser`
- `strata-checker`
- `strata-artifacts`
- `mantle-supervisor-plan`
- `mantle-runtime-local`
- `strata-harness`

These crates keep Strata and Mantle names because they model Strata and Mantle
proof surfaces. The crate names do not make this repository the active Strata
implementation repository. The crates encode the current prototype, MVP, and
full-target evidence path in code and tests so milestone claims are tied to
executable evaluator output rather than static labels.
