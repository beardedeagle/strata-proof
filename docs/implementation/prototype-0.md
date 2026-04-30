# Prototype-0 Cut Sheet

**Status:** draft v0.2
**Scope:** first admitted implementation slice for the repository  
**Delivery label:** `Prototype-local implementation`

This document is the first implementation-scoping artifact for the repository. It is intentionally a cut sheet, not a restatement of the full specification set.

## Purpose

`prototype-0` exists to freeze the first admitted implementation slice before broader compiler or runtime work begins.

It makes the following machine-trackable:

- admitted source subset
- admitted runtime subset
- implemented versus rejected versus deferred surfaces
- initial effect and determinism classification
- initial failure and rejection vocabulary
- initial corpus and artifact expectations

If a surface is not explicitly admitted here, the implementation should reject it rather than quietly approximate it.

## Reference Implementation Posture

The first implementation slice is intentionally narrow.

- The external claim boundary is `Prototype-local implementation`, not `Strata-conforming toolchain` and not `Mantle-conforming runtime`.
- The reference implementation language is **Rust**.
- Rust is chosen because it aligns with the intended ownership model, deterministic destruction posture, narrow `unsafe` discipline, and the need to keep runtime and archive boundaries explicit.
- The implementation should be **safe Rust by default**. Any `unsafe` should be isolated to small, auditable modules and treated as a tracked trust boundary.
- The execution model for `prototype-0` should be a **typed-IR interpreter** or equivalently direct evaluator over a reduced semantic kernel. Native code generation is not required in this slice.
- `prototype-0` is intended to prove the local semantic and security thesis first. It is not intended to look feature-complete.

## Claim Boundary

`prototype-0` is allowed to claim only the following:

- a local Strata semantic kernel over the admitted subset in this document
- explicit local authority checking with fail-closed denials
- deterministic artifact generation for the implemented artifact set
- archive derivation and validation with `typehash` checking for the admitted subset
- local-only IFC checking for the admitted subset
- local-only checked constant-time analysis for the admitted subset and declared backend model
- local-only revocation semantics for the admitted subset
- local runtime behavior for bounded mailboxes, local send, local spawn, panic/no-replay, and one supervision baseline

`prototype-0` must not imply:

- full Strata conformance
- full Mantle conformance
- distributed execution support
- operational sink mediation beyond the admitted subset
- machine-code constant-time guarantees outside the declared prototype backend model

## Admitted Source Subset

### Top-level declarations

Admitted:

- `module`
- `import`
- `record`
- `enum`
- `fn`
- `proc`
- `security`

Rejected in `prototype-0`:

- `protocol`
- `component`
- `capability`
- `extern`

### Callable surface

Admitted callable structure:

- return clause
- exact effect clause
- may-behavior clause
- determinism clause
- `@constant_time(checked)`
- IFC `pc` clause when the compilation unit enables the admitted IFC subset

Rejected callable surface:

- `trust [...]`
- `@constant_time(trusted)`

Recursion posture in `prototype-0`:

- direct recursion in ordinary `fn` definitions is admitted
- mutual recursion in ordinary `fn` definitions is admitted
- recursion in `@constant_time(checked)` callables is not in claim in `prototype-0`

### Statements and expressions

Admitted:

- literals
- identifiers
- `let` bindings
- blocks
- record and enum construction
- tuple construction
- field access
- ordinary function calls
- `if`
- `match` without guards
- explicit `return`

Rejected in `prototype-0`:

- loops
- closures
- trait-like surfaces
- user-defined operators
- macros
- pattern guards
- async or coroutine-style execution
- remote operation syntax

## Admitted Type Subset

Admitted built-in and compound types:

- `Bool`
- `Unit`
- `U32`
- `I32`
- `U64`
- `String`
- `Bytes`
- `ProcessId`
- tuples of arity 2 and 3, spelled as `Tuple<T, U>` and `Tuple<T, U, V>` in the current prototype source syntax
- records
- enums
- `Option<T>`
- `Result<T, E>`
- `LocalPid<P>`
- `Cap<K>`
- `Archive<T>`
- `Lease<T>`
- `Revoker<T>`
- `ProcResult<S>`
- `Labeled<T, C, I>`

Not in claim for `prototype-0`:

- floating-point types
- fixed arrays and slices
- `RemotePid<P>`
- `Pid<P>`
- `Port<Proto>`
- `RemotePort<Proto>`
- `Arc<T>`
- `RawPtr<T>`
- cross-cluster and node identity surfaces beyond local placeholders needed internally

### Archive surface

`Archive<T>` is admitted as a broader generic surface in `prototype-0`, not as a records-only or enums-only experiment.

The implementation should attempt archive derivation for any `T` built recursively from admitted data types in this cut sheet, including nested tuples, records, enums, `Option<T>`, `Result<T, E>`, and `ProcessId`.

Archive derivation is still rejected for runtime and authority-bearing values whose portable local encoding is not yet part of the admitted claim surface.

Rejected from archive derivation in `prototype-0`:

- `LocalPid<P>`
- `Cap<K>`
- `Lease<T>`
- `Revoker<T>`

`ProcessId` is admitted into the archive surface with a stronger portability intent than a prototype-local replay token.

For `prototype-0`, the implementation should treat archived `ProcessId` as:

- a stable archived scalar-like value with canonical `scbor-v1` encoding
- valid across repeated local runs, replay artifacts, and prototype-owned archive interchange
- portable across conforming instances of the prototype implementation for the same archive-format and schema version

This is still not a distributed identity claim. It is a stronger archive-portability claim inside the prototype artifact model.

## Admitted Effect, Behavior, and Determinism Subset

### Exact effects

Admitted:

- `mut`
- `alloc`
- `send`
- `spawn`

Rejected in `prototype-0`:

- `fs`
- `net`
- `dist`
- `crypto`
- `env`
- `args`
- `stdio_read`
- `stdio_write`
- `clock`
- `rng`
- `ffi`

### May-behaviors

Admitted:

- `panic`

Rejected in `prototype-0`:

- `div`
- `block`

### Determinism classes

Admitted:

- `@pure`
- `@det`
- `@nondet`

## Admitted Authority and Capability Subset

The authority model for `prototype-0` is intentionally tiny.

Admitted capability kinds:

- `Spawn<Targets>`

Admitted authority entry paths:

- explicit capability parameters
- supervisor-owned lexical child declarations in the admitted supervision baseline
- explicit validated runtime-configured supervisor plans in the admitted local supervisor API

Rejected in `prototype-0`:

- filesystem authority
- network authority
- environment or argument authority
- stdio authority
- clock or RNG authority
- cluster membership authority
- node spawn authority
- cross-cluster authority
- declassification and endorsement capabilities

The implementation should prefer one concrete proof surface for authority first: local dynamic spawn denial when `Cap<Spawn<...>>` is missing.

## Admitted Runtime Subset

### Execution model

`prototype-0` is local-only and single-cluster-free.

Admitted:

- one execution epoch
- local process execution only
- single-message stepping
- bounded mailboxes only
- local `send`
- local `spawn`
- one local supervision baseline
- panic handling with no replay of consumed messages
- restart resulting in a fresh `ProcessId`

Rejected in `prototype-0`:

- remote send
- remote spawn
- cluster membership
- heartbeat
- partition detection
- repository fetch
- code distribution
- distributed supervision
- transport profiles

### Process subset

Admitted `proc` surface:

- `type State = ...`
- `type Msg = ...`
- `fn init(...) -> State ! [...] ~ [...] ...`
- `fn step(state: State, msg: Msg) -> ProcResult<State> ! [...] ~ [...] ...`

Mailbox policy admitted:

- `bounded(N)`

Mailbox policy rejected:

- `unbounded`

### Supervision baseline

The admitted supervision baseline is:

- local-only
- lexical and runtime-configured supervisor surfaces
- runtime-configured supervisors represented by an explicit validated **graph-shaped** supervisor-plan data structure, not a free-form imperative builder API
- one-for-one restart semantics
- permanent child baseline only

All other supervision strategies are out of claim for `prototype-0`.

## Admitted Security/Profile Subset

### IFC

Admitted IFC slice:

- one confidentiality lattice and one integrity lattice per compilation unit
- `Labeled<T, C, I>`
- default labels
- entry `pc` bound on public IFC callables
- assignment, return, `if`, and `match` checking under `pc`
- accepted and rejected local information-flow cases

Rejected in `prototype-0`:

- declassification
- endorsement
- cross-component IFC interoperability
- cross-node IFC preservation claims
- dynamic labels or principals
- operational sink mediation

### Constant-time

Admitted CT slice:

- `@constant_time(checked)` only
- secret values defined by the admitted IFC confidentiality lattice
- no secret-dependent branching
- no secret-dependent indexing
- no secret-dependent loop bounds
- no exact effects except admitted `mut` on allowed local targets
- no `alloc`
- no `send`
- no `spawn`
- no crossing of node boundaries

The declared backend model for `prototype-0` should be:

- the reference local Rust interpreter backend for the admitted typed-IR subset

This means the prototype is allowed to claim:

- checker-backed acceptance and rejection over the admitted local subset and declared backend model

This prototype is not allowed to claim:

- general machine-code constant-time for arbitrary Rust output
- constant-time across runtime, scheduler, or network boundaries

### Revocation

Admitted revocation slice:

- local-only lease-mediated revocation
- future-use denial after revocation is observed
- no retroactive cancellation of completed operations
- one admitted revocable authority class: `Lease<Cap<Spawn<Targets>>>`

Rejected in `prototype-0`:

- cluster-propagating revocation
- shared leases
- revocable distributed capabilities
- revocation of external I/O authority classes

## Admitted Artifact and Harness Slice

`prototype-0` should lock the first machine-trackable artifact surface even before all later milestone artifacts exist.

Required planning and scoping artifacts:

- `docs/implementation/prototype-0.md`
- `milestones/conformance-matrix/prototype-0.md`
- `milestones/artifacts/prototype-0/subset-manifest.json`
- `milestones/artifacts/prototype-0/scope-lock.json`
- `milestones/artifacts/prototype-0/feature-declaration.json`
- `milestones/artifacts/prototype-0/stdlib-classification.md`
- `milestones/artifacts/prototype-0/failure-code-map.json`

Required prototype-local trust-path artifacts after implementation begins:

- deterministic diagnostic artifact for the admitted subset
- canonical hashed diagnostic catalog for the admitted subset, with `scbor-v1` as the only hash subject
- provenance artifact for the admitted build path
- attestation bundle for the admitted artifact set
- attestation verification result for success and tamper-reject paths

Required harness slice:

- first build status
- final build status
- diagnostic identifiers
- diagnostic catalog hash
- runtime result summary
- artifact hashes
- provenance hash
- attestation verification result

## Explicit Rejections

`prototype-0` must reject or fail closed on the following surfaces:

- remote send and remote spawn
- `RemotePid<P>` and distributed pid surfaces
- cluster membership and heartbeat semantics
- partition detection and distributed failure surfaces
- repository-backed artifact fetch or admission
- upgrade
- federation
- `protocol` and `component` declarations
- `extern` and FFI
- filesystem, network, environment, stdio, clock, RNG, and crypto effects
- `trust [...]`
- `@constant_time(trusted)`
- IFC behavior outside the admitted local subset
- CT behavior outside the admitted local checked subset and declared backend model
- revocation behavior outside local future-use denial for leased spawn authority
- `unbounded` mailboxes

## Standard-Library and Built-in Classification Seed

The initial standard-library and built-in surface should stay tiny.

Admitted built-in operations:

- local `send`
- local `spawn`
- `issue_lease`
- `revoke`
- archive derive and validate entry points for the admitted subset

Initial determinism and effect expectations:

- local `send`: exact effect `send`, determinism `@nondet`
- local `spawn`: exact effects `spawn` and `alloc`, determinism `@nondet`
- `issue_lease`: exact effect `alloc`, determinism `@det`
- `revoke`: no exact external effect in source terms, determinism `@det`
- archive derive: `alloc` as needed, determinism `@det`
- archive validate: `alloc` as needed, determinism `@det`

This table should be revisited in later rounds, but the first implementation should not broaden it casually.

## Failure Vocabulary

The implementation should use a small stable rejection and failure vocabulary from the start.

Required classes:

- `unsupported_feature`
- `unsupported_claim_surface`
- `authority_denied`
- `archive_validation_failed`
- `typehash_mismatch`
- `attestation_verification_failed`
- `feature_declaration_mismatch`
- `ifc_violation`
- `constant_time_violation`
- `revocation_observed_denied`
- `runtime_invariant_failed`

Expected meanings:

- `unsupported_feature` means the syntax or operation is outside the admitted prototype surface.
- `unsupported_claim_surface` means the request is syntactically meaningful in the full spec set but outside the current claim boundary.
- `authority_denied` means the runtime or checker refused an operation because required capability evidence was absent or invalid.
- `archive_validation_failed` means malformed or invalid archive ingress was rejected before typed access.
- `typehash_mismatch` means archive bytes or archive metadata did not match the expected type boundary.
- `attestation_verification_failed` means artifact trust verification did not succeed.
- `feature_declaration_mismatch` means a run or artifact was evaluated against the wrong declared runtime or toolchain feature set.
- `ifc_violation` means an information-flow rule in the admitted subset was violated.
- `constant_time_violation` means a checked CT rule in the admitted subset was violated.
- `revocation_observed_denied` means future use was denied after revocation was observed at the relevant boundary.
- `runtime_invariant_failed` means the runtime behaved contrary to the admitted local contract.

## Initial Corpus Targets

The first corpus should be concrete and small enough to run constantly.
Corpus source files use the canonical `.str` extension and `text/x-strata` source content type.

Positive seeds:

- `milestones/corpus/prototype-2/positive/parser.accept.local.roundtrip.str`
- `milestones/corpus/prototype-2/positive/checker.accept.local.basic-kernel.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.send-spawn.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.panic-no-replay.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.supervision-restart-new-pid.str`
- `milestones/corpus/prototype-3/positive/archive.accept.local.valid-typehash.payload`
- `milestones/corpus/prototype-4/positive/ifc.accept.local.basic-flow.str`
- `milestones/corpus/prototype-4/positive/ifc.accept.local.label-preserving-transform.str`
- `milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-branchless.str`
- `milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-table-free.str`
- `milestones/corpus/prototype-6/positive/revocation.accept.local.pre-revocation-use.str`

Negative seeds:

- `milestones/corpus/prototype-2/negative/parser.unsupported_feature.local.out-of-subset.str`
- `milestones/corpus/prototype-2/negative/checker.runtime_invariant_failed.local.invalid-kernel.str`
- `milestones/corpus/prototype-3/negative/archive.archive_validation_failed.local.malformed-archive.payload`
- `milestones/corpus/prototype-3/negative/archive.typehash_mismatch.local.wrong-typehash.payload`
- `milestones/corpus/prototype-3/negative/authority.authority_denied.local.missing-capability.payload`
- `milestones/corpus/prototype-3/negative/runtime.unsupported_feature.local.out-of-subset-operation.str`
- `milestones/corpus/prototype-4/negative/ifc.reject.local.illegal-label-transfer.str`
- `milestones/corpus/prototype-4/negative/ifc.unsupported_claim_surface.local.out-of-subset-policy.str`
- `milestones/corpus/prototype-5/negative/ct.reject.local.secret-dependent-branch.str`
- `milestones/corpus/prototype-5/negative/ct.unsupported_claim_surface.local.backend-not-declared.str`
- `milestones/corpus/prototype-6/negative/revocation.revocation_observed_denied.local.future-use.str`
- `milestones/corpus/prototype-6/negative/revocation.unsupported_claim_surface.local.out-of-subset-mode.str`

## Exit Condition for Prototype-0

`prototype-0` is complete when all of the following are true:

- the first admitted implementation slice is explicit enough that later milestones can be judged against it without re-deriving scope by hand
- the admitted surface is smaller than the full spec surface and visibly so
- the distinction among implemented, rejected, deferred, and not-in-claim surfaces is stable
- the first failure-code and corpus vocabulary are concrete
- the initial Rust implementation can begin without having to guess what the prototype is allowed to claim

## Deliberate Open Questions for Later Rounds

These are expected refinement points rather than unresolved blockers for `prototype-0` itself:

- the exact node and edge schema for the graph-shaped supervisor-plan data structure
- the precise compatibility contract for archived `ProcessId` across prototype versions
- the exact `scbor-v1` field layout and catalog hashing target for the diagnostic catalog artifact

This document should evolve across several rounds, but each round should narrow ambiguity rather than broaden the admitted surface.
