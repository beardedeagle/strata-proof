# Strata/Mantle Security-First Prototype and MVP Staging

**Version:** v0.2.0  
**Scope:** staging and claim-boundary document for Strata v0.16.0, Mantle v0.12.0, and Strata Evaluation Harness v0.3.0.  
**Status:** planning document.  
**Purpose:** define what a prototype and MVP are allowed to claim without weakening the language's intended security posture.

<a name="strata-mantle-staging-0-framing"></a>
## 0. Framing

This document is intentionally separate from the language, runtime, and harness specifications. Those specifications remain the north star. This document narrows implementation claims, not language meaning.

The governing posture is:

- security, attestation, and correctness come before breadth, ergonomics, or performance;
- unsupported core features MUST be rejected or fail closed, not silently weakened;
- smaller implementation scope is acceptable only when claim scope is narrowed honestly;
- "prototype" and "MVP" are implementation-stage labels, not excuses to back away from the architectural thesis.

---

<a name="strata-mantle-staging-1-interpretation-rules"></a>
## 1. Interpretation rules

This document MUST be read with the following rules:

1. Strata and Mantle semantics remain normative even when the implementation is staged.
2. This document does not convert core security or distribution concerns into optional bolt-ons.
3. If an implementation stage does not support a core feature, the implementation MUST reject programs that require that feature or MUST refuse the corresponding claim label.
4. A narrower implementation claim is valid. A weaker truth claim is not.
5. Prototype and MVP labels apply to a specific toolchain build, runtime feature declaration, conformance corpus, and evidence set. They do not generalize automatically to all builds.

---

<a name="strata-mantle-staging-2-priority-order"></a>
## 2. Priority order

The implementation order should optimize for these axes:

1. correctness of semantic checking and runtime behavior;
2. fail-closed security boundaries;
3. attestable and reproducible artifacts;
4. observability and evidence sufficient to prove the claims above;
5. distributed execution breadth;
6. optimization, convenience, and ecosystem polish.

This means early work should prefer:

- explicit rejection over partial convenience;
- artifact integrity over code generation speed;
- local proofs of semantics over broad but weakly verified distributed behavior;
- minimal but real attestation over aspirational future attestation.

---

<a name="strata-mantle-staging-3-non-negotiables"></a>
## 3. Non-negotiables

The following are non-negotiable even in an early implementation:

- no ambient authority;
- no semantic widening;
- fail-closed handling when required security properties cannot be preserved;
- typed archive boundaries with validation before typed access;
- deterministic hashing and canonical artifact encoding for implemented artifacts;
- explicit runtime feature declaration for any runnable build;
- explicit capability validation at every implemented authority boundary;
- observable distinction between rejection, runtime failure, policy denial, and unsupported feature;
- attestation and provenance claims only when backed by real cryptographic verification;
- confidentiality claims only when IFC support for the claimed subset is real and verified;
- constant-time claims only when CT support for the claimed subset is real and verified;
- revocable-authority claims only when revocation support for the claimed subset is real and verified;
- conformance and harness evidence before broad implementation marketing claims.

The following MAY be absent in an early implementation, but only if absent support is explicit and fail-closed:

- remote send and remote spawn;
- cluster membership and heartbeat;
- distributed revocation propagation;
- hot upgrade;
- federation;
- full optional profiles such as IFC and constant-time.

---

<a name="strata-mantle-staging-4-claim-levels"></a>
## 4. Claim levels

This document defines three claim levels:

- `prototype`: secure local semantic core with real artifact integrity and attestation.
- `mvp`: secure single-cluster baseline with real distributed identity, admission, and observability.
- `full target`: the broader Strata/Mantle/Harness direction defined by the versioned specifications.

These labels are intentionally conservative. An implementation MUST NOT claim a higher level because it has partial pieces of that level.

---

<a name="strata-mantle-staging-5-conformance-taxonomy"></a>
## 5. Conformance taxonomy

The staging model needs an explicit taxonomy so early implementations do not accidentally over-claim against the full Strata/Mantle conformance language.

| Label | Meaning | What it may claim |
|---|---|---|
| `Strata-conforming toolchain` | Implements the full language/toolchain obligations for the declared feature set. | Full Strata toolchain conformance for the declared feature set. |
| `Mantle-conforming runtime` | Implements the full runtime obligations for the declared feature set. | Full Mantle runtime conformance for the declared feature set. |
| `Prototype-local implementation` | Implements only the admitted local prototype subset and rejects unsupported distributed and profile surfaces outside its declared scope. | Narrow local prototype claims only. It MUST NOT imply full Mantle conformance. |
| `MVP single-cluster implementation` | Implements only the admitted single-cluster MVP subset and rejects unsupported upgrade, federation, and broader surfaces outside its declared scope. | Narrow MVP single-cluster claims only. It MUST NOT imply full Mantle conformance unless it separately satisfies that bar. |
| `Compatible experiment` | Accepts or emits some Strata/Mantle-shaped artifacts or semantics but does not claim conformance. | Compatibility or experimentation only; no conformance claim. |

Rules:

- `prototype` and `mvp` are delivery labels, not conformance labels by themselves;
- a build may be called `prototype` or `mvp` and still be non-conforming in the full Strata/Mantle sense;
- conformance labels MUST only be used when the corresponding full obligations are actually satisfied;
- early implementations should prefer the `Prototype-local implementation` or `MVP single-cluster implementation` taxonomy entries unless and until full conformance is real.

---

<a name="strata-mantle-staging-6-claim-families"></a>
## 6. Claim families

The staging model should be evaluated by claim family, not just by feature list.

- `core_integrity_claims`: no ambient authority, explicit capabilities, fail-closed handling, validated archive boundaries, deterministic artifacts, attested provenance for implemented artifacts.
- `confidentiality_claims`: IFC-backed confidentiality and label-preservation claims for the supported subset.
- `side_channel_claims`: constant-time and secret-dependent timing claims for the supported subset.
- `revocable_authority_claims`: revocable future-use capability claims for the supported subset.
- `distributed_trust_claims`: authenticated transport, cluster membership, admitted remote execution, and typed distributed failure claims for the supported subset.

Prototype and MVP MUST declare which claim families they support. They MUST NOT imply unsupported claim families merely because the long-term specifications define them.

---

<a name="strata-mantle-staging-7-feature-matrix"></a>
## 7. Feature matrix

Status meanings:

- `required`: must exist and be verified at that level.
- `expanded`: already required earlier, but with broader coverage at this level.
- `reject`: target must reject programs or operations requiring this feature.
- `defer`: not required at this level; later work may add it, but current claims must not imply it.

| Area | Prototype | MVP | Later / full target notes |
|---|---|---|---|
| Parser, formatter, AST, typed IR | required | expanded | broaden language coverage over time |
| Type checking, exact effects, may-behaviors, authority checking | required | expanded | move from core subset to broader surface |
| IFC checking for supported subset | required | expanded | broaden lattice/model coverage later |
| Constant-time checking for supported subset | required | expanded | broaden backend/model coverage later |
| Local revocation semantics for supported subset | required | expanded | broaden mode coverage later |
| Deterministic artifact encoding and hashing | required | expanded | eventually full schema coverage |
| Archive derivation, `typehash`, validation-before-access | required | expanded | extend to full wire/runtime use |
| Structured diagnostics and stable rule identifiers | required | expanded | tie to richer semantic tooling later |
| Runtime feature declaration | required | expanded | eventually richer profile declarations |
| Local processes, mailboxes, send, spawn, panic, supervision, no replay | required | expanded | broader strategies later |
| Capability kernel at implemented boundaries | required | expanded | add distributed boundaries in MVP |
| Provenance capture | required | expanded | richer publication and redaction later |
| Attestation bundle and verifier | required | expanded | stronger deployment/publication workflows later |
| Reproducible-build evidence for implemented scope | required | expanded | broaden inputs and environments later |
| Core observability for security/correctness events | required | expanded | add distributed and performance surfaces later |
| Harness slice for correctness/security evidence | required | expanded | broaden metric and oracle coverage later |
| Remote send / remote spawn | reject | required | fuller cluster/federation later |
| Mutual authenticated transport | reject | required | broaden profiles and rollout later |
| Cluster membership validation | reject | required | richer cluster policies later |
| Pre-shared code artifact admission | reject | required | signed-on-demand distribution later |
| Heartbeat and partition detection | reject | required | broader profiles later |
| Distributed supervision and reconciliation | reject | required (minimal) | fuller stance matrix later |
| Distributed revocation propagation | reject | required (minimal) | richer lease and propagation modes later |
| IFC profile beyond prototype subset | defer | expanded | broader policies and surfaces later |
| Constant-time profile beyond prototype subset | defer | expanded | stronger backend evidence later |
| Hot upgrade | reject | reject | later |
| Federation | reject | reject | later |
| Native optimizing codegen | defer | defer | interpreter/VM is acceptable first |
| Self-hosting | reject | reject | much later |
| Performance claims | reject | reject or tightly limited | only after measured envelopes exist |

---

<a name="strata-mantle-staging-8-prototype-definition"></a>
## 8. Prototype definition

### 8.1 What the prototype is

The prototype is a **secure local semantic core**. Its job is not to "look like the full language." Its job is to make the core security and correctness thesis real with evidence.

The prototype claim should read approximately as follows:

> This implementation proves a local Strata/Mantle semantic core with explicit authority, deterministic artifacts, validated archive boundaries, fail-closed runtime behavior for the implemented scope, cryptographically verifiable provenance/attestation for produced artifacts, and real IFC, constant-time, and local revocation support for the supported subset.

### 8.2 Prototype minimum scope

A prototype MUST include:

- parser, formatter, AST, and typed IR for a deliberately reduced but representative source subset;
- type checking, exact effects for the implemented effect set, may-behavior summaries, and authority checking for the implemented subset;
- IFC checking for the supported subset, including the subset of confidentiality and label-flow claims the prototype intends to make;
- CT checking for the supported subset, with the understanding that any constant-time claim is limited to the checked subset and backend model actually supported;
- local revocation support for the supported subset, sufficient to make honest future-use revocation claims for local capability use;
- deterministic canonical artifacts for implemented manifests and diagnostics;
- archive derivation and validation with `typehash` enforcement;
- local Mantle process runtime with single-message stepping;
- local `send`, `spawn`, bounded mailboxes, panic handling, supervision, and no replay of consumed messages;
- local capability validation and denial surfaces;
- runtime feature declaration;
- provenance capture for build inputs relevant to the implemented scope;
- an attestation bundle format plus a real verifier over the prototype artifact set;
- minimal harness support sufficient to record build status, diagnostics, runtime outcomes, artifact hashes, provenance hashes, and attestation verification results;
- a conformance corpus for the supported local semantics.

### 8.3 Prototype explicit rejections

A prototype MUST reject, not emulate weakly:

- programs that require remote send or remote spawn;
- programs that require cluster membership or heartbeat semantics;
- programs that require IFC, CT, or revocation behaviors outside the supported prototype subset;
- any attestation claim whose signature, referenced hash, or provenance dependency cannot be verified;
- archive ingress that fails validation or `typehash` compatibility;
- runtime requests whose required authority cannot be validated.

### 8.4 Prototype evidence gate

The prototype is not complete until it can show:

- stable artifact hashes across repeated builds for the supported scope;
- successful verification of attestation bundles for produced artifacts;
- rejection of tampered, stale, or mismatched artifacts;
- local capability-denial behavior with source-visible failure or fail-closed outcome;
- IFC evidence for the supported subset, including accepted and rejected flows;
- CT evidence for the supported subset, including checked acceptance and checked rejection cases;
- local future-use revocation evidence for the supported subset, including denial of use after revocation is observed;
- no replay of a consumed message after abnormal child termination;
- supervision restart with a new `ProcessId`;
- archive validation failure before typed access on malformed or mismatched bytes;
- harness records for first build/run outcomes and final outcomes;
- clear unsupported-feature diagnostics for distributed or profile-gated features.

### 8.5 Prototype exit criteria

Prototype is achieved when all of the following are true:

- the local semantic core is executable;
- the security boundaries implemented by that core are enforced and observable;
- the artifact and attestation path is real, not placeholder text;
- the prototype can make honest local confidentiality, constant-time, and revocable-authority claims for its supported subset;
- the conformance corpus covers the prototype claim surface;
- unsupported distributed features are rejected honestly.

---

<a name="strata-mantle-staging-9-mvp-definition"></a>
## 9. MVP definition

### 9.1 What the MVP is

The MVP is a **secure single-cluster baseline**, not a feature-complete ecosystem. It should add only the minimum distributed machinery needed to preserve the language's security posture for real cross-node execution.

The MVP claim should read approximately as follows:

> This implementation proves a secure single-cluster Strata/Mantle baseline with mutually authenticated transport, cluster membership validation, admitted remote execution, typed distributed failure behavior, artifact attestation, and evidence sufficient to audit the security, confidentiality, constant-time, and revocable-authority claims of the supported feature declaration.

### 9.2 MVP minimum scope

An MVP MUST include everything from the prototype plus:

- `RemotePid<P>` and remote send/spawn for the supported distributed subset;
- mutually authenticated encrypted transport under one narrow admitted profile;
- cluster membership validation with explicit validity and rejection behavior;
- pre-shared or otherwise tightly admitted code artifact execution;
- preservation of IFC-relevant labels and boundaries across the supported archive and remote-operation paths;
- CT claim preservation across the supported distributed/backend path, limited to the admitted backend model and declared scope;
- minimal distributed revocation propagation or equivalent distributed revocation enforcement sufficient to make honest revocable-authority claims for the supported MVP subset;
- minimal heartbeat and partition detection sufficient to surface typed failures rather than hide them;
- minimal distributed supervision semantics and reconciliation behavior for the supported subset;
- distributed observability for transport failures, membership changes, partition events, remote send/spawn acceptance, artifact admission, archive validation, and revocation outcomes;
- harness support for runtime feature declaration binding and distributed evidence capture.

### 9.3 MVP explicit exclusions

The MVP MAY still exclude, with honest rejection:

- upgrade;
- federation;
- broad repository distribution modes beyond a narrow admitted path;
- richer transport profile families;
- broader IFC lattices or policy surfaces beyond the admitted MVP subset;
- broader constant-time backend guarantees beyond the admitted MVP subset;
- richer revocation modes beyond the admitted MVP subset;
- broad performance claims.

The key rule is that the MVP should add only the distributed surface necessary to avoid the appearance that security was local-only and bolted on later.

### 9.4 MVP evidence gate

The MVP is not complete until it can show:

- mutual authentication and encrypted transport verification on cluster links;
- rejection of unauthenticated, unsigned, stale, or policy-denied artifact admission attempts;
- remote send/spawn commit-or-return behavior with typed failure classes;
- cluster membership admission and rejection behavior with auditable evidence;
- IFC-preserving behavior for the supported distributed subset, especially at archive and remote boundaries;
- CT claim evidence for the supported distributed/backend subset, with explicit declaration of the admitted backend model;
- distributed revocation evidence for the supported subset, including denial of future use after revocation is observed at the relevant boundary;
- partition-visible failure behavior rather than silent timeouts disguised as success;
- distributed observability sufficient to explain remote execution outcomes;
- harness records tied to the specific runtime feature declaration used;
- reproducible artifact and attestation verification for the supported MVP scope.

### 9.5 MVP exit criteria

MVP is achieved when all of the following are true:

- single-cluster distributed execution works for the supported subset;
- the security posture of that subset is evidenced rather than assumed;
- the MVP can make honest distributed-trust, confidentiality, constant-time, and revocable-authority claims for its supported subset;
- distributed identity, admission, and failure semantics are explicit and fail closed;
- the harness can audit the resulting claims with concrete artifacts and hashes;
- excluded advanced features remain explicitly excluded rather than silently approximated.

---

<a name="strata-mantle-staging-10-recommended-implementation-sequence"></a>
## 10. Recommended implementation sequence

The most useful implementation order for this staging plan is:

1. Extract a machine-trackable conformance matrix from Strata, Mantle, and the harness.
2. Build the deterministic artifact substrate first: canonical encoding, hashing, schema IDs, manifest skeletons, diagnostics IDs.
3. Build provenance capture and a minimal but real attestation/verification path early.
4. Build the semantic checker for a reduced but meaningful local subset, including IFC and CT support for the subset the prototype intends to claim.
5. Build the local Mantle runtime with supervision, no replay, capability denial, local revocation support, and fail-closed behavior.
6. Build the prototype harness slice and local conformance corpus, including IFC, CT, and local revocation evidence.
7. Add distributed identity, transport, and membership only after the local semantic core is stable.
8. Add remote send/spawn, admitted artifact execution, distributed IFC/CT preservation boundaries, distributed revocation, partition visibility, and distributed observability for MVP.
9. Add broader profile breadth only after prototype and MVP claim families are already true for their admitted subsets.

This order is intentional: it prevents "working distributed demo" from arriving before trustworthy evidence, and it prevents attestation from being postponed into permanent aspiration.

---

<a name="strata-mantle-staging-11-what-to-defer-deliberately"></a>
## 11. What to defer deliberately

The following should be treated as deliberate post-MVP work unless they become immediately necessary for the core security thesis:

- richer repository authority profiles beyond the narrow MVP path;
- richer revocation propagation strategies and lease modes beyond the admitted MVP subset;
- broader IFC lattice and policy surfaces beyond the admitted MVP subset;
- broader constant-time backend coverage and stronger attested CT models beyond the admitted MVP subset;
- upgrade and migration machinery;
- federation;
- native optimizing code generation;
- self-hosting;
- broad public benchmark and performance marketing.

Deferral here does not mean these features are fluff. It means the project should first prove that its core claims are real before broadening the surface area.

---

<a name="strata-mantle-staging-12-reading-shortcut"></a>
## 12. Reading shortcut

If the full specifications are too much to reason about at once, use this reduced decision rule:

- if a feature is needed to preserve security, attestation, or correctness of the supported implementation surface, it belongs in prototype or MVP;
- if a feature mainly broadens surface area without being necessary to preserve those claims, it can wait;
- if a feature is core in the language semantics but unsupported in the current implementation stage, the implementation must reject it honestly.

That is the central staging rule for this project.
