# Strata/Mantle Prototype and MVP Milestone Matrix

**Version:** v0.2.0  
**Scope:** internal delivery milestones under Strata v0.16.0, Mantle v0.12.0, Strata Evaluation Harness v0.3.0, and the prototype/MVP staging document.  
**Status:** planning document.  
**Purpose:** define a finer-grained, evidence-gated delivery sequence so the project can make consistent progress without collapsing large security and correctness surfaces into a few oversized milestones.

This document is an execution-planning artifact. It does not weaken the language, runtime, harness, or staging documents. It exists to break the work into narrower internal milestones while preserving honest external claim boundaries.

---

<a name="strata-mantle-milestones-0-framing"></a>
## 0. Framing

The project should distinguish between:

- **public claim levels**: `prototype`, `mvp`, `full target`;
- **internal delivery milestones**: `prototype-0` through `prototype-7`, and `mvp-0` through `mvp-4`.

This distinction matters because a single public label covers multiple security, correctness, and evidence obligations that should not be shipped as one large undifferentiated block.

The core rule is:

- a milestone may unlock a narrower validated implementation slice;
- a public claim level is unlocked only when all milestones in that band are complete.

This keeps the execution plan fine-grained while keeping public claims conservative.

---

<a name="strata-mantle-milestones-1-interpretation-rules"></a>
## 1. Interpretation Rules

1. Later milestones do not override earlier non-negotiables.
2. Every milestone MUST define:
   - allowed internal claim delta;
   - required capabilities;
   - proof artifacts;
   - required rejection corpus;
   - exit criteria;
   - invalidating failures.
3. A milestone is incomplete if any required proof artifact is missing.
4. A milestone is incomplete if any required rejection case succeeds unexpectedly.
5. Unsupported features MUST reject or fail closed; they MUST NOT degrade silently.
6. Public `prototype` is unlocked only after all `prototype-*` milestones complete.
7. Public `mvp` is unlocked only after all `prototype-*` and `mvp-*` milestones complete.
8. If a later milestone reveals that an earlier milestone's claim was too broad or false, the earlier milestone MUST be corrected or reopened.

---

<a name="strata-mantle-milestones-2-public-claim-unlock-rules"></a>
## 2. Public Claim Unlock Rules

| Public label | Required milestone set | Notes |
|---|---|---|
| none | partial completion only | internal progress only; no prototype or MVP marketing claims |
| `prototype` | `prototype-0` through `prototype-7` | unlocks local security, attestation, correctness, IFC, CT, and revocation claims for the admitted subset |
| `mvp` | all `prototype-*` plus `mvp-0` through `mvp-4` | unlocks narrow single-cluster distributed-trust claims for the admitted subset |
| `full target` | outside this document | governed by broader spec and future planning artifacts |

The milestone matrix is therefore cumulative. No skipped milestones.

---

<a name="strata-mantle-milestones-3-shared-proof-artifact-conventions"></a>
## 3. Shared Proof Artifact Conventions

Each milestone SHOULD produce a consistent artifact set. The categories, paths, and naming rules below are intended as the canonical document-level convention for future implementation work.

### 3.1 Canonical layout

Use the following directory shape in planning documents and future implementation repos unless there is a strong reason to diverge:

```text
milestones/
  conformance-matrix/
    <milestone>.md
  artifacts/
    <milestone>/
      feature-declaration.json
      run-result.json
      provenance.json
      attestation.bundle.json
      observability.jsonl
      publication.json
  corpus/
    <milestone>/
      positive/
      negative/
  reports/
    <milestone>/
      evidence-summary.md
      reproducibility-report.md
```

Files under `artifacts/<milestone>/` are milestone outputs. Files under `corpus/<milestone>/` are milestone inputs. Files under `reports/<milestone>/` are human-readable summaries that tie the two together.

### 3.2 Required files by category

Minimum required files for execution-bearing milestones:

- `milestones/conformance-matrix/<milestone>.md`
- `milestones/artifacts/<milestone>/feature-declaration.json`
- `milestones/artifacts/<milestone>/run-result.json`
- `milestones/corpus/<milestone>/positive/`
- `milestones/corpus/<milestone>/negative/`
- `milestones/reports/<milestone>/evidence-summary.md`
- `milestones/reports/<milestone>/reproducibility-report.md`

For pre-execution scoping milestones, the following files MAY replace `run-result.json` when there is not yet an admitted executable path:

- `milestones/artifacts/<milestone>/subset-manifest.json`
- `milestones/artifacts/<milestone>/scope-lock.json`
- `milestones/artifacts/<milestone>/stdlib-classification.md`
- `milestones/artifacts/<milestone>/failure-code-map.json`

Conditionally required files when the milestone touches the relevant surfaces:

- `milestones/artifacts/<milestone>/provenance.json`
- `milestones/artifacts/<milestone>/attestation.bundle.json`
- `milestones/artifacts/<milestone>/observability.jsonl`
- `milestones/artifacts/<milestone>/publication.json`

### 3.3 Corpus naming rules

Corpus entries SHOULD use stable, explicit names rather than generic test labels.
Strata source corpus entries use the `.str` extension and the `text/x-strata` source content type.

Positive corpus pattern:

```text
<claim>.<result>.<scope>.<scenario>.str
```

Negative corpus pattern:

```text
<claim>.<expected_failure>.<scope>.<scenario>.str
```

Examples:

- `ifc.accept.local.basic-flow.str`
- `ifc.reject.local.illegal-label-transfer.str`
- `ct.accept.local.constant-time-branchless.str`
- `ct.unsupported_claim_surface.local.backend-not-declared.str`
- `revocation.revocation_observed_denied.local.future-use.str`
- `transport.transport_auth_failed.cluster.unauthenticated-peer.str`

### 3.4 Artifact naming rules

Auxiliary artifact filenames SHOULD be stable and descriptive.

Use these patterns:

- `feature-declaration.json`
- `run-result.json`
- `provenance.json`
- `attestation.bundle.json`
- `observability.jsonl`
- `publication.json`
- `subset-manifest.json`
- `scope-lock.json`
- `stdlib-classification.md`
- `failure-code-map.json`
- `evidence-summary.md`
- `reproducibility-report.md`

If a milestone needs multiple runs of the same artifact kind, suffix them by role rather than by vague serial number.

Good examples:

- `attestation.verify.success.json`
- `attestation.verify.tampered.reject.json`
- `archive.validate.typehash-mismatch.reject.json`
- `membership.admission.success.json`
- `membership.admission.denied.json`

Bad examples:

- `test1.json`
- `run2.json`
- `artifact-final-final.json`

### 3.5 Concrete examples

The following examples show what "tightened" artifact expectations mean in practice.

For `prototype-0`:

- `milestones/conformance-matrix/prototype-0.md`
- `milestones/artifacts/prototype-0/feature-declaration.json`
- `milestones/artifacts/prototype-0/subset-manifest.json`
- `milestones/artifacts/prototype-0/scope-lock.json`
- `milestones/artifacts/prototype-0/stdlib-classification.md`
- `milestones/artifacts/prototype-0/failure-code-map.json`
- `milestones/reports/prototype-0/reproducibility-report.md`

For `prototype-4`:

- `milestones/corpus/prototype-4/positive/ifc.accept.local.basic-flow.str`
- `milestones/corpus/prototype-4/negative/ifc.reject.local.illegal-label-transfer.str`
- `milestones/artifacts/prototype-4/run-result.json`
- `milestones/reports/prototype-4/evidence-summary.md`

For `mvp-1`:

- `milestones/corpus/mvp-1/positive/remote-send.accept.cluster.basic.str`
- `milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.unsigned-artifact.str`
- `milestones/artifacts/mvp-1/observability.jsonl`
- `milestones/artifacts/mvp-1/run-result.json`
- `milestones/reports/mvp-1/evidence-summary.md`

Artifact expectations:

- artifacts MUST be enough to re-check the milestone claim surface;
- corpus inputs MUST separate success cases from rejection cases;
- run results MUST record the runtime feature declaration used;
- evidence summaries MUST cite the relevant corpus entries and run outputs;
- milestone success MUST be demonstrable from artifacts, not just prose.

---

<a name="strata-mantle-milestones-4-prototype-milestones"></a>
## 4. Prototype Milestones

### `prototype-0` Implementation Cut Sheet and Scope Lock

**Internal claim delta**
- the first admitted implementation slice is explicit, bounded, and machine-trackable before broader compiler/runtime work begins.

**Required capabilities**
- conformance matrix extracted for the first admitted slice;
- declared admitted source subset;
- declared admitted runtime subset;
- standard-library classification table for exact effects and determinism sources in the first admitted slice;
- stable failure-code and rejection vocabulary for the first admitted slice;
- explicit distinction between implemented, rejected, deferred, and not-in-claim surfaces.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-0.md`
- `milestones/artifacts/prototype-0/feature-declaration.json`
- `milestones/artifacts/prototype-0/subset-manifest.json`
- `milestones/artifacts/prototype-0/scope-lock.json`
- `milestones/artifacts/prototype-0/stdlib-classification.md`
- `milestones/artifacts/prototype-0/failure-code-map.json`
- `milestones/reports/prototype-0/evidence-summary.md`
- `milestones/reports/prototype-0/reproducibility-report.md`

**Required rejections**
- first-slice features with no implementation status;
- unsupported surface accepted into the admitted subset by omission;
- missing failure-code mapping for required rejection cases;
- ambiguous distinction between rejected, deferred, and not-in-claim features.

**Exit criteria**
- the first implementation slice is explicit enough that later milestones can be judged against it without re-deriving scope by hand.

**Invalidating failures**
- admitted subset ambiguity;
- no effect/determinism classification for the first implemented library/runtime surfaces;
- later milestones redefining the first slice without updating the cut sheet.

### `prototype-1` Artifact Trust Substrate

**Internal claim delta**
- deterministic artifact encoding and hashing for the implemented subset;
- real provenance capture for implemented artifacts;
- real attestation verification for the implemented subset.

**Required capabilities**
- canonical encoding and decoding for the initial artifact set;
- stable schema identifiers and artifact kind identifiers;
- deterministic hashing;
- feature declaration emission;
- provenance capture for the implemented build path;
- attestation bundle generation and verification.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-1.md`
- `milestones/artifacts/prototype-1/feature-declaration.json`
- `milestones/artifacts/prototype-1/provenance.json`
- `milestones/artifacts/prototype-1/attestation.bundle.json`
- `milestones/artifacts/prototype-1/attestation.verify.success.json`
- `milestones/artifacts/prototype-1/attestation.verify.tampered.reject.json`
- `milestones/artifacts/prototype-1/attestation.verify.missing-provenance.reject.json`
- `milestones/reports/prototype-1/evidence-summary.md`
- `milestones/reports/prototype-1/reproducibility-report.md`

**Required rejections**
- malformed canonical payload;
- unknown schema identifier;
- altered payload under unchanged signature wrapper;
- missing or mismatched provenance reference;
- unverifiable attestation claim.

**Exit criteria**
- repeated builds of the same supported input produce stable canonical artifacts;
- attestation verification succeeds for valid artifacts and fails for tampered ones;
- feature declarations are emitted and bound to run results.

**Invalidating failures**
- any artifact hash drift without declared input changes;
- attestation treated as informational rather than verified;
- malformed artifacts accepted into the trust path.

### `prototype-2` Local Semantic Kernel

**Internal claim delta**
- executable local semantic kernel for a reduced but representative source subset.

**Required capabilities**
- parser and formatter;
- AST and typed IR;
- reduced checker for types, effects, and may-behaviors;
- local runtime core with single-message stepping;
- local `send`, `spawn`, bounded mailboxes, and supervision baseline;
- no replay of consumed messages after abnormal child termination.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-2.md`
- `milestones/corpus/prototype-2/positive/parser.accept.local.roundtrip.str`
- `milestones/corpus/prototype-2/positive/checker.accept.local.basic-kernel.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.send-spawn.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.panic-no-replay.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.supervision-restart-new-pid.str`
- `milestones/corpus/prototype-2/negative/parser.unsupported_feature.local.out-of-subset.str`
- `milestones/corpus/prototype-2/negative/checker.runtime_invariant_failed.local.invalid-kernel.str`
- `milestones/artifacts/prototype-2/feature-declaration.json`
- `milestones/artifacts/prototype-2/run-result.json`
- `milestones/reports/prototype-2/evidence-summary.md`
- `milestones/reports/prototype-2/reproducibility-report.md`

**Required rejections**
- malformed syntax;
- type-invalid program in supported subset;
- unsupported source construct outside admitted subset;
- runtime invariant violation reported as success.

**Exit criteria**
- the reduced local subset parses, checks, runs, and preserves the local semantic invariants it claims.

**Invalidating failures**
- replay of a consumed message after panic;
- successful execution of unsupported syntax without an explicit rejection path;
- supervision restart preserving the old `ProcessId`.

### `prototype-3` Local Authority, Archive, and Fail-Closed Enforcement

**Internal claim delta**
- local authority denial, archive validation, and fail-closed runtime boundaries are real for the admitted subset.

**Required capabilities**
- local capability validation at implemented authority boundaries;
- source-visible authority denial or fail-closed outcome;
- archive derivation and validation;
- `typehash` compatibility checks before typed access;
- clear distinction between unsupported feature, policy denial, authority denial, and runtime failure.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-3.md`
- `milestones/corpus/prototype-3/positive/archive.accept.local.valid-typehash.payload`
- `milestones/corpus/prototype-3/negative/authority.authority_denied.local.missing-capability.payload`
- `milestones/corpus/prototype-3/negative/archive.archive_validation_failed.local.malformed-archive.payload`
- `milestones/corpus/prototype-3/negative/archive.typehash_mismatch.local.wrong-typehash.payload`
- `milestones/corpus/prototype-3/negative/runtime.unsupported_feature.local.out-of-subset-operation.str`
- `milestones/artifacts/prototype-3/feature-declaration.json`
- `milestones/artifacts/prototype-3/run-result.json`
- `milestones/artifacts/prototype-3/observability.jsonl`
- `milestones/artifacts/prototype-3/archive.validate.typehash-mismatch.reject.json`
- `milestones/reports/prototype-3/evidence-summary.md`
- `milestones/reports/prototype-3/reproducibility-report.md`

**Required rejections**
- missing required capability;
- stale or forged local handle where inducible;
- malformed archive;
- mismatched `typehash`;
- unsupported operation executed instead of rejected.

**Exit criteria**
- authority and archive boundaries fail closed and are externally observable as such.

**Invalidating failures**
- typed access before archive validation;
- silent authority widening;
- accepted operation reported after failed validation.

### `prototype-4` Local IFC Subset

**Internal claim delta**
- local confidentiality claims for the admitted IFC subset are honest and evidenced.

**Required capabilities**
- IFC checking for the admitted subset;
- accepted label-preserving flows;
- rejected forbidden flows;
- diagnostics and evidence that identify why the flow failed.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-4.md`
- `milestones/corpus/prototype-4/positive/ifc.accept.local.basic-flow.str`
- `milestones/corpus/prototype-4/positive/ifc.accept.local.label-preserving-transform.str`
- `milestones/corpus/prototype-4/negative/ifc.reject.local.illegal-label-transfer.str`
- `milestones/corpus/prototype-4/negative/ifc.unsupported_claim_surface.local.out-of-subset-policy.str`
- `milestones/artifacts/prototype-4/feature-declaration.json`
- `milestones/artifacts/prototype-4/run-result.json`
- `milestones/artifacts/prototype-4/diagnostics.ifc.reject.local.illegal-label-transfer.json`
- `milestones/reports/prototype-4/evidence-summary.md`
- `milestones/reports/prototype-4/reproducibility-report.md`

**Required rejections**
- flow outside the admitted policy lattice;
- disallowed label transfer;
- unsupported IFC surface masquerading as allowed.

**Exit criteria**
- the implementation can make local confidentiality claims only for the admitted IFC subset, and the corpus proves both acceptance and rejection behavior.

**Invalidating failures**
- unsupported IFC cases compile or run without rejection;
- rejection is opaque or cannot be tied to concrete evidence;
- milestone language implies broader confidentiality guarantees than the corpus proves.

### `prototype-5` Local CT Subset

**Internal claim delta**
- local constant-time claims for the admitted CT subset are honest and evidenced.

**Required capabilities**
- CT checking for the admitted subset;
- explicit declaration of the admitted backend model;
- accepted CT-safe cases;
- rejected CT-unsafe cases.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-5.md`
- `milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-branchless.str`
- `milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-table-free.str`
- `milestones/corpus/prototype-5/negative/ct.reject.local.secret-dependent-branch.str`
- `milestones/corpus/prototype-5/negative/ct.unsupported_claim_surface.local.backend-not-declared.str`
- `milestones/artifacts/prototype-5/feature-declaration.json`
- `milestones/artifacts/prototype-5/run-result.json`
- `milestones/artifacts/prototype-5/backend-model.json`
- `milestones/reports/prototype-5/evidence-summary.md`
- `milestones/reports/prototype-5/reproducibility-report.md`

**Required rejections**
- secret-dependent timing pattern outside the admitted subset;
- unsupported CT surface treated as checked;
- backend mismatch against declared CT model.

**Exit criteria**
- the implementation can make local side-channel claims only for the admitted CT subset and declared backend model.

**Invalidating failures**
- CT claims made without a declared backend model;
- unverified CT surfaces marketed as checked;
- CT rejection corpus not present.

### `prototype-6` Local Revocation Subset

**Internal claim delta**
- local revocable-future-use claims for the admitted subset are honest and evidenced.

**Required capabilities**
- local revocation state tracking for admitted capability kinds;
- future-use denial after revocation is observed;
- distinction between already-completed use and future use.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-6.md`
- `milestones/corpus/prototype-6/positive/revocation.accept.local.pre-revocation-use.str`
- `milestones/corpus/prototype-6/negative/revocation.revocation_observed_denied.local.future-use.str`
- `milestones/corpus/prototype-6/negative/revocation.unsupported_claim_surface.local.out-of-subset-mode.str`
- `milestones/artifacts/prototype-6/feature-declaration.json`
- `milestones/artifacts/prototype-6/run-result.json`
- `milestones/artifacts/prototype-6/revocation.state-transition.local.future-use-denied.json`
- `milestones/reports/prototype-6/evidence-summary.md`
- `milestones/reports/prototype-6/reproducibility-report.md`

**Required rejections**
- future use after observed revocation;
- unsupported revocation mode treated as implemented;
- retroactive cancellation claim without support.

**Exit criteria**
- the implementation can make local revocable-authority claims only for the admitted subset and proves denial of future use after revocation observation.

**Invalidating failures**
- revoked capability still usable after the relevant boundary has observed revocation;
- claim language implies stronger revocation guarantees than implemented.

### `prototype-7` Local Harness and Conformance Closure

**Internal claim delta**
- the local claim surface is auditable through the harness and conformance corpus.

**Required capabilities**
- harness slice for local build/run results;
- binding of run results to feature declarations;
- capture of artifact hashes, diagnostics, attestation verification results, and milestone-relevant runtime events;
- local conformance corpus closure for all `prototype-*` milestones.

**Proof artifacts**
- `milestones/conformance-matrix/prototype-7.md`
- `milestones/artifacts/prototype-7/feature-declaration.json`
- `milestones/artifacts/prototype-7/run-result.json`
- `milestones/artifacts/prototype-7/provenance.json`
- `milestones/artifacts/prototype-7/attestation.bundle.json`
- `milestones/artifacts/prototype-7/observability.jsonl`
- `milestones/reports/prototype-7/evidence-summary.md`
- `milestones/reports/prototype-7/reproducibility-report.md`
- `milestones/reports/prototype-7/conformance-closure.md`
- `milestones/reports/prototype-7/evidence-index.md`

**Required rejections**
- missing feature declaration binding;
- missing attestation evidence where required;
- unsupported feature not recorded as unsupported;
- ambiguous failure classification.

**Exit criteria**
- all `prototype-*` milestones are evidenced through the harness and conformance corpus;
- public `prototype` label is unlocked.

**Invalidating failures**
- earlier milestone claim families lack harness evidence;
- corpus holes remain in the admitted prototype surface.

---

<a name="strata-mantle-milestones-5-mvp-milestones"></a>
## 5. MVP Milestones

### `mvp-0` Distributed Identity and Transport

**Internal claim delta**
- narrow distributed-trust substrate for one admitted single-cluster transport path.

**Required capabilities**
- mutually authenticated encrypted transport under one narrow profile;
- runtime feature declaration for the distributed path;
- cluster identity representation;
- transport authentication failure surfaced explicitly.

**Proof artifacts**
- `milestones/conformance-matrix/mvp-0.md`
- `milestones/corpus/mvp-0/positive/transport.accept.cluster.mtls-basic.str`
- `milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.unauthenticated-peer.str`
- `milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.downgraded-mode.str`
- `milestones/artifacts/mvp-0/feature-declaration.json`
- `milestones/artifacts/mvp-0/run-result.json`
- `milestones/artifacts/mvp-0/observability.jsonl`
- `milestones/artifacts/mvp-0/transport.auth.success.json`
- `milestones/artifacts/mvp-0/transport.auth.denied.json`
- `milestones/reports/mvp-0/evidence-summary.md`
- `milestones/reports/mvp-0/reproducibility-report.md`

**Required rejections**
- unauthenticated peer;
- downgraded or policy-denied transport mode;
- distributed execution attempted without declared distributed feature path.

**Exit criteria**
- distributed transport identity and authentication are real, narrow, and evidenced.

**Invalidating failures**
- distributed path works without mutual authentication;
- transport downgrade hidden from the evidence surface.

### `mvp-1` Remote Execution and Artifact Admission

**Internal claim delta**
- narrow remote send/spawn and admitted artifact execution path for the MVP subset.

**Required capabilities**
- `RemotePid<P>` in the admitted subset;
- remote send/spawn commit-or-return behavior;
- pre-shared or otherwise tightly admitted artifact execution path;
- explicit artifact admission failure classes.

**Proof artifacts**
- `milestones/conformance-matrix/mvp-1.md`
- `milestones/corpus/mvp-1/positive/remote-send.accept.cluster.basic.str`
- `milestones/corpus/mvp-1/positive/remote-spawn.accept.cluster.basic.str`
- `milestones/corpus/mvp-1/positive/artifact-admission.accept.cluster.pre-shared-artifact.str`
- `milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.unsigned-artifact.str`
- `milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.stale-artifact.str`
- `milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.policy-denied-artifact.str`
- `milestones/artifacts/mvp-1/feature-declaration.json`
- `milestones/artifacts/mvp-1/run-result.json`
- `milestones/artifacts/mvp-1/observability.jsonl`
- `milestones/reports/mvp-1/evidence-summary.md`
- `milestones/reports/mvp-1/reproducibility-report.md`

**Required rejections**
- unsigned or stale artifact;
- policy-denied artifact;
- unsupported remote feature outside admitted subset;
- admission failure disguised as accepted execution.

**Exit criteria**
- narrow remote execution and artifact admission path works and fails honestly.

**Invalidating failures**
- remote execution without admitted artifact identity;
- commit-or-return violated by hidden retries or ambiguous success.

### `mvp-2` Partition Visibility, Distributed Supervision, and Observability Baseline

**Internal claim delta**
- minimum distributed failure visibility and supervision baseline for the admitted MVP subset.

**Required capabilities**
- minimal heartbeat and partition detection;
- partition-visible typed failures;
- minimal distributed supervision and reconciliation baseline;
- distributed observability for transport, membership, partition, remote spawn/send, and artifact admission events.

**Proof artifacts**
- `milestones/conformance-matrix/mvp-2.md`
- `milestones/corpus/mvp-2/positive/partition.partition_observed.cluster.visible-failure.str`
- `milestones/corpus/mvp-2/positive/supervision.accept.cluster.distributed-baseline.str`
- `milestones/corpus/mvp-2/negative/partition.runtime_invariant_failed.cluster.silent-timeout-presented-as-success.str`
- `milestones/corpus/mvp-2/negative/supervision.unsupported_feature.cluster.out-of-subset-distributed-supervision.str`
- `milestones/artifacts/mvp-2/feature-declaration.json`
- `milestones/artifacts/mvp-2/run-result.json`
- `milestones/artifacts/mvp-2/observability.jsonl`
- `milestones/artifacts/mvp-2/observability.schema.json`
- `milestones/reports/mvp-2/evidence-summary.md`
- `milestones/reports/mvp-2/reproducibility-report.md`

**Required rejections**
- silent timeout presented as success;
- partitioned operation accepted without admissible semantics;
- unsupported distributed supervision surface treated as implemented.

**Exit criteria**
- distributed failures are visible, typed, and explainable for the admitted MVP subset.

**Invalidating failures**
- silent distributed degradation;
- reconciliation outcomes not observable where the claim surface depends on them.

### `mvp-3` Distributed IFC, CT, and Revocation Baseline

**Internal claim delta**
- distributed preservation of confidentiality, constant-time claim boundaries, and revocation baseline for the admitted MVP subset.

**Required capabilities**
- preservation of IFC-relevant labels and boundaries across admitted archive and remote-operation paths;
- explicit CT claim preservation boundaries for the admitted distributed/backend subset;
- minimal distributed revocation propagation or equivalent enforcement at admitted boundaries.

**Proof artifacts**
- `milestones/conformance-matrix/mvp-3.md`
- `milestones/corpus/mvp-3/positive/ifc.accept.cluster.archive-boundary-preserved.str`
- `milestones/corpus/mvp-3/negative/ifc.reject.cluster.illegal-remote-label-transfer.str`
- `milestones/corpus/mvp-3/positive/ct.accept.cluster.admitted-backend-boundary.str`
- `milestones/corpus/mvp-3/negative/ct.unsupported_claim_surface.cluster.backend-outside-declaration.str`
- `milestones/corpus/mvp-3/negative/revocation.revocation_observed_denied.cluster.future-use.str`
- `milestones/artifacts/mvp-3/feature-declaration.json`
- `milestones/artifacts/mvp-3/run-result.json`
- `milestones/artifacts/mvp-3/observability.jsonl`
- `milestones/artifacts/mvp-3/backend-model.json`
- `milestones/artifacts/mvp-3/revocation.state-transition.cluster.future-use-denied.json`
- `milestones/reports/mvp-3/evidence-summary.md`
- `milestones/reports/mvp-3/reproducibility-report.md`

**Required rejections**
- unsupported distributed IFC surface;
- CT claim outside declared distributed/backend model;
- future use after observed distributed revocation at the relevant boundary.

**Exit criteria**
- the MVP can make honest distributed confidentiality, side-channel, and revocable-authority claims for the admitted subset only.

**Invalidating failures**
- distributed security claims broader than the corpus and backend declaration support;
- revocation propagation treated as advisory after observation.

### `mvp-4` MVP Harness Closure and Publication Evidence

**Internal claim delta**
- the MVP claim surface is auditable and publishable in narrow form.

**Required capabilities**
- harness closure for all `mvp-*` milestones;
- run results bound to distributed feature declarations;
- reproducibility report for the MVP subset;
- publication-ready evidence package for narrow MVP claims.

**Proof artifacts**
- `milestones/conformance-matrix/mvp-4.md`
- `milestones/artifacts/mvp-4/feature-declaration.json`
- `milestones/artifacts/mvp-4/run-result.json`
- `milestones/artifacts/mvp-4/provenance.json`
- `milestones/artifacts/mvp-4/attestation.bundle.json`
- `milestones/artifacts/mvp-4/observability.jsonl`
- `milestones/artifacts/mvp-4/publication.json`
- `milestones/reports/mvp-4/evidence-summary.md`
- `milestones/reports/mvp-4/reproducibility-report.md`
- `milestones/reports/mvp-4/conformance-closure.md`
- `milestones/reports/mvp-4/evidence-index.md`
- `milestones/reports/mvp-4/redaction-notes.md`

**Required rejections**
- missing distributed feature declaration binding;
- missing evidence for a distributed claim family;
- publication package that omits required artifact references.

**Exit criteria**
- all `mvp-*` milestones are evidenced through the harness and conformance corpus;
- public `mvp` label is unlocked.

**Invalidating failures**
- distributed claim families lack publication-grade evidence;
- harness cannot reconstruct the MVP evaluation boundary.

---

<a name="strata-mantle-milestones-6-canonical-rejection-corpus-and-failure-codes"></a>
## 6. Canonical Rejection Corpus and Failure Codes

Every milestone SHOULD map negative cases into a stable failure vocabulary. Suggested failure classes:

- `unsupported_feature`
- `unsupported_claim_surface`
- `authority_denied`
- `archive_validation_failed`
- `typehash_mismatch`
- `attestation_verification_failed`
- `missing_provenance`
- `feature_declaration_mismatch`
- `transport_auth_failed`
- `membership_denied`
- `artifact_admission_denied`
- `partition_observed`
- `revocation_observed_denied`
- `runtime_invariant_failed`
- `conformance_evidence_missing`

Rules:

- unsupported feature is not the same as authority denial;
- policy denial is not the same as runtime failure;
- attestation verification failure is not the same as missing provenance;
- a negative case that is expected to fail MUST fail with the expected class, not just "some error".

---

<a name="strata-mantle-milestones-7-release-gating-rules"></a>
## 7. Release Gating Rules

1. No public label may be used early because "most of it works."
2. Milestone completion requires both positive corpus success and negative corpus success.
3. Evidence gaps block release, even when the implementation seems correct.
4. Security claim families are only allowed at the breadth the corpus actually proves.
5. A later milestone MUST NOT silently widen earlier claim language.
6. If a regression invalidates an earlier claim family, the affected milestone and all dependent milestones are reopened.

---

<a name="strata-mantle-milestones-8-recommended-execution-order"></a>
## 8. Recommended Execution Order

The recommended order is:

1. `prototype-0`
2. `prototype-1`
3. `prototype-2`
4. `prototype-3`
5. `prototype-4`
6. `prototype-5`
7. `prototype-6`
8. `prototype-7`
9. `mvp-0`
10. `mvp-1`
11. `mvp-2`
12. `mvp-3`
13. `mvp-4`

This order is deliberate:

- trust substrate before broad semantics claims;
- local semantics before distributed execution;
- security claim families split into separately provable units;
- harness closure as a band gate rather than an afterthought.

---

<a name="strata-mantle-milestones-9-reading-shortcut"></a>
## 9. Reading Shortcut

If this document feels too detailed, the shortest correct reading is:

- break public `prototype` and `mvp` into many smaller internal milestones;
- require proof artifacts and rejection corpus for each milestone;
- unlock public labels only when the entire band is complete;
- never trade away fail-closed truth for milestone convenience.
