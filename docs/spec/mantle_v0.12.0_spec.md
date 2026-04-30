# Mantle v0.12.0 — Strata Runtime and Abstract Machine Specification

**Status:** Versioned runtime and abstract-machine specification  
**Audience:** runtime implementers, backend authors, toolchain authors, distributed-systems engineers, and security reviewers  
**Target language specification:** Strata v0.16.0  
**Normative language:** The key words **MUST**, **MUST NOT**, **REQUIRED**, **SHALL**, **SHALL NOT**, **SHOULD**, **SHOULD NOT**, **RECOMMENDED**, **NOT RECOMMENDED**, **MAY**, and **OPTIONAL** in this document are to be interpreted as described in BCP 14 [RFC2119] [RFC8174] when, and only when, they appear in all capitals.

---


<a name="mantle-v0-12-0-0-framing"></a>
## 0. Framing

Mantle is the normative abstract runtime contract for executing Strata programs that target a process-oriented runtime substrate.

Strata v0.16.0 defines language semantics, type-visible guarantees, ownership and borrowing rules, capability discipline, process semantics, distributed process references, protocol-boundary rules, exact effects, may-behaviors, deterministic artifact semantics, optional security-profile meaning, distributed-profile meaning, and source/build policy meaning. Mantle defines the runtime machinery that realizes those guarantees operationally without widening or weakening them.

Mantle is therefore:

- a typed process runtime;
- a capability-enforcing execution substrate;
- a supervision runtime;
- a mailbox, delivery, and lifecycle runtime;
- an effect-driver and capability-dispatch runtime;
- a destruction-preserving memory-runtime contract;
- a distributed-runtime contract;
- a mutually authenticated transport contract;
- a cluster-membership runtime;
- a code-distribution runtime;
- an upgrade-orchestration runtime when the upgrade profile is claimed;
- a causality-primitive runtime;
- a revocation-propagation runtime;
- a wire-format validation runtime; and
- an abstract machine contract that multiple concrete backends MAY implement.

Mantle is not itself the Strata language. Where Strata is already normative, Mantle refines runtime obligations only to the extent needed to execute those semantics faithfully.

This specification covers both local process execution and distributed runtime behavior. It does not make distribution transparent. Local and remote process references, local and remote sends, local and remote spawns, local and distributed supervision, local and cluster-propagating revocation, and single-cluster versus cross-cluster authority are separate runtime surfaces with separate acceptance points and typed failure behavior.

<a name="mantle-v0-12-0-1-purpose"></a>
## 1. Purpose

Mantle exists to make the Strata runtime story concrete rather than aspirational.

A conforming Mantle implementation MUST provide, at minimum:

- process creation, scheduling, suspension, resumption, and termination;
- per-process isolation;
- runtime-owned mailbox storage and delivery semantics;
- `send`, `send_blocking`, `send_remote`, `spawn`, and `spawn_remote` commit-or-return behavior;
- same-sender FIFO delivery from one sender to one receiver where required by this specification;
- explicit nondeterminism boundaries for cross-sender ordering, remote in-flight delivery, partition observation, driver completion, and readiness races;
- capability validation at every runtime authority boundary, including port connection and message authority boundaries;
- runtime handling for capability transfer, delegation, attenuation, derivation, lease-mediated revocation, and cluster-propagating revocation when enabled;
- supervision strategies, restart behavior, restart-intensity enforcement, supervisor-failure escalation, distributed-supervision partition stance realization, and reconciliation-handler invocation;
- runtime services needed by the optional `revocation`, `strata.upgrade.v1`, `strata.dist.federation.v1`, and `strata.ct.attested.v1` profiles when claimed;
- support for generated port stubs under `strata.port.stub.v1` when component-port interoperability is claimed;
- backpressure, rejection, and failure containment at port, mailbox, transport, repository, and remote-runtime boundaries;
- time and timer behavior, when timers are provided, that remains inside Strata’s `clock`, `block`, and scheduler-nondeterminism model;
- resource-limit and allocation-failure modes that are deterministic rather than silent or undefined;
- mutually authenticated encrypted cross-node transport;
- code distribution and repository-role behavior sufficient for remote spawn and upgrade admission;
- cluster membership validation, renewal, revocation, and propagation;
- heartbeat and partition-detection subsystems selected from the profiles defined in this specification;
- causality primitives for distributed supervision, revocation propagation, and membership changes;
- wire-format validation for archived messages, init bundles, capabilities, and module artifacts;
- observability sufficient to explain crashes, restarts, mailbox state, resource exhaustion, capability-denial outcomes, transport failures, membership changes, heartbeat state, partition events, repository fetches, revocation propagation, and reconciliation outcomes; and
- preservation of Strata’s type-visible drop, panic, nondeterminism, authority, artifact, cryptographic, and distribution semantics.

A runtime that additionally claims `mantle.progress.v1` MUST provide stronger progress enforcement as defined in Section 10.6.

The distributed subsystem profiles defined by this specification are:

```text
mantle.heartbeat.swim.v1
mantle.heartbeat.phi_accrual.v1
mantle.heartbeat.fixed.v1
mantle.partition.per_pair.v1
mantle.partition.gossip.v1
mantle.partition.quorum.v1
mantle.repo_auth.threshold.v1
mantle.repo_auth.delegated.v1
mantle.repo_auth.cluster_bound.v1
mantle.transport.strict.v1
mantle.transport.balanced.v1
mantle.transport.tiered.v1
```

`mantle.heartbeat.swim.v1`, `mantle.partition.per_pair.v1`, `mantle.repo_auth.threshold.v1`, and `mantle.transport.strict.v1` are the default profiles. `mantle.transport.balanced.v1` and `mantle.transport.tiered.v1` are reserved identifiers with no normative behavior in this specification.

Mantle is the contract the backend must satisfy. It is not a requirement that every implementation share one scheduler design, one queue implementation, one memory allocator, one ABI, one transport library, one repository backend, or one host integration strategy.

---

<a name="mantle-v0-12-0-2-scope-and-non-goals"></a>
## 2. Scope and non-goals

### 2.1 Scope

This specification covers:

- the runtime execution epoch;
- process identity and lifecycle;
- local and remote process-reference representation;
- mailbox ownership, acceptance, ordering, and delivery semantics;
- scheduler obligations, reduction-window baseline, safepoint density, fairness requirements, and scheduler-visible nondeterminism;
- local spawn, remote spawn, send, remote send, blocking send, supervision, restart, partition stance, reconciliation, and shutdown behavior;
- runtime capability representation, validation, delegation, attenuation, derivation, membership binding, repository authority, and cross-cluster authority;
- lease-mediated revocation and cluster-propagating revocation semantics when the `revocation` profile is enabled;
- effect-driver obligations and authority-denial behavior;
- panic, failure, divergence, non-progress containment, resource exhaustion, partition observation, transport failure, repository failure, and shutdown behavior;
- protocol-stub runtime obligations;
- runtime obligations induced by optional Strata security and distribution profiles;
- memory visibility, zero-copy obligations, message-transfer lifetime, archive-transfer lifetime, and destruction obligations;
- timer and resource-limit semantics;
- cross-node transport;
- code distribution and repository role architecture;
- cluster membership lifecycle and validity-window defaults;
- heartbeat profiles and heartbeat-piggyback payloads;
- partition-detection profiles;
- causality primitives: interval tree clocks, vector clocks, and version vectors;
- distributed supervision and reconciliation;
- cross-cluster federation runtime obligations when `strata.dist.federation.v1` is claimed;
- wire-format framing, validation, versioning, and conformance vectors;
- repository signing-authority profiles;
- runtime observability and feature declaration; and
- conformance requirements, adversarial scenarios, profile-specific fixtures, and conformance evidence.

### 2.2 Non-goals

Mantle does **not** define:

- a mandatory bytecode format;
- a tracing-GC requirement;
- distributed transparency;
- implicit local/remote dispatch;
- ambient cluster discovery;
- transparent cross-node actor semantics;
- user-defined effect handlers;
- arbitrary runtime `eval`;
- hot code upgrade beyond the runtime obligations needed by `strata.upgrade.v1`;
- hard real-time scheduling guarantees in the core runtime contract;
- a core selective-receive primitive or mailbox scanning surface;
- ambient peer `link` or `monitor` primitives in core Mantle;
- rollback of accepted messages, accepted spawn bundles, accepted remote sends, accepted remote spawns, or already-completed effects;
- hidden ambient access to filesystem, network, environment, arguments, stdio, clock, randomness, foreign code, process creation, repository access, cluster membership, cross-cluster authority, or node spawn;
- a concrete ML-DSA threshold cryptographic construction;
- normative behavior for `mantle.transport.balanced.v1` or `mantle.transport.tiered.v1`;
- a requirement that all backends expose the same native ABI; or
- a single required implementation strategy for scheduling, queues, allocation, ports, drivers, transport, repository storage, heartbeat, partition detection, or membership propagation.

If an implementation adds facilities outside this scope, those facilities MUST NOT weaken, bypass, or contradict the guarantees in this specification or in Strata v0.16.0.

---

<a name="mantle-v0-12-0-3-relationship-to-strata"></a>
## 3. Relationship to Strata

### 3.1 Language/runtime boundary

Strata remains the source of truth for:

- type meaning;
- ownership and borrowing semantics;
- exact effects and may-behaviors;
- determinism classification;
- process-visible send, remote send, spawn, remote spawn, and supervision semantics;
- `LocalPid<P>`, `RemotePid<P>`, and `Pid<P>` type meaning;
- distributed supervisor declarations and partition stances;
- reconciliation-handler surface types and `ReconcileDecision` vocabulary;
- cluster membership capability types;
- cross-cluster capability types;
- protocol regimes;
- optional security-profile meaning;
- optional distribution-profile meaning;
- archival `typehash` meaning;
- post-quantum cryptographic obligation declarations;
- artifact and hash semantics; and
- source-level policy meaning.

Mantle is the source of truth for how a runtime realizes those semantics operationally.

### 3.2 No semantic widening

A Mantle implementation MUST NOT introduce runtime behavior that would widen the language semantics, including by:

- replaying dequeued messages after panic, non-progress handling, shutdown, partition healing, reconciliation, or abnormal termination;
- silently dropping accepted local messages;
- silently dropping accepted remote messages after remote mailbox acceptance;
- implicitly retrying remote sends in a way that duplicates visible effects or hides commit-or-return state;
- implicitly granting authority;
- inferring cluster membership from network reachability alone;
- inferring remote-spawn authority from network reachability alone;
- inferring cross-cluster authority from transport connectivity alone;
- converting checked failures into implicit retries with duplicated visible effects;
- weakening deterministic destruction semantics;
- weakening archive validation before typed access;
- relaxing `typehash` checks at wire boundaries;
- altering the process-local single-message-at-a-time execution model;
- exposing shared mutable state across processes or nodes;
- making same-sender message ordering weaker than Strata requires;
- treating revocation as advisory after the runtime has observed the revoked state;
- treating partition detection as a silent timeout rather than a typed runtime-observable failure where Strata requires one; or
- inventing additional wildcard process, mailbox, remote, repository, or cluster operations beyond those defined by Strata and this specification.

### 3.3 Language target

Mantle v0.12.0 targets Strata v0.16.0. Runtime behavior for Strata execution is governed by Strata semantics and by this specification.

### 3.4 Strata tooling artifacts

Mantle is not required to validate `strata.semantic_query_request`, `strata.semantic_query_response`, `strata.semantic_diff`, `strata.semantic_edit_plan`, `strata.semantic_edit_application`, `strata.equiv_witness`, `strata.diagnostic_set`, `strata.diagnostic_catalog`, `strata.schema_catalog`, `strata.tooling_event`, or `strata.component_composition` artifacts. Runtime observability MAY be consumed by a Strata test harness, deployment admission controller, or toolchain to produce such artifacts, but the admission and validation of those artifacts is a Strata toolchain or deployment-policy responsibility unless a separate deployment policy explicitly says otherwise.

---

<a name="mantle-v0-12-0-4-conformance-model"></a>
## 4. Conformance model

### 4.1 Core Mantle conformance

A core-conforming Mantle runtime MUST implement:

- execution epochs and stable process identity within an epoch;
- isolated process state and runtime-owned mailbox state;
- single-message-at-a-time process stepping;
- `send`, `send_blocking`, and `send_remote` semantics, including acceptance, failure, ownership return, blocking edge cases, and remote in-flight behavior;
- `bounded(N)` mailboxes with `N` interpreted as logical queued-message capacity;
- per-sender FIFO delivery for a single sender/receiver pair where required by this specification;
- cross-sender nondeterminism without inventing a false total order;
- weak fairness for continuously enabled runnable processes;
- `spawn` and `spawn_remote` semantics with commit-or-return error behavior;
- required local and distributed supervision strategies and child modes;
- restart-intensity enforcement, restart throttling, partition stance realization, reconciliation dispatch, and escalation on supervisor failure;
- capability tables or semantically equivalent authority-tracking structures;
- capability transfer, attenuation, derivation, delegation, membership validation, repository authority validation, cross-cluster validation, and validation at every runtime authority boundary;
- effect validation and dispatch at every external effect boundary, plus runtime realization of allocation-resource effects;
- panic, non-progress, resource-exhaustion, transport-failure, partition, repository-unavailability, and runtime-detected failure handling consistent with Strata;
- the memory-visibility and happens-before guarantees defined by this specification;
- deterministic destruction semantics;
- timer behavior when timers are exposed;
- resource-limit handling with deterministic failure modes;
- cross-node transport under `mantle.transport.strict.v1`;
- cluster membership, heartbeat, partition detection, and code distribution sufficient for the distributed operations claimed by the compiled program and active policies;
- wire-format validation for all typed archive ingress;
- observability required by Section 20;
- the runtime obligations in Section 19; and
- the conformance obligations in Section 21.

### 4.2 Strata profile conformance

When a Mantle runtime claims support for optional Strata profiles, it MUST implement the corresponding runtime obligations:

- `ifc`: no additional core runtime mediation is REQUIRED beyond preserving profile-visible semantics, boundary metadata, adapter behavior, and faithful auditability of explicit declassification and endorsement paths;
- `ct`: no runtime behavior may invalidate the assumptions of compiler-checked constant-time code beyond the documented backend model;
- `revocation`: the runtime MUST implement lease, revoker, and declared revocation-mode mediation exactly as specified in Sections 15 and 27;
- `strata.upgrade.v1`: the runtime MUST provide the safe-point, module-admission, repository, signature, artifact-compatibility, and supervisor-orchestration behavior required for type-checked upgrade;
- `strata.dist.federation.v1`: the runtime MUST implement the cross-cluster authority, transport, spawn, distributed-supervision, reconciliation, and failure surfaces defined in Section 28; and
- `strata.ct.attested.v1`: the runtime MUST preserve and report attestation boundaries according to the active backend model and policy.

A runtime MUST NOT claim support for a profile if it implements only syntax acceptance or manifest metadata without the runtime behavior required by that profile.

### 4.3 Mantle progress profile

Mantle defines the optional runtime profile:

```text
mantle.progress.v1
```

A runtime claiming `mantle.progress.v1` MUST satisfy the stronger scheduler and non-progress obligations defined in Sections 10.6 and 13.4.

`mantle.progress.v1` is a runtime profile, not a new Strata language profile. A program compiled from the same Strata source may be valid on a core Mantle runtime and additionally benefit from stronger progress guarantees on a runtime claiming `mantle.progress.v1`.

### 4.4 Port interoperability conformance

A Mantle runtime that claims Strata component-port interoperability MUST implement the runtime side of:

```text
strata.port.stub.v1
```

Such a runtime MUST preserve protocol-regime semantics, typed boundary routing, reply-channel binding where applicable, acceptance and backpressure behavior, and manifest identity.

### 4.5 Heartbeat profile conformance

A conforming distributed Mantle runtime MUST select exactly one heartbeat profile for a cluster membership view:

```text
mantle.heartbeat.swim.v1
mantle.heartbeat.phi_accrual.v1
mantle.heartbeat.fixed.v1
```

`mantle.heartbeat.swim.v1` is the default profile. The selected profile MUST be declared in the runtime feature declaration and MUST remain consistent across a cluster membership view unless a policy-admitted profile-change protocol has quiesced the cluster.

All heartbeat profiles MUST produce the common observable events defined in Section 23: `Suspect`, `Failed`, and `Recovered`.

### 4.6 Partition profile conformance

A conforming distributed Mantle runtime MUST select exactly one partition-detection profile for a cluster membership view:

```text
mantle.partition.per_pair.v1
mantle.partition.gossip.v1
mantle.partition.quorum.v1
```

`mantle.partition.per_pair.v1` is the default profile. The selected partition profile consumes heartbeat output through the profile-independent interface defined in Section 24 and MUST surface typed `PartitionDetected` information to remote operations, distributed supervisors, revocation propagation, membership observability, and policy enforcement where partition stance matters.

### 4.7 Repository authority profile conformance

A conforming distributed Mantle runtime MUST select exactly one repository authority profile for a cluster membership view when signed code distribution or remote spawn through an admitted repository path is enabled:

```text
mantle.repo_auth.threshold.v1
mantle.repo_auth.delegated.v1
mantle.repo_auth.cluster_bound.v1
```

`mantle.repo_auth.threshold.v1` is the default profile. A cluster MUST NOT admit more than one repository authority profile for the same repository trust domain at the same time.

### 4.8 Transport profile conformance

A conforming distributed Mantle runtime MUST implement:

```text
mantle.transport.strict.v1
```

The following identifiers are reserved and MUST NOT be claimed as implemented by a runtime unless an external profile specification supplies complete normative behavior accepted by the deployment policy:

```text
mantle.transport.balanced.v1
mantle.transport.tiered.v1
```

`mantle.transport.strict.v1` is defined in Section 22. It requires mutually authenticated encrypted transport and forbids plaintext and server-authenticated-only TLS for node-to-node transport.

### 4.9 Runtime feature declaration

A conforming runtime SHOULD expose a machine-readable feature declaration. A runtime MUST expose such a declaration if any of the following hold:

- it claims any optional Strata profile;
- it claims `mantle.progress.v1`;
- it claims `strata.port.stub.v1`;
- it executes distributed Strata operations;
- it exposes cross-node transport;
- it participates in cluster membership;
- it serves or fetches code through a repository role;
- it implements a heartbeat, partition, repository-authority, or transport profile;
- it exposes filesystem operations whose runtime classification is needed for Strata `fs_observation` determinism analysis;
- it exposes message-observation or replay-capture evidence for Strata `external_message` determinism analysis; or
- it does not provide non-progress containment for generated safe Strata code, per Section 13.4.

The declaration requirements are defined in Section 20.6.

### 4.10 Backend freedom

A conforming Mantle implementation MAY vary in:

- scheduler architecture;
- queue implementation;
- memory allocator design;
- native ABI details;
- debug and tracing strategy;
- OS integration model;
- transport library;
- repository storage backend;
- heartbeat implementation;
- partition-detection implementation;
- membership propagation implementation;
- whether effect drivers are kernel-backed, userspace-backed, sandbox-backed, or process-backed; and
- whether scheduling is cooperative, preemptive, event-loop based, work-stealing, or hybrid.

Those freedoms end where Strata-visible semantics begin.

In particular, backend freedom does **not** include freedom to reinterpret:

- the meaning of `bounded(N)`;
- acceptance points;
- ownership return on pre-acceptance failure;
- remote transfer commit points;
- capability validity;
- cluster membership validity;
- required failure distinctions;
- archive validation;
- wire-format type identity; or
- the happens-before guarantees in Section 18.

---

### 4.11 Implementation labels

The following implementation labels are normative:

- **Mantle-conforming runtime** — a runtime that satisfies all core obligations in this document for the feature declaration it publishes.
- **Reference Mantle** — the canonical implementation used to resolve ambiguity, publish reference fixtures, and provide default operational behavior for conformance testing.
- **Compatible backend** — a backend that attempts to preserve Strata/Mantle semantics but does not claim full Mantle conformance.
- **Profile-conforming backend** — a backend that claims a named subset of profiles and publishes the exact feature declaration and evidence used for that claim.
- **Non-conforming implementation** — an implementation that accepts or runs Strata artifacts but violates a required runtime, safety, security, artifact, transport, or observability obligation.

An implementation MUST NOT advertise a broader label than its conformance evidence supports. A backend that implements only local processes is not a distributed Mantle runtime. A backend that implements distributed messaging without strict transport, capability validation, typed partition behavior, and repository/admission checks is not a distributed Mantle-conforming runtime.

<a name="mantle-v0-12-0-5-core-invariants"></a>
## 5. Core invariants

The following invariants are normative.

1. No shared mutable process state exists across processes.
2. A process handles at most one message at a time.
3. Mailboxes are runtime-owned, not user-owned.
4. Core Mantle exposes no raw `receive`, selective receive, mailbox scan, or ambient peer lifecycle-monitor primitive to safe code.
5. A message is fully materialized before it is accepted by the receiver mailbox or equivalent pending-delivery structure.
6. Accepted transfers are never rolled back.
7. Failed fallible transfers return ownership where the Strata API requires ownership return.
8. Accepted local messages are never silently dropped.
9. Local accepted-message delivery is at-most-once.
10. Dequeued messages are never automatically replayed after panic, non-progress handling, shutdown, or abnormal termination.
11. Messages from one sender to one receiver preserve send order.
12. Messages from different senders to the same receiver have no required global total order.
13. For `bounded(N)`, `N` means the maximum number of accepted queued messages awaiting delivery to that process.
14. Logical mailbox fullness is distinct from general memory or transport exhaustion.
15. A continuously enabled runnable process MUST eventually be scheduled unless the runtime is shutting down or has failed closed.
16. A runtime claiming `mantle.progress.v1` MUST strengthen progress beyond weak fairness as specified in Section 10.6.
17. A runtime that does not provide non-progress containment for generated safe Strata code MUST declare that fact explicitly in its runtime feature declaration per Section 20.6.
18. Every external effect passes through runtime capability validation or through a trusted backend path proven equivalent to such validation.
19. Capability possession is explicit and runtime-scoped; there is no ambient capability namespace visible to safe user code.
20. The runtime MUST NOT accept a forged, stale, corrupted, type-confused, revoked, generation-stale, or authority-widened capability handle as valid.
21. Lease-mediated capability use checks revocation at the point of use when the `revocation` profile is enabled.
22. Revocation affects future uses and never retroactively cancels already-completed operations.
23. Supervision is the core lifecycle and failure-observation mechanism between processes.
24. Core Mantle does not provide ambient `link` or `monitor` primitives that inject peer lifecycle events into ordinary user mailboxes.
25. Deterministic destruction is preserved at the source-visible boundary even if the implementation uses regions, arenas, reference counting, or other internal strategies.
26. Restarting a process creates a new `ProcessId`.
27. Child restart never implies state restoration unless source code explicitly reconstructs state from durable inputs.
28. Supervisor policy never causes automatic replay of already-completed side effects.
29. Resource exhaustion MUST fail deterministically at the relevant operation boundary or cause fail-closed termination of the affected process, supervision scope, or runtime instance.
30. Scheduler freedom exists only inside the observable constraints permitted by Strata’s nondeterminism model and this specification.
31. A runtime failure mode MUST NOT silently degrade into weaker authority, weaker isolation, weaker message-ordering, weaker visibility, or weaker destruction semantics.
32. A runtime MAY fail closed where faithful execution cannot be preserved.

33. There is no ambient cluster-membership autodiscovery. A node is a cluster member only through an admitted membership capability and membership state.
34. Network reachability does not imply remote spawn authority.
35. Cross-node transport MUST be mutually authenticated and encrypted.
36. A remote send that has not been acknowledged by receiver-side acceptance remains in commit-or-return state.
37. Partition detection MUST surface through typed failure modes and runtime-visible events, not silent unstructured timeouts where Strata requires partition observation.
38. Archive validation is a trust boundary. No typed access to archive bytes is permitted before validation succeeds.
39. Causality metadata, including interval tree clocks, vector clocks, and version vectors, is runtime-managed and does not replace explicit language-level ordering guarantees.
40. Process state is never transmitted implicitly. Only explicit messages, init bundles, capability tokens, and archives cross node boundaries.
41. Cross-cluster authority is explicit. A valid transport channel between clusters does not by itself authorize cross-cluster operations.
42. Repository admission is fail-closed. Unverified, unsigned, policy-denied, typehash-mismatched, or provenance-denied code MUST NOT execute.

---

<a name="mantle-v0-12-0-6-runtime-architecture-model"></a>
## 6. Runtime architecture model

### 6.1 Abstract machine entities

Mantle consists conceptually of:

- an **execution epoch**;
- a set of **process instances**;
- a **scheduler**;
- runtime-owned **mailboxes**;
- a **capability kernel**;
- an **effect kernel**;
- zero or more **effect drivers**;
- a **supervision subsystem**;
- a **resource-accounting subsystem**;
- a **timer subsystem** when timers are exposed;
- an optional **revocation subsystem**;
- an optional **progress-enforcement subsystem** when `mantle.progress.v1` is claimed;
- an optional **protocol-monitor subsystem** for debug or interoperability support;
- a **transport subsystem** for cross-node communication;
- a **code-distribution subsystem**;
- a **repository-role subsystem** when repository authority is held by a node;
- a **cluster-membership subsystem**;
- a **heartbeat subsystem**;
- a **partition-detection subsystem**;
- a **causality-metadata subsystem**;
- a **revocation-propagation subsystem** when cluster-propagating revocation is enabled; and
- a **cross-cluster federation subsystem** when `strata.dist.federation.v1` is claimed.

These entities are abstract. A concrete implementation MAY fuse them physically, but it MUST preserve their semantic boundaries.

### 6.2 Process instance record

A process instance has at least the following runtime-observable or runtime-semantic fields:

- `process_id: ProcessId`
- `process_type: symbol or equivalent runtime type identity`
- `state: opaque typed state payload`
- `mailbox: runtime-owned queue or equivalent pending-delivery structure`
- `lifecycle_state`
- `supervisor_linkage`
- `capability_scope`
- `restart_metadata`
- `resource_accounting_metadata`
- `observability_metadata`
- `locality_metadata`
- `causality_metadata` where the process participates in distributed supervision
- `remote_reference_metadata` where the process is exposed through `RemotePid<P>`

The precise representation is implementation-defined.

### 6.3 Required runtime state partitions

A conforming runtime MUST keep distinct, at minimum:

- process state;
- mailbox storage;
- scheduler state;
- capability tracking state;
- effect-dispatch state;
- supervision bookkeeping;
- driver-owned external handles;
- timer bookkeeping when timers are exposed;
- resource-accounting state;
- revocation bookkeeping when enabled;
- progress-budget or safepoint bookkeeping when `mantle.progress.v1` is claimed;
- protocol-monitor bookkeeping when enabled;
- transport session state;
- cluster membership state;
- heartbeat state;
- partition-detection state;
- code-repository metadata and cache state;
- repository-authority state when held by a node;
- causality metadata;
- revocation-propagation metadata when cluster-propagating revocation is enabled; and
- cross-cluster federation metadata when federation is enabled.

The implementation MAY colocate these physically, but MUST preserve their semantic separation.

### 6.4 Optional runtime services and profiles

The following runtime services are optional unless demanded by Strata source, compiler lowering, runtime-profile claim, policy, or cluster admission:

- timer services;
- revocation services;
- cluster-propagating revocation;
- protocol monitors;
- progress-budget enforcement;
- debug or tracing surfaces;
- component-port interoperability surfaces;
- signed-on-demand code distribution;
- repository-role service;
- cross-cluster federation; and
- hot-upgrade orchestration for `strata.upgrade.v1`.

A runtime MUST fail closed rather than silently ignore a required service.

---

<a name="mantle-v0-12-0-7-execution-epoch-and-process-identity"></a>
## 7. Execution epoch and process identity

### 7.1 Execution epoch

An execution epoch is one runtime instance over which process identities are unique.

The epoch boundary is implementation-defined but MUST be no broader than a runtime instance lifetime. Restarting the entire runtime MAY begin a new epoch.

### 7.2 `ProcessId`

Mantle MUST realize Strata’s `ProcessId` semantics:

- each live or retired process instance in an epoch has exactly one `ProcessId`;
- the runtime MUST NOT reuse a `ProcessId` within the same epoch;
- supervisor restart of a child yields a new `ProcessId` even if the child occupies the same lexical supervisor slot or dynamic child template;
- equality and hashing over `ProcessId` MUST behave as Strata requires within an epoch.

### 7.3 Cross-epoch reuse

An implementation MAY reuse underlying machine identifiers across different epochs, but cross-epoch equality MUST never be represented as same-epoch equality in diagnostics, manifests, policy bookkeeping, or conformance output.

### 7.4 Diagnostic rendering

The diagnostic rendering of `ProcessId` is implementation-defined, but SHOULD be stable within an implementation family so logs and monitoring surfaces remain intelligible.

---

<a name="mantle-v0-12-0-8-process-model"></a>
## 8. Process model

### 8.1 Process definition contract

Every Strata process compiled for Mantle defines:

- a state type;
- a message type;
- an `init` entry point;
- a `step` entry point; and
- a mailbox policy.

Mantle MUST execute those processes as isolated state machines.

### 8.2 Isolation

A process MUST NOT share mutable state directly with another process.

Therefore:

- process state is private to that process instance;
- direct cross-process mutable borrows are forbidden;
- message transfer crosses a process boundary only by ownership transfer, copying of `Copy` data, or transfer of permitted runtime handles; and
- shared host resources are accessible only through explicit capabilities and effect boundaries.

### 8.3 Single-message stepping

Mantle MUST ensure that at most one invocation of `step` for a given process is executing at any time.

No implementation optimization may violate this, including work stealing, continuation splitting, speculative execution, reentrant driver callbacks, or port-stub dispatch.

### 8.4 Process-local sequentiality

Within one process, message handling is sequential in mailbox-dequeue order as determined by the runtime queue and scheduler.

Within that sequentiality, the process observes one current message and one current state value per `step` activation.

### 8.5 No selective receive or mailbox scanning in core

Core Mantle does not define:

- selective receive;
- mailbox search by pattern;
- queue reordering by user code;
- ambient priority messages;
- raw queue inspection by safe code; or
- hidden side channels that let user code observe deferred messages without dequeuing them.

A process observes only the next message dequeued by the runtime according to Section 9.

### 8.6 `ProcResult`

Mantle MUST realize the source-level meaning of:

```strata
enum ProcResult<S> {
    Continue(S),
    Stop(ExitReason),
}
```

Operationally:

- `Continue(new_state)` commits message consumption and installs `new_state` as the next state; and
- `Stop(reason)` commits message consumption and transitions the process to normal termination handling.

### 8.7 Initialization

A newly spawned process does not become message-runnable until its init bundle has been accepted by the runtime.

After acceptance:

- the child owns the init bundle;
- the child has a committed `ProcessId`;
- later initialization panic is a child failure, not a spawn failure; and
- the parent does not regain ownership of the init bundle.

### 8.8 Lifecycle states

A conforming Mantle runtime MUST distinguish at least the following lifecycle meanings:

- created but not yet runnable;
- runnable;
- running;
- blocked or waiting;
- suspended by runtime, supervisor, or policy;
- stopping;
- normally terminated;
- abnormally failed; and
- terminated due to panic, non-progress handling, or runtime-detected fatal execution failure.

A concrete implementation MAY name these states differently and MAY add internal states, but these distinctions MUST be representable for semantics, supervision, diagnostics, and conformance testing.

### 8.9 Capability set and process authority

A process executes with a runtime authority set derived from explicit capability parameters, explicit component imports, explicit delegation, explicit lease acquisition, or compiler-lowered supervisor-owned lexical authority.

A process MUST NOT acquire authority merely by being scheduled, by sharing an address space, by having a parent process, or by being supervised.

### 8.10 Local and remote process references

Mantle MUST represent local and remote process references so that the following distinctions are preserved at runtime:

- `LocalPid<P>` denotes a process in the current execution epoch on the current node.
- `RemotePid<P>` denotes a process in a remote execution epoch on a specific admitted node.
- `Pid<P>` is the source-level abstraction defined by Strata and MUST NOT erase locality where locality is semantically relevant.

A `RemotePid<P>` MUST carry or reference enough runtime identity to validate:

- target `NodeId`;
- target execution epoch;
- target `ProcessId`;
- expected process type identity;
- expected process artifact identity where remote spawn or code distribution is involved;
- connection epoch or transport-session identity for FIFO guarantees that depend on a valid transport session; and
- membership and authority context needed for use.

A runtime MUST NOT treat a remote reference as a local process pointer. A `RemotePid<P>` use crosses the transport, archive-validation, membership, authority, and partition-observation surfaces defined by this specification.

Borrows do not cross node boundaries. A borrowed value, borrowed capability, or borrowed process-state reference MUST NOT be serialized into a remote message, remote init bundle, repository artifact, or cross-cluster operation. Cross-node transfer requires ownership transfer, copy of permitted `Copy` data, archive serialization, or explicit transfer of a runtime-valid capability token.

Process state is never transmitted implicitly. Remote migration, upgrade, reconciliation, or replacement MAY transmit explicitly archived state only when Strata source, policy, and profile-specific runtime obligations authorize that transfer.

---

<a name="mantle-v0-12-0-9-mailboxes-and-delivery"></a>
## 9. Mailboxes and delivery

### 9.1 Runtime ownership

Mailboxes are runtime-owned queues associated with receiving processes.

User code MUST NOT access raw dequeue operations directly. User code observes mailbox behavior only through typed Strata process semantics, send results, blocking-send behavior, generated port stubs, and diagnostics.

### 9.2 Mailbox policies

Mantle MUST implement the two Strata mailbox policies:

- `bounded(N)`
- `unbounded`

For `bounded(N)`, `N` is the maximum number of **accepted queued messages** awaiting delivery for that process.

The following rules are normative:

- `N` counts messages, not bytes, heap cells, serialized size, queue segments, or implementation-defined weights;
- the message currently being executed by `step`, if any, is not counted as a queued message;
- a runtime MUST return `SendError::Full(msg)` only when accepting `msg` would exceed this logical queued-message bound; and
- the logical meaning of `bounded(N)` MUST be identical across all conforming Mantle runtimes.

A runtime MAY impose additional physical or administrative limits, including:

- global or per-process memory ceilings;
- queue-byte ceilings;
- transport-buffer ceilings;
- segment-allocation ceilings; or
- policy-based admission ceilings.

Exceeding those additional limits is **resource exhaustion**, not logical mailbox fullness. The runtime MUST NOT misreport such exhaustion as `Full` unless the logical message-count bound would also be exceeded.

### 9.3 Message materialization

Before a message is accepted, the runtime MUST ensure that the message payload, transferred ownership, and transferable runtime handles have been fully materialized into a representation that the receiver can later process safely.

A runtime MUST NOT expose partially constructed message state to the receiver, a driver, a port stub, a supervisor, or observability tooling as if it were an accepted message.

Zero-copy transfer is permitted only when the implementation preserves the same materialization, ownership, visibility, and lifetime semantics.

### 9.4 Acceptance point

A message is accepted when the runtime has committed the message into the receiver mailbox or into an equivalent runtime-owned pending-delivery structure that is semantically indistinguishable from mailbox insertion.

From that point onward:

- ownership transfer is final;
- the sender cannot reclaim the message;
- later receiver crash does not retroactively convert the operation into send failure;
- later supervisor shutdown does not retroactively convert the operation into send failure; and
- the accepted message may be consumed, remain queued, or be discarded only as part of process-teardown semantics that do not imply sender ownership return.

### 9.5 Required ordering guarantees

For messages sent from the same sender to the same receiver:

- send order MUST be preserved at acceptance and delivery.

Across different senders to the same receiver:

- no global total order is required;
- the runtime MAY choose any order consistent with local acceptance, scheduler behavior, and the causal rules in Section 18; and
- any resulting variation is part of scheduler-observable nondeterminism.

If an implementation provides stronger ordering, it MAY document that guarantee, but portable Strata programs MUST NOT rely on it unless the guarantee is part of the targeted runtime contract.

### 9.6 Delivery cardinality

For one runtime instance, local message delivery is at-most-once.

Mantle MUST NOT duplicate a successfully accepted message for the same receiver mailbox entry.

Mantle MUST NOT silently drop an accepted message while the receiver remains live and the runtime is otherwise executing normally.

If the runtime cannot preserve accepted-message storage due to unrecoverable post-acceptance resource failure, it MUST fail the affected process, supervision scope, or runtime instance closed. It MUST NOT pretend that the message was never accepted.

### 9.7 `send` API contract

Mantle MUST realize the local-send standard API semantics of:

```strata
fn send<P>(pid: LocalPid<P>, msg: P::Msg)
    -> Result<Unit, SendError<P::Msg>>
    ! [send] ~ [] @nondet;
```

Core Mantle defines no locality-erasing `send(Pid<P>, ...)`. A caller holding `Pid<P>` MUST inspect locality and choose `send` or `send_remote` explicitly according to Strata.

`send` is asynchronous with respect to receiver processing. It MUST NOT wait for the receiver to run `step`.

A successful return means the message was accepted into the local receiver mailbox. It does not guarantee that the receiver will process it successfully or at all before later termination.

A failed return means the message was not accepted and ownership of the original message returns in the error value.

### 9.8 Send failure variants

`SendError<M>` MUST carry the original message `M` on failure.

Mantle MUST preserve the semantic distinction among these runtime-observable failure causes whenever possible:

- `Full(msg)`
- `Stopped(msg)`
- `Crashed(msg)`
- `MailboxClosed(msg)`

If the implementation cannot distinguish the underlying closed-state cause at the point of rejection, it MUST use `MailboxClosed(msg)` rather than guessing.

If rejection is caused by pre-acceptance resource exhaustion unrelated to logical mailbox capacity and no more specific Strata-visible variant exists, the runtime MUST either:

- surface a documented implementation extension carrying the original value; or
- fail closed.

It MUST NOT silently drop `msg`, and it MUST NOT misclassify such exhaustion as `Full` merely for convenience.

### 9.9 Full bounded mailbox

A `bounded` mailbox MAY reject a send when accepting the message would exceed the logical queued-message capacity.

On this path:

- the runtime MUST return `SendError::Full(msg)` when the API exposes that variant;
- ownership of `msg` returns to the sender through the error value; and
- no receiver-side ownership or destruction path may also run for the same message instance.

### 9.10 Stopped targets

If the receiver terminated normally by returning `ProcResult::Stop`, later sends MUST fail with `Stopped(msg)` when that cause remains runtime-observable.

### 9.11 Crashed targets

If the receiver terminated abnormally due to panic, non-progress handling, authority violation treated as abnormal termination, resource failure, or runtime-detected fatal execution failure, later sends MUST fail with `Crashed(msg)` when that cause remains runtime-observable.

### 9.12 Mailbox closure

A mailbox MAY be closed explicitly by supervisor action, runtime teardown, policy action, or component-boundary shutdown.

Where mailbox closure is distinguishable from process stop or crash, the runtime MUST report `MailboxClosed(msg)`.

### 9.13 Unbounded mailboxes

`unbounded` mailboxes MUST NOT reject due solely to logical queue-capacity limits.

They MAY still fail closed on unrecoverable runtime resource exhaustion. Such failure is a runtime resource-failure mode, not normal capacity semantics, and MUST be reported or diagnosed as such.

### 9.14 `send_blocking`

Mantle MUST realize the semantics of the local blocking-send surface:

```strata
fn send_blocking<P>(pid: LocalPid<P>, msg: P::Msg)
    -> Result<Unit, SendError<P::Msg>>
    ! [send] ~ [block] @nondet;
```

Core Mantle defines no locality-erasing `send_blocking(Pid<P>, ...)`. A caller holding `Pid<P>` MUST inspect locality and choose `send_blocking` or `send_remote` explicitly according to Strata.

`send_blocking` blocks until the message is accepted or until acceptance becomes impossible under the relevant runtime state.

The runtime MAY implement blocking through parked continuations, condition waits, scheduler-managed waits, helper tasks, or equivalent mechanisms, but it MUST preserve:

- commit-or-return semantics;
- the `block` may-behavior;
- `@nondet` classification due to readiness and scheduling;
- ownership return on failure before acceptance; and
- eventual unblock with failure if the target becomes stopped, crashed, permanently closed, or otherwise incapable of accepting the message while the sender is blocked.

Base Mantle does **not** define a source-visible timeout or cancellation parameter for `send_blocking`. Absent an extension defined by the runtime or standard library, the operation blocks until acceptance or failure.

### 9.15 Timed or cancellable blocking-send extensions

If a runtime or standard library exposes timed or cancellable blocking-send variants, timeout and cancellation are resolved at the same acceptance point used for ordinary send acceptance.

The following rules are normative:

- if the message is accepted before timeout or cancellation is observed, the operation MUST return success;
- if timeout or cancellation is observed before acceptance, the operation MUST return the original message through the appropriate error path;
- the runtime MUST NOT produce an outcome in which a single blocking send both commits the message and returns ownership to the sender;
- the extension’s error surface, timeout clock source, and cancellation trigger MUST be documented; and
- any such extension MUST be covered by the conformance corpus.

### 9.16 No hidden receive surface

Mantle core exposes no raw `receive`, mailbox scan, selective receive, priority-message bypass, or queue inspection to safe code.

A process observes only the next message dequeued by the runtime according to this section.

Any extension that adds mailbox selection, queue scanning, or priority delivery as a source-visible feature is outside core Mantle and MUST NOT be advertised as core conformance.

### 9.17 Remote send acceptance

A remote send has two relevant acceptance surfaces:

1. the local port-of-departure, where the sending runtime accepts responsibility for attempting transport and owns the archived outgoing value; and
2. the receiver-side mailbox acceptance point, where the receiving Mantle runtime validates the archive and commits the message into the target mailbox or equivalent pending-delivery structure.

For the Strata `send_remote` result, `Ok(())` MUST mean receiver-side mailbox acceptance. Local port-of-departure acceptance alone is not success.

Before receiver-side mailbox acceptance, the send remains in commit-or-return state. Every `RemoteSendError<M>` variant generated before receiver-side mailbox acceptance MUST return ownership of the original message value or an equivalent reconstituted value whose ownership and semantic contents are identical for Strata purposes.

After receiver-side mailbox acceptance:

- ownership has transferred;
- the sender MUST NOT regain the message on later target crash, partition observation, supervisor restart, or reconciliation;
- no automatic replay is permitted; and
- the remote mailbox is governed by the receiving runtime's mailbox policy.

### 9.18 Remote send ordering

For a stable transport session, Mantle MUST preserve same-sender FIFO for remote sends from one sender to one receiver over the same `(sender_pid, receiver_pid, connection_epoch)` tuple after receiver-side acceptance.

The runtime is not required to impose a total order across:

- different senders;
- different transport sessions;
- reconnected connection epochs;
- different remote receivers;
- operations routed through different repository or federation paths; or
- operations separated by partition and reconciliation.

### 9.19 Remote send timeout and partition behavior

Remote send timeout is a runtime-policy failure surface represented by `RemoteSendError::Timeout(M)`. It is not a language-level latency guarantee.

If the partition subsystem observes a partition before receiver-side mailbox acceptance, the runtime MUST report `RemoteSendError::NodePartitioned(M)` or another Strata-equivalent typed failure that preserves ownership return.

If the receiver-side mailbox accepted the message before the partition was observed by the sending runtime, the message remains accepted. Partition observation MUST NOT retroactively convert an accepted send into a failed send.

---

<a name="mantle-v0-12-0-10-scheduler-and-progress-semantics"></a>
## 10. Scheduler and progress semantics

### 10.1 Scheduler freedom

Mantle does not mandate one scheduler architecture.

Implementations MAY use:

- cooperative scheduling;
- preemptive scheduling;
- event-loop scheduling;
- work-stealing runtimes;
- thread-per-core or thread-pool designs;
- backend-native async runtimes; or
- hybrids of the above.

### 10.2 Base scheduler obligations

Whatever architecture is chosen, the runtime MUST preserve these observable semantics:

- one process executes at most one `step` at a time;
- same-sender FIFO is preserved;
- accepted messages are not duplicated;
- accepted messages are not silently dropped;
- cross-sender ordering is not over-constrained beyond what the runtime actually guarantees;
- blocking runtime operations do not permanently stall unrelated runnable processes by design; and
- scheduler-dependent outcomes remain within Strata’s `scheduler` nondeterminism model and this specification.

### 10.3 Weak fairness

Mantle requires weak fairness.

If a process is continuously enabled, runnable, and not blocked by its own operation, supervisor state, resource exhaustion, or runtime shutdown, the scheduler MUST eventually schedule it.

This requirement does not force a particular scheduling algorithm and does not require real-time latency bounds. It prohibits runtime designs where an otherwise runnable process can be predictably starved forever solely because of scheduler policy.

### 10.4 Starvation prohibition

A conforming runtime MUST NOT introduce systematic starvation as a deliberate semantic feature.

Starvation caused by source program behavior, such as a process that never reaches a documented cooperative safepoint on a runtime that requires one, is a program/runtime liveness concern. Starvation that is a predictable consequence of a conforming program running on the runtime’s scheduler design is non-conforming.

### 10.5 Yield points, safepoints, and preemption

A concrete implementation MAY rely on compiler-inserted safepoints, backend yield points, cooperative polls, time slicing, reduction counting, runtime interrupts, or equivalent mechanisms.

Whichever method is used MUST NOT alter source-visible semantics other than the allowed scheduling nondeterminism already modeled by Strata.

If cooperative scheduling is used, the compiler/runtime pair MUST define where yield opportunities occur for generated safe code sufficiently for conformance testing and operational diagnosis.

For cooperative scheduling, yield opportunities for generated safe code MUST exist at at least the following classes of boundaries:

- every function call;
- every backward branch;
- every allocation;
- every blocking operation;
- every message send;
- every mailbox dequeue; and
- every capability use.

### 10.6 `mantle.progress.v1`

A runtime claiming `mantle.progress.v1` MUST provide bounded progress enforcement for generated safe Strata code.

The following requirements are normative for that profile:

- generated safe code MUST either be preemptible by the runtime or contain scheduler-observable safepoints at bounded abstract work intervals;
- a process MUST NOT be able to monopolize an ordinary scheduler worker indefinitely without reaching a preemption point, safepoint, or documented progress budget boundary;
- blocking effects, port operations, driver calls, and foreign calls MUST NOT monopolize scheduler workers responsible for ordinary process execution;
- the runtime MUST document its progress-enforcement model, such as reduction counting, safepoint density, execution budgets, watchdog deadlines, or equivalent mechanisms;
- the runtime MUST expose observability sufficient to diagnose progress-budget overruns or equivalent non-progress events; and
- the runtime MAY classify a process that exceeds the documented progress budget as non-progressing and terminate it abnormally.

The required bound may be expressed in abstract work units rather than wall-clock time. `mantle.progress.v1` is a progress profile, not a real-time profile.

### 10.7 Blocking interactions and driver isolation

If a process performs a blocking runtime operation, the runtime SHOULD prevent unrelated runnable processes from being permanently stalled by that decision.

The implementation MAY achieve this through separate scheduler pools, asynchronous drivers, dedicated blocking threads, IO reactors, continuation parking, or equivalent designs.

A blocking operation MAY block the calling process. It MUST NOT become a hidden global stop-the-world event except where the runtime is entering fail-closed shutdown.

For runtimes claiming `mantle.progress.v1`, this requirement is strengthened from **SHOULD** to **MUST**.

### 10.8 Scheduler-visible nondeterminism

Mantle MUST treat at least the following as permissible scheduler-observable nondeterminism sources when they affect language-visible outcomes:

- competing arrivals from different senders;
- receiver readiness order;
- completion order among independently enabled events;
- progress order involving `send_blocking` and comparable runtime-mediated waits;
- timer readiness relative to ordinary messages; and
- effect-driver completion order across independent effects.

Nondeterminism is not a license to violate explicit ordering, ownership, capability, or destruction rules.

### 10.9 No hard real-time guarantee in core

Core Mantle and `mantle.progress.v1` do not guarantee fixed latency, deadline scheduling, or real-time priority semantics.

Any runtime that wishes to make such claims MUST do so through a stricter, separately identified runtime contract outside this specification.

### 10.10 Reduction baseline and distributed safepoints

The baseline scheduler work window for generated safe Strata code is **2000 reductions**.

A reduction is an abstract backend-defined unit of interpreter, bytecode, native lowering, or runtime work. The backend MAY define the exact mapping from source operations to reductions, but it MUST declare the actual reduction window in the runtime feature declaration field `scheduler.reduction_window`.

A runtime MAY use a smaller or larger actual window only if:

- it documents the mapping sufficiently for conformance testing;
- it reports the actual value in the feature declaration;
- it preserves weak fairness in core Mantle; and
- it satisfies the stricter bounded-progress obligations when claiming `mantle.progress.v1`.

The following are mandatory safepoint or observation classes for distributed execution:

- remote-send local port-of-departure;
- remote-send receiver-side acceptance;
- remote-spawn dispatch;
- remote-spawn target acceptance;
- partition-event observation;
- capability validation at a cross-node boundary;
- repository fetch completion or failure;
- archive validation success or failure;
- revocation-propagation observation; and
- distributed-supervision reconciliation invocation.

### 10.11 Distributed blocking isolation

The blocking executor or isolation strategy described in Section 10.7 MUST cover:

- transport I/O;
- repository fetches;
- heartbeat transmission when synchronous;
- partition-detection I/O when synchronous;
- membership synchronization;
- revocation propagation I/O;
- cross-cluster handshakes;
- archive validation over untrusted bytes; and
- reconciliation handlers when they may block or run for nontrivial time.

A runtime MUST NOT allow a stalled transport, unavailable repository, partitioned peer, or slow reconciliation handler to monopolize ordinary scheduler workers responsible for unrelated runnable processes.

---

<a name="mantle-v0-12-0-11-spawn-semantics"></a>
## 11. Spawn semantics

### 11.1 Surface meaning

Mantle MUST implement the runtime meaning of:

```strata
spawn P(a1, ..., aN)
```

and of the canonical library form:

```strata
fn spawn<P>(args: InitArgs<P>)
    -> Result<Pid<P>, SpawnError<InitArgs<P>>>
    ! [spawn] ~ [] @nondet;
```

### 11.2 Commit-or-return

Spawn is a fallible ownership transfer.

Therefore:

- on failure before acceptance, the runtime MUST return the original init-argument bundle in the error value;
- on success, ownership transfer is committed and MUST NOT be rolled back; and
- resource exhaustion, authority denial, and backend unavailability MUST fail before acceptance or become child/runtime failure after acceptance; they MUST NOT create ambiguous ownership.

### 11.3 Acceptance and success

The runtime MUST return `Ok(pid)` only after:

- it has accepted the child init-argument bundle;
- it has created a process instance record;
- it has allocated or otherwise committed a unique `ProcessId` for the child;
- it has associated the child with its supervisor or root lifecycle context; and
- the parent can soundly treat the child as having been spawned.

The runtime is not required to delay success until the child finishes `init`. Strata forbids converting post-acceptance child-init panic into spawn failure.

### 11.4 Required spawn errors

A conforming runtime MUST provide the required semantic error variants carrying the original bundle:

- `Denied(args)`
- `Exhausted(args)`
- `BackendUnavailable(args)`

`Denied` covers capability or policy denial.

`Exhausted` covers resource exhaustion that prevents accepting the child.

`BackendUnavailable` covers missing or disabled backend/runtime machinery required to create the child.

### 11.5 Child init failure

If child initialization panics or otherwise fails after successful spawn acceptance:

- the child is considered to have failed;
- supervisor policy applies;
- the original `spawn` call remains successful; and
- the original init bundle is not returned to the parent.

### 11.6 Spawn authority enforcement

Dynamic spawn outside lexical supervisor-granted child declarations requires runtime enforcement of the corresponding `Cap<Spawn<...>>` authority or an equivalent compiler-proven lowering.

The runtime MUST NOT permit unauthorized process creation through hidden backdoors, inherited ambient authority, driver shortcuts, debug hooks, or privileged helper APIs visible to safe code.

Spawn acceptance, rejection, and child-start observability MUST preserve spawn-site classification when the compiler-lowered plan or runtime API carries that classification. The canonical `spawn_kind` values are:

- `lexical_supervisor_child`
- `dynamic_local`
- `dynamic_remote`
- `simple_one_for_one_dynamic`
- `distributed_supervisor_remote_child`
- `upgrade_orchestration_spawn`

A runtime MAY report `unknown` only for implementation-defined runtime-originated process creation that is not visible to safe Strata source and is not used as Strata conformance or evaluation evidence. A Strata-visible spawn site with missing classification is a toolchain or runtime observability defect.

### 11.7 Supervisor-owned lexical authority

For lexical child declarations inside `supervise`, the runtime MAY rely on compiler-lowered supervisor plans rather than a first-class runtime `Spawn` capability value, provided the resulting behavior is semantically equivalent to explicit authority.

Such children are observed as `spawn_kind = lexical_supervisor_child` unless they are created through a simple-one-for-one template or distributed-supervisor plan, in which case the more specific `simple_one_for_one_dynamic` or `distributed_supervisor_remote_child` classification is used.

### 11.8 Spawn ordering and visibility

Successful spawn acceptance happens-before the child becomes runnable.

After `spawn` returns `Ok(pid)`, the parent MAY send messages to `pid` subject to normal mailbox policy. The runtime need not run the child immediately, but it MUST preserve the causal ordering defined by Section 18.

### 11.9 Remote spawn surface

Mantle MUST implement the runtime meaning of Strata remote spawn operations:

```strata
fn spawn_remote<P>(node: NodeId, args: InitArgs<P>)
    -> Result<RemotePid<P>, RemoteSpawnError<InitArgs<P>>>
    ! [spawn, net, dist] ~ [block] @nondet;
```

and the placement-policy variants defined by Strata.

Remote spawn is a fallible ownership transfer. Before target-node acceptance, the runtime MUST return ownership of the init-argument bundle on every `RemoteSpawnError<InitArgs<P>>` variant. After target-node acceptance, ownership has transferred and MUST NOT be rolled back.

### 11.10 Remote spawn acceptance

Remote spawn returns `Ok(remote_pid)` only after the target Mantle runtime has:

- authenticated the sending node;
- verified target-node cluster membership;
- validated `Cap<NodeSpawn<Placement>>` and any required `Cap<ClusterMember<C>>`;
- resolved the placement target;
- verified that the target node has or can obtain the required process artifact through an admitted code-distribution path;
- validated archive compatibility for `InitArgs<P>`;
- accepted the init bundle;
- allocated or committed a remote `ProcessId`;
- associated the child with the correct local or distributed supervisor context; and
- returned a remote reference whose identity is sufficient for later validation.

The target runtime is not required to delay remote-spawn success until child `init` completes. Post-acceptance child-init panic is a remote child failure, not a remote-spawn failure.

### 11.11 Remote spawn errors

Mantle MUST generate Strata-equivalent `RemoteSpawnError<A>` variants for at least:

- target node unreachable;
- target node partitioned;
- no suitable node under placement policy;
- authority denied;
- target runtime resource exhaustion;
- backend or repository unavailable;
- protocol mismatch;
- archive or artifact compatibility failure;
- crypto-policy mismatch; and
- timeout before target-node acceptance.

Where the Strata standard error enum uses a narrower variant set, Mantle MUST map the concrete runtime condition to the closest permitted variant without losing ownership-return semantics.

---

<a name="mantle-v0-12-0-12-supervision-and-lifecycle-observation"></a>
## 12. Supervision and lifecycle observation

### 12.1 Role

Supervision is the structured runtime mechanism for starting, observing, stopping, and potentially restarting child processes.

Mantle MUST implement supervision as a first-class runtime concept rather than as ad hoc library convention.

### 12.2 Required strategies

A conforming runtime MUST support the Strata supervision strategies:

- `one_for_one`
- `rest_for_one`
- `one_for_all`
- `simple_one_for_one`

Their meanings are:

- `one_for_one`: if one child terminates and is eligible for restart, only that child is restarted;
- `rest_for_one`: if child `Ci` terminates and triggers strategy action, the affected suffix of children started after `Ci` is terminated in reverse start order, then `Ci` and the affected suffix are restarted in start order as permitted by child modes;
- `one_for_all`: if one child terminates and triggers strategy action, all other affected children are terminated and then restarted in start order as permitted by child modes; and
- `simple_one_for_one`: a simplified `one_for_one` supervisor over a dynamic child template, where each active child is an instance of the same logical child specification.

The runtime MAY expose additional strategies only if they are explicitly identified as extensions and do not alter the semantics of the required strategies.

### 12.3 Required child modes

A conforming runtime MUST support:

- `permanent`
- `transient`
- `temporary`

The direct child-mode rules are:

- `permanent`: the child is eligible for restart regardless of whether it terminated normally or abnormally;
- `transient`: the child is eligible for restart only after abnormal termination of that child instance; and
- `temporary`: the child is never restarted automatically.

For group restart strategies (`rest_for_one` and `one_for_all`):

- affected `permanent` and `transient` siblings that are terminated as a consequence of another child’s failure MUST be recreated as part of the group restart unless the supervisor itself escalates or exceeds restart intensity; and
- affected `temporary` siblings MUST be stopped but not restarted automatically.

### 12.4 Failure propagation model

Child failure propagation is:

```text
child failure observed
    -> child outcome classified
    -> supervisor failure event recorded
    -> applicable strategy selected
    -> affected children stopped if required
    -> restart, stop, or escalation decision executed
```

This is a semantic model, not a required implementation call stack.

The runtime MUST make the child failure visible to the supervising context before executing policy that depends on the failure. Visibility MAY be represented by an internal event, supervisor state transition, or equivalent mechanism.

### 12.5 Child start order

Children declared in a supervisor scope MUST start in declaration order unless the generated supervisor plan explicitly permits another order.

### 12.6 Child stop order

Children stopped by orderly supervisor shutdown MUST stop in reverse declaration order unless the generated supervisor plan explicitly permits another order.

### 12.7 `simple_one_for_one` dynamic-child semantics

For `simple_one_for_one`:

- the supervisor holds one dynamic child template;
- each started child is an instance of that template with instance-specific arguments or identity;
- restart intensity is counted at the supervisor scope across all dynamic instances;
- restart of one failed instance affects only that instance unless restart intensity or supervisor failure causes broader escalation; and
- because dynamic instances need not have one total source declaration order, orderly bulk shutdown of currently active dynamic instances MAY use an implementation-defined order unless the generated supervisor plan establishes a stronger order.

### 12.8 Restart semantics

On restart:

- the failed child is considered terminated;
- the restarted child receives a new `ProcessId`;
- `init` is rerun;
- no pre-termination in-memory state is restored automatically;
- mailbox contents of the failed instance are not automatically replayed into the replacement instance; and
- any replay or recovery of durable state must come from explicit program logic.

### 12.9 No side-effect replay

A restart MUST NOT cause automatic replay of:

- the dequeued message that was executing at crash time;
- accepted sends;
- filesystem effects;
- network effects;
- clock or random reads;
- declassification or endorsement sites;
- FFI calls; or
- any other already-completed visible effect.

### 12.10 Restart intensity and backoff

The runtime MUST enforce the explicit restart-intensity window configured by the source-level supervisor declaration or its compiler lowering.

Upon exceeding the configured limit, the implementation MUST fail the relevant supervision scope according to the declared strategy instead of silently retrying forever.

A conforming runtime MUST also provide restart throttling sufficient to prevent an unbounded tight restart loop from being the required behavior of a conforming supervisor.

If the compiler lowering or runtime admission policy supplies explicit restart-backoff parameters, such as:

```text
mode: none | fixed | exponential
initial_delay_ms: u64
max_delay_ms: u64
jitter_pct: u8
```

then the runtime MUST apply them exactly.

If no explicit backoff parameters are supplied, the runtime MUST apply a documented default throttling policy. Portable programs MUST NOT depend on the exact timing of that default.

### 12.11 Supervisor failure while handling child failure

If a supervisor fails while observing, classifying, or handling a child failure, the supervisor’s own failure MUST propagate to its parent supervisor or root runtime failure handler.

The runtime MUST NOT lose the original child failure silently. Diagnostics SHOULD preserve both the child failure and the supervisor failure where possible.

If the failed supervisor has already accepted responsibility for restart decisions but has not completed them, the parent supervisor or root runtime handler assumes responsibility for the failed supervision scope according to the applicable strategy.

### 12.12 Supervisor visibility

Supervisors MUST be able to distinguish, to the extent the runtime can observe, whether a child ended:

- normally;
- due to panic;
- due to non-progress handling or watchdog action;
- due to authority violation treated as abnormal termination;
- due to resource exhaustion;
- due to explicit shutdown; or
- due to parent or supervisor teardown.

### 12.13 Failure observation boundary

In core Mantle, supervision is the only source-visible runtime failure-observation relation among processes.

Mantle does not define ambient peer `link` or `monitor` primitives that inject another process’s lifecycle events into ordinary user mailboxes.

A process may learn of another process’s lifecycle only through:

- supervision relationships;
- explicit application-protocol messages;
- capabilities defined by an extension outside core Mantle; or
- diagnostics and observability surfaces that are not ordinary process messages.

Any lifecycle-observation extension is outside core Mantle and MUST NOT weaken the structured supervision model.

### 12.14 Supervisor capability and state isolation

A supervisor does not acquire ambient access to a child’s internal mutable state merely by supervising it.

Supervision is a lifecycle relation, not a shared-memory escape hatch.

A supervisor may possess authority to start, stop, restart, or observe child lifecycle state only through supervisor semantics granted by Strata, compiler lowering, explicit capabilities, or runtime policy consistent with those.

### 12.15 Distributed supervisors

A distributed supervisor is a supervisor that manages local children, remote children, or both.

Mantle MUST realize distributed supervisor declarations by maintaining, for each remote child:

- target placement policy;
- target `NodeId` when resolved;
- child process type identity;
- artifact identity;
- current `RemotePid<P>` if accepted;
- partition stance;
- restart mode;
- restart history;
- causality context;
- reconciliation handler identity where configured; and
- authority required for remote spawn and restart.

The runtime MUST NOT treat a remote child as a local child merely because the node is currently reachable. Remote lifecycle observation crosses heartbeat, partition detection, transport, membership, and causality surfaces.

### 12.16 Partition stance realization

Mantle MUST realize the Strata partition stances:

```strata
enum PartitionStance {
    WaitIndefinitely,
    FailAfter(Duration),
    FailAfterWithReconcile(Duration, ReconcileHandler),
}
```

`WaitIndefinitely` keeps the child in a partition-wait state until the partition heals, the supervisor terminates, policy forces shutdown, or the runtime fails closed.

`FailAfter(d)` starts a runtime timer when the partition subsystem reports the relevant remote child as failed or unreachable. If reachability is not restored before `d`, the child is treated as failed for supervisor-policy purposes.

`FailAfterWithReconcile(d, handler)` follows `FailAfter(d)` and, on partition heal or conflicting child observations, invokes the configured reconciliation handler with a runtime-provided `CausalityContext`.

### 12.17 Distributed supervision causality

Every runtime-visible supervision event in a `DistributedSupervisor` tree MUST be stamped with `std::causality::IntervalTreeClock` metadata before emission, reconciliation, persistence, or cross-node forwarding.

This requirement applies to at least:

- remote child spawn accepted;
- remote child init failed;
- remote child crashed;
- remote child normally stopped;
- partition suspected;
- partition failed;
- partition healed;
- restart attempted;
- restart accepted;
- restart denied;
- reconciliation started;
- reconciliation decision produced;
- reconciliation action committed; and
- supervisor escalation.

### 12.18 Reconciliation decision realization

Mantle MUST realize the closed Strata `ReconcileDecision<P>` vocabulary:

- `KeepA`;
- `KeepB`;
- `KeepAWithMergedState(P::State)`;
- `KeepBWithMergedState(P::State)`;
- `KillBoth`;
- `KillBothAndRestart`;
- `KillBothAndRestartWith(InitArgs<P>)`;
- `SuspendBothPendingOperator`; and
- `DeferDecision(Duration)`.

The runtime supplies causal context and executes the action vocabulary. User code supplies assessment logic only.

A reconciliation handler MUST run with no ambient authority. It receives only the arguments, capabilities, and context authorized by its Strata signature and active policy. Handler panic MUST generate `ReconcileError::HandlerPanic`. Handler timeout MUST generate `ReconcileError::Timeout`.

### 12.19 Remote restart semantics

Restarting a remote child creates a new `ProcessId` on the target node and a new `RemotePid<P>` for the supervisor.

A distributed supervisor MAY restart a child on the same node or elsewhere only when its placement policy, authority, membership view, and partition stance permit that action. A restart elsewhere MUST NOT imply implicit state migration. State transfer is allowed only through explicit archived state, explicit init arguments, or Strata upgrade/reconciliation mechanisms that authorize such transfer.

---

<a name="mantle-v0-12-0-13-failure-panic-non-progress-and-shutdown"></a>
## 13. Failure, panic, non-progress, and shutdown

### 13.1 No exceptions

Mantle MUST preserve Strata’s no-exceptions model.

Expected failure remains represented through `Result` or `Option`, not through hidden runtime exception control flow.

A concrete implementation MAY internally use traps, unwinding, structured exceptions, cancellation, or equivalent mechanisms, but those mechanisms MUST NOT become source-visible exceptions.

### 13.2 Panic semantics

A panic is a may-behavior.

Operationally, if panic escapes a process `step` activation:

- the current message is considered consumed;
- the process terminates abnormally;
- supervision policy is consulted; and
- the runtime MUST NOT automatically replay the interrupted message.

### 13.3 Panic implementation freedom

A concrete runtime MAY realize panic by unwinding, trapping, task abortion, or equivalent fatal activation termination, provided the observable result matches Strata semantics.

### 13.4 Non-progress and divergence

Divergence is a may-behavior, not an exception.

A base Mantle runtime SHOULD provide some form of non-progress containment for generated safe Strata code. A runtime that omits non-progress containment entirely:

- MUST explicitly declare the absence of non-progress containment in its runtime feature declaration per Section 20.6;
- MUST NOT claim `mantle.progress.v1`; and
- MUST document that a non-terminating or non-yielding `step` activation can monopolize a scheduler worker indefinitely without supervision observing a failure.

The rationale is that a runtime without any non-progress containment is not operationally safe for supervised services in the general case. Declaring this property explicitly lets deployers reason about whether a given runtime is appropriate for their workload class.

If the runtime includes divergence detection, watchdogs, execution budgets, or cooperative-progress enforcement, the resulting termination path MUST be treated as abnormal process termination and MUST NOT imply message replay.

A runtime claiming `mantle.progress.v1` MUST provide a documented non-progress containment mechanism for generated safe Strata code. The mechanism MAY use preemption, reduction counting, watchdog budgets, compiler-inserted safepoints, cooperative polling, or equivalent techniques.

When the runtime terminates a process for non-progress under `mantle.progress.v1`:

- the termination MUST be treated as abnormal process failure;
- the interrupted message MUST NOT be replayed automatically; and
- the supervising context MUST be able to distinguish this outcome from normal stop where the runtime can observe the distinction.

### 13.5 Normal stop

If `step` returns `ProcResult::Stop(reason)`:

- the current message is consumed;
- the process terminates normally; and
- subsequent sends fail as specified in Section 9.

### 13.6 Runtime-detected failure

If the runtime detects unrecoverable process-local failure distinct from language panic, it MUST surface that failure as abnormal termination for supervision and send-failure purposes.

Runtime-detected failure includes, at minimum:

- illegal capability use that cannot be represented as a checked source-level denial;
- corruption of process-local runtime state;
- resource exhaustion after an operation has crossed an acceptance point but before it can complete safely;
- fatal driver or port-stub violation that invalidates the process activation; and
- backend trap equivalent to fatal process failure.

### 13.7 Capability violation

A normal authority denial at an effect boundary SHOULD be returned as a source-visible checked failure when the API has such a failure path.

A capability violation that indicates a runtime invariant breach, forged handle, unsafe bypass, revoked lease used after revocation is observed, or attempted authority widening MUST fail closed. The runtime MAY terminate the offending process abnormally and notify supervision.

The runtime MUST NOT silently widen authority to keep execution going.

### 13.8 Resource exhaustion

Resource exhaustion MUST be handled at the relevant operation boundary.

If exhaustion occurs before acceptance of a fallible ownership transfer, ownership MUST return through the error path when the API requires ownership return.

If exhaustion occurs after acceptance and safe recovery is impossible, the runtime MUST fail the affected process, supervision scope, or runtime instance according to documented fail-closed behavior. It MUST NOT silently drop accepted messages or fabricate success.

### 13.9 Failure event ordering

Failure notifications to supervisors are not ordinary user mailbox messages unless a concrete implementation explicitly models them that way while preserving supervision semantics.

For one child process, failure events observed by its supervisor MUST respect causal order: a later restart decision MUST NOT be reported as having occurred before the child failure that caused it.

Normal messages already accepted by a failed process are not replayed merely because a failure event is delivered.

### 13.10 Shutdown

Orderly runtime shutdown SHOULD attempt supervisor-consistent process shutdown.

If faithful orderly shutdown is impossible, the runtime MAY fail closed rather than fabricate successful completion.

Shutdown MAY close mailboxes and ports. Such closure MUST use the failure semantics defined for those boundaries and MUST NOT imply sender ownership return for already accepted messages.

### 13.11 No automatic domain-level compensation

Mantle MUST NOT synthesize application-level compensating behavior for partially completed work. That belongs to explicit program design.

### 13.12 Distributed failure surfaces

Mantle MUST generate Strata-equivalent typed failures for distributed operations.

For remote send, the runtime MUST map observable runtime conditions to `RemoteSendError<M>` variants, including:

- node unreachable;
- node partitioned;
- node stopped;
- remote process stopped;
- remote process crashed;
- mailbox closed;
- mailbox full;
- protocol mismatch;
- authority denied;
- timeout before receiver-side acceptance; and
- archive, typehash, transport, or crypto-policy failure mapped to the closest permitted variant.

For remote spawn, the runtime MUST map observable runtime conditions to `RemoteSpawnError<A>` variants, including:

- node unreachable;
- node partitioned;
- no suitable node;
- authority denied;
- remote exhausted;
- backend or repository unavailable;
- protocol mismatch;
- archive, artifact, transport, or crypto-policy failure mapped to the closest permitted variant.

Mantle MUST generate `PartitionDetected`, `ReconcileError`, and `CrossClusterError<T>` values where Strata operations require those named failure surfaces.

### 13.13 Partition observation and committed operations

A partition event MUST NOT retroactively change the outcome of an operation that crossed its relevant acceptance point before the partition was observed.

Therefore:

- a remote message accepted by the receiver mailbox remains accepted;
- a remote spawn accepted by the target runtime remains accepted;
- a completed capability delegation remains completed;
- a committed revocation remains revoked; and
- a completed repository admission remains completed for the admitted artifact identity.

Partition healing may trigger reconciliation, revocation propagation, membership synchronization, repository cache refresh, or supervisor action. It MUST NOT imply automatic message replay or state rollback.

### 13.14 Cross-cluster failure surfaces

When `strata.dist.federation.v1` is claimed, cross-cluster operations MUST surface failures through `CrossClusterError<T>` or a narrower Strata-equivalent error preserving the same information:

- partition detection;
- source cluster not admitted;
- destination cluster not admitted;
- cross-cluster authority denied;
- crypto-policy mismatch;
- archive compatibility failure;
- protocol mismatch;
- timeout; and
- reconciliation failure.

---

<a name="mantle-v0-12-0-14-capability-kernel-and-authority-lifecycle"></a>
## 14. Capability kernel and authority lifecycle

### 14.1 No ambient authority

Mantle MUST enforce Strata’s rule that external authority enters only through:

- explicit capability parameters;
- explicit component imports;
- explicit delegation;
- explicit lease issuance when `revocation` is enabled;
- explicit supervisor-owned lexical child declarations; or
- compiler-proven lowerings semantically equivalent to explicit authority.

No hidden runtime singleton, environment leak, implicit process inheritance rule, driver shortcut, debug hook, or host integration may bypass this.

### 14.2 Capability representation and integrity

A capability is an opaque runtime-managed authority handle associated with a descriptor-level type known to the compiler.

The runtime MAY represent capabilities as:

- table indices;
- sealed handles;
- kernel object references;
- sandbox tokens;
- capability descriptors plus backend object references; or
- equivalent opaque forms.

User code MUST NOT inspect raw capability payloads in safe code.

A runtime MUST NOT accept a capability handle as valid unless the handle was produced by the runtime or by a trusted runtime component and remains:

- live;
- type-correct;
- generation-correct;
- authority-correct for the requested operation; and
- valid under the active revocation or policy state.

### 14.3 Capability validation obligations

Capability validation MUST occur at every runtime authority boundary unless the compiler/runtime pair proves that validation has already occurred and that no intervening operation could invalidate the handle.

A runtime MAY implement validation using:

- sealed handles;
- generation-indexed tables;
- type tags;
- cryptographic authentication;
- object references protected by memory safety; or
- equivalent mechanisms.

A stale, forged, corrupted, revoked, type-confused, or authority-widened handle MUST fail closed.

#### 14.3.1 Permitted validation elision

A runtime MAY elide repeated validation for a given handle only within a single contiguous region of execution in which all of the following hold:

- the region begins at a point where validation has just succeeded for that handle;
- no intervening operation crosses a runtime authority boundary that could invalidate the handle;
- no intervening operation includes a scheduler suspension point, message send or receive, blocking operation, driver call, port-stub dispatch, capability transfer, lease transfer, or any operation through which runtime state observable by other execution contexts could change; and
- the `revocation` profile is not active for the handle's capability kind, OR the runtime can prove that no `revoke_commit` event for the handle's underlying lease state can be observed by the runtime between the validation and the elided use.

Validation elision MUST NOT extend across:

- message dequeue boundaries;
- scheduler yield points or safepoints;
- driver reentry points or completion callbacks;
- port-stub dispatch boundaries;
- `send`, `send_blocking`, `delegate`, or spawn acceptance points;
- effect commit points; or
- any operation through which a `revoke_commit` event could become observable.

#### 14.3.2 Revocation interaction

For lease-mediated authority under the `revocation` profile, the default posture is that every use site revalidates. A runtime claiming elision for lease-mediated use MUST document the coherence model that justifies the elision and MUST support the revocation-race conformance scenarios in Section 21.3.1 under that model.

A runtime MUST NOT elide lease-mediated validation across any operation that could be a revocation-visibility point under its documented coherence model.

### 14.4 Process-scoped authority state

Mantle MUST maintain capability possession per process, per lexical runtime scope, or by another mechanism that is semantically equivalent to explicit process-scoped authority tracking.

At minimum, the runtime MUST know enough to validate whether an effect request is authorized at the point the effect boundary is crossed.

A process MUST NOT gain authority solely because another process in the same address space, scheduler worker, supervisor tree, or component instance possesses that authority.

### 14.5 Built-in capability kinds

Mantle MUST support the Strata built-in capability kinds relevant to runtime effects:

- `FsRead<Roots>`
- `FsWrite<Roots>`
- `NetDial<Hosts, Ports>`
- `NetListen<Addrs, Ports>`
- `EnvRead<Names>`
- `ArgsRead<Indexes>`
- `StdioRead<Streams>`
- `StdioWrite<Streams>`
- `ClockRead<Class, Precision>`
- `RngRead<Class>`
- `Spawn<Targets>`

When `ifc` is enabled, Mantle MUST also support the runtime enforcement surface for:

- `Declassify<FromConf, ToConf>`
- `Endorse<FromInt, ToInt>`

When `revocation` is enabled, Mantle MUST support the runtime mediation surface for lease-mediated use and revoker-triggered invalidation.

### 14.6 Capability operations

Mantle MUST preserve the semantic meaning of the authority operations defined by Strata:

- attenuation;
- derivation;
- delegation;
- borrowing;
- lease issuance when `revocation` is enabled; and
- revocation when `revocation` is enabled.

### 14.7 Attenuation

Attenuation consumes a broader capability and produces a narrower one.

The runtime MAY rely on compiler proof for descriptor narrowing, but if runtime checks remain necessary, they MUST fail closed on mismatch.

### 14.8 Derivation

`derive` produces a narrower capability while retaining the broader source.

Mantle MUST permit derivation only for capability kinds marked `Derivable` by Strata or by user-defined capability declarations.

### 14.9 Delegation

Delegation transfers a capability across a scope or process boundary.

Delegation is a fallible move-taking operation and therefore MUST obey commit-or-return semantics.

If delegation to a target process fails before acceptance, the original capability MUST be returned in the error path.

If delegation succeeds, the receiving scope or process owns the delegated authority according to the capability’s type and transfer rules.

### 14.10 Borrowing capabilities

Capability borrowing does not create a new runtime authority object by itself.

The runtime MUST preserve the distinction between borrowing an existing handle and deriving a new narrowed one.

A borrowed capability MUST NOT outlive the borrow lifetime established by Strata’s ownership and borrowing semantics.

### 14.11 Transferability and duplication

A capability MAY be transferable only where Strata’s type rules and capability declaration permit transfer.

A runtime MUST NOT duplicate linear or affine authority merely because the underlying handle representation is copyable at the machine level.

If a capability kind is shareable, the runtime MUST preserve the semantics of shared authority, including revocation coherence where applicable.

### 14.12 Spawn authority

Spawn capability is authority-bearing and MUST be enforced as such.

Possession of unrelated capabilities MUST NOT imply permission to spawn.

### 14.13 Authority summaries and runtime metadata

Mantle implementations SHOULD expose enough runtime metadata for toolchains and observability layers to correlate runtime capability denials with the authority summaries generated by the compiler.

The runtime itself need not reconstruct the full compiler authority summary, but it MUST preserve enough identity at effect boundaries to explain denials and executions.

### 14.14 Distributed capability kinds

Mantle MUST support the runtime validation surface for the Strata distributed capability kinds:

- `ClusterMember<C>`;
- `ClusterAdmin<C>`;
- `MemberIssuance<C>`;
- `CrossCluster<From, To>`;
- `NodeSpawn<Placement>`;
- `RepositoryAuthority<C>`.

For each distributed capability, the runtime MUST validate at use site:

- handle integrity;
- type identity;
- generation or epoch freshness;
- descriptor scope;
- validity window;
- revocation state;
- cluster root trust;
- node public-key binding where applicable;
- membership view compatibility;
- attenuation boundaries; and
- active policy admission.

### 14.15 Cross-node capability delegation

Cross-node capability delegation is a fallible ownership transfer.

The runtime MUST serialize only the capability token or transfer representation authorized by Strata and policy. It MUST NOT serialize arbitrary runtime table pointers, process-local handle internals, borrow references, or mutable state.

A cross-node delegation succeeds only when the receiving runtime has accepted and validated the delegated capability token. Before acceptance, every failure path MUST return ownership of the capability to the sender where Strata requires ownership return. After acceptance, ownership has transferred according to the capability’s type and transfer rules.

### 14.16 Node-local borrowing

Capability borrowing is node-local. A borrowed capability MUST NOT cross a node boundary, repository boundary, archive boundary, remote-spawn boundary, or cross-cluster boundary.

If remote code requires authority, that authority MUST be transferred, delegated, attenuated, derived, issued, or represented by a capability token whose type and policy permit that operation.

---

<a name="mantle-v0-12-0-15-optional-security-profile-runtime-obligations"></a>
## 15. Optional security-profile runtime obligations

### 15.1 IFC runtime obligations

Strata’s core IFC profile is primarily a compile-time flow discipline. Mantle therefore MUST preserve, but is not generally required to dynamically re-enforce, the following runtime-visible facts:

- labeled values remain distinguishable according to the backend representation chosen by the compiler;
- component-boundary IFC labels and adapter identities remain accurate where components interoperate;
- declassification and endorsement operations occur only through explicit runtime-capable paths corresponding to their required capabilities; and
- audit and authority manifests can identify such operations faithfully.

Mantle is not required to label all operational sinks dynamically, because Strata does not claim that.

### 15.2 `ct` runtime obligations

For code compiled as `@constant_time(checked)`, the runtime MUST NOT introduce hidden execution paths that invalidate the assumptions of the checked subset more than the chosen backend model already permits.

In practical terms:

- no runtime-inserted hidden effects are permitted inside such call paths except those already part of the verified backend contract;
- no debugging or profiling feature may silently rewrite a checked path into one with visible forbidden effects while still claiming checked constant-time conformance; and
- scheduler, timer, driver, and instrumentation behavior MUST NOT be reported as checked-constant-time preserving unless the backend model accounts for them.

### 15.3 Revocation runtime obligations

When the `revocation` profile is enabled, Mantle MUST implement runtime-mediated leases and revokers.

Revocation MUST be coherent enough that, after the runtime has observed a lease as revoked at a use site, every later use of that same revoked lease state fails deterministically.

### 15.4 Lease semantics

A `Lease<T>` is a runtime-managed wrapper around future use of `T`.

The runtime MUST check revocation state on every lease-mediated use at the point where the underlying authority would otherwise be exercised.

Checking only at lease transfer time is not sufficient.

### 15.5 Revocation effect

Once revoked:

- future uses of the lease MUST fail with `RevokedError` or the equivalent source-visible error form;
- already-completed operations remain completed;
- operations already accepted and irreversibly committed before revocation are not undone; and
- operations that have not crossed the relevant acceptance or effect-commit point MUST observe revocation and fail.

### 15.6 Revocation race semantics

A revocation race occurs when a lease-mediated operation and revocation of the same lease are concurrent.

Mantle resolves this race by the operation’s commit point:

- if the operation crosses its defined acceptance or effect-commit point before revocation is observed for that lease, the operation MAY complete according to normal semantics;
- if revocation is observed before the operation crosses that point, the operation MUST fail with the source-visible revocation error;
- after revocation is observed, later uses MUST fail deterministically; and
- the runtime MUST NOT produce an outcome where a single lease use both succeeds and fails.

The implementation MAY be eventually consistent across threads, processes, or runtime shards, but eventual consistency is not permission for permanent stale authority. The coherence model MUST be documented.

### 15.7 Revoker semantics

`Revoker<T>` is affine and never `Copy`.

If the implementation supports remote or cross-process revocation, it MAY permit `Revoker<T>: Send` as allowed by Strata. If not, it MUST reject such transport at the type/runtime contract boundary.

### 15.8 Shared leases

A runtime MAY support `Lease<T>: Share` only when:

- `T: Share`; and
- the runtime’s lease implementation truly preserves coherent shared-lease revocation semantics.

If those conditions are not met, the runtime MUST NOT claim shared-lease support.

### 15.9 Coherence documentation

A runtime claiming `revocation` MUST document:

- whether revocation is local-only or cross-process/cross-worker coherent;
- the commit point used for each lease-mediated operation class;
- the visibility model by which later uses observe revocation; and
- any profile-specific limitations, provided those limitations do not contradict this specification.

### 15.10 Cluster-propagating revocation

When Strata enables `RevocationMode::ClusterPropagating`, Mantle MUST realize cluster propagation as specified in Section 27.

The local revocation rules in this section continue to apply. Cluster propagation extends visibility and acknowledgement tracking; it does not make revocation retroactive and does not permit stale authority after a runtime has observed revocation.

### 15.11 Upgrade-profile runtime obligations

When `strata.upgrade.v1` is claimed, Mantle MUST support upgrade only at admitted safe points:

- message boundary;
- explicit quiescence point;
- supervisor restart boundary; or
- component boundary swap.

Before activating upgraded code, the runtime MUST validate:

- artifact signatures;
- repository admission;
- active build and admission policy;
- `ifacehash` compatibility;
- `typehash` compatibility;
- protocol manifest compatibility;
- capability-summary preservation or narrowing;
- archive format version;
- state schema version;
- migration coverage;
- migration effect admission;
- runtime feature-declaration compatibility;
- transport-profile compatibility for distributed processes; and
- supervisor orchestration plan.

Mantle MUST NOT perform implicit state casts, live stack rewriting, unchecked ABI-based upgrade, hidden retries that duplicate visible effects, or message replay as an upgrade recovery mechanism.

Upgrade failure MUST be contained. If module admission fails, the old code remains active. If migration fails before the activation point, the old process state remains live unless the supervisor policy explicitly chose restart. If migration fails after an activation point admitted by policy, the runtime MUST surface a typed upgrade failure and invoke the supervisor strategy rather than silently rolling back source-visible effects.

### 15.12 Federated-distribution runtime obligations

When `strata.dist.federation.v1` is claimed, Mantle MUST support the runtime obligations in Section 28 for cross-cluster spawn, cross-cluster supervision, cross-cluster reconciliation, cross-cluster remote ports, and federation-aware protocol negotiation.

A runtime MUST NOT expose cross-cluster operation merely because two clusters can establish a transport channel. `Cap<CrossCluster<From, To>>` and policy admission are required.

### 15.13 Attested constant-time runtime obligations

When `strata.ct.attested.v1` is claimed, Mantle MUST preserve the attestation chain required by the active backend model and MUST surface enough runtime metadata for policy to determine whether the attested constant-time boundary remains intact.

Debugging, tracing, profiling, instrumentation, FFI, driver callbacks, or scheduling modes MUST NOT silently invalidate an attested constant-time claim.

---

<a name="mantle-v0-12-0-16-effect-kernel-and-drivers"></a>
## 16. Effect kernel and drivers

### 16.1 Effect boundary rule

Every external effect in Mantle MUST cross an effect boundary at which authority is validated and dispatch occurs.

No external effect path may bypass this rule except through `unsafe` or foreign-code paths whose trust and policy semantics are handled exactly as Strata permits.

### 16.2 Exact effect coverage

Mantle MUST support runtime realization of the Strata exact effects relevant to execution:

- `mut`
- `alloc`
- `spawn`
- `send`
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

`mut` is primarily a language/backend effect rather than an external-driver effect, but Mantle MUST preserve its source-visible semantics. `dist` is realized by the distributed runtime subsystems. `crypto` is realized by cryptographic drivers, signing, verification, key-establishment, archive-integrity, and transport-authentication paths.

#### 16.2.1 Allocation effect realization

`alloc` represents a request for runtime-managed dynamic storage or runtime-managed resource-table capacity whose availability, accounting, failure behavior, safepoint interaction, destruction behavior, or resource-limit interaction is visible at the Strata execution boundary.

Mantle MUST preserve the Strata distinction between fixed-frame or stack-local storage and runtime-managed allocation. Stack allocation, static allocation, and compiler-proven fixed-frame storage do not require Mantle mediation as `alloc`.

When generated code or runtime services request heap-backed storage, region or arena growth, mailbox-buffer growth, process records, timer handles, port buffers, archive buffers, capability-table entries, transport-session buffers, repository-cache entries, or other runtime-managed storage, the runtime MUST account for the operation under the allocation-resource model selected for the runtime feature declaration.

Allocation failure MUST NOT produce undefined behavior. The runtime MUST surface allocation failure through one of the Strata-visible outcomes admitted by the API and compilation context: a checked result, a typed resource-exhaustion failure, abnormal process termination with supervisor-visible cause, or fail-closed runtime shutdown when no narrower safe outcome exists.

Allocation safepoints MUST be preserved where the compiler and runtime rely on allocation as a scheduling or progress boundary. An implementation MAY batch, specialize, pool, or preallocate storage only when the resulting behavior is equivalent with respect to source-visible effects, destruction, resource failure, progress, and observability required by this specification.

### 16.3 Driver model

A conforming runtime SHOULD structure effectful external operations through explicit drivers or equivalent service boundaries.

Drivers MAY be:

- in-process modules;
- isolated helper processes;
- syscall wrappers;
- sandbox RPC stubs; or
- capability-aware host adapters.

Regardless of form, the semantics at the effect boundary MUST be identical.

Effect drivers MUST NOT acquire ambient authority merely by being drivers. They operate under the authority explicitly granted to the effect request, the driver’s configured host authority, and the runtime-policy binding between those.

### 16.4 Filesystem driver

For `fs` effects, the runtime MUST validate path authority against the relevant `FsRead` or `FsWrite` descriptor semantics before performing the operation or before invoking a trusted backend path that is already constrained accordingly.

Mantle does not infer Strata determinism classes. However, for filesystem operations exposed through Mantle-controlled APIs, standard-library bindings, generated stubs, or conformance fixtures, the runtime interface MUST preserve enough classification information for the Strata toolchain to distinguish the `fs` exact effect from the `fs_observation` determinism source.

Each filesystem operation exposed to safe Strata MUST be classifiable as one of:

- `write_only_commit` — the operation commits caller-supplied state and does not expose pre-existing filesystem state or filesystem-state-dependent failure classification;
- `state_observing` — the operation observes pre-existing filesystem state without committing caller-supplied filesystem state;
- `state_observing_commit` — the operation both observes pre-existing filesystem state and may commit caller-supplied filesystem state.

An operation is state-observing if it can return, branch on, record, or otherwise make language-visible any of the following:

- file or directory contents;
- metadata, including size, timestamps, permissions, ownership, link count, device identity, file kind, or equivalent host metadata;
- directory entries or enumeration order;
- path existence or non-existence;
- symlink, junction, alias, mount, or path-resolution state;
- filesystem permission state;
- filesystem capacity, quota, mount, device, or availability state;
- a failure classification whose selected variant depends on pre-existing filesystem state.

A Mantle filesystem driver MUST NOT hide filesystem-state-dependent results behind a deterministic-looking API. If an operation can expose pre-existing filesystem state, the operation MUST be representable to the Strata toolchain as requiring `fs_observation`.

A pure write-only operation MAY remain classified as `write_only_commit` only if its source-visible success or failure variants do not distinguish pre-existing filesystem contents, metadata, path existence, permission state, mount state, device state, capacity state, or other pre-existing filesystem facts. If the operation exposes such distinctions, it MUST be classified as `state_observing_commit` even when its primary purpose is writing.

The runtime MUST expose this classification through its standard-library binding metadata, compiler/runtime interface, feature declaration, conformance corpus, or an equivalent toolchain-visible mechanism. An implementation that cannot expose this distinction MUST conservatively classify affected filesystem operations as state-observing.

### 16.5 Network driver

For `net` effects, the runtime MUST validate host or address and port authority against `NetDial` or `NetListen` descriptors.

### 16.6 Environment and arguments drivers

For `env` and `args` effects, the runtime MUST validate requested names or indexes against `EnvRead` and `ArgsRead` capabilities.

### 16.7 Stdio drivers

For `stdio_read` and `stdio_write`, the runtime MUST validate stream authority against `StdioRead` and `StdioWrite` capabilities.

### 16.8 Clock and RNG drivers

For `clock` and `rng`, the runtime MUST validate the requested class and precision or randomness class against `ClockRead` and `RngRead` capabilities.

### 16.8.1 Cryptographic driver

For `crypto` effects, the runtime MUST validate that the requested operation is admitted by the active cryptographic policy, uses runtime-supported primitive identifiers, binds the intended payload, transcript, typehash, capability evidence, or node identity as required by the calling surface, and reports rejection through a typed or diagnostic path rather than silently substituting a weaker algorithm.

Cryptographic randomness that contributes to language-visible results remains a Strata determinism source as `crypto_rng`; Mantle MUST NOT present cryptographic-randomness-dependent APIs as deterministic.

### 16.8.2 Distributed effect realization

For `dist` effects, the runtime MUST validate the relevant cluster membership, node identity, placement, remote-spawn, repository, partition, cross-cluster, or distributed-supervision authority before admitting the operation. Network reachability alone is not distributed authority.

### 16.9 FFI boundary

For `ffi`, Mantle MUST preserve Strata’s requirement that foreign interactions remain explicit trusted boundaries.

The runtime MUST NOT relabel arbitrary foreign access as ordinary safe effects.

### 16.10 Denial behavior

On ordinary authority denial, the effect request MUST fail in a source-visible checked manner appropriate to the called API.

The runtime MUST NOT silently widen access, silently substitute different authority, silently retry with stronger authority, or crash merely to avoid surfacing denial unless fail-closed shutdown is the only sound option.

If the attempted effect indicates a forged handle, corrupted capability state, unsafe bypass, or other runtime invariant violation, the runtime MAY terminate the offending process abnormally and notify its supervisor.

### 16.11 Reentrancy and callback discipline

Effect drivers and host callbacks MUST NOT reenter a process in a way that violates single-message stepping.

If a driver completion needs to resume process execution, it MUST do so through scheduler-mediated continuation, mailbox delivery, or an equivalent mechanism that preserves process-local sequentiality.

### 16.12 Progress-profile interaction

For runtimes claiming `mantle.progress.v1`, blocking driver calls, host callbacks, FFI calls, and long-running port operations MUST NOT monopolize scheduler workers responsible for ordinary process execution.

If long-running native work cannot be made preemptible, it MUST execute on an isolated blocking executor or equivalent helper substrate.

### 16.13 Distributed network-driver obligations

The `net` effect driver and transport subsystem are distinct but interacting surfaces.

For ordinary user network effects, the runtime validates `NetDial` and `NetListen` authority as defined above. For Mantle node-to-node transport, the runtime validates cluster membership, node identity, transport profile, crypto policy, and capability authority under Sections 22, 25, and 14.

Transport I/O MUST be isolated so that slow or blocked node-to-node communication does not monopolize ordinary scheduler workers. Backpressure from transport, repository fetch, membership sync, heartbeat, revocation propagation, or federation MUST surface as typed runtime failure, blocking under declared `~ [block]`, or explicit backpressure diagnostics. It MUST NOT become silent message loss.

---

<a name="mantle-v0-12-0-17-ports-protocol-stubs-and-component-boundaries"></a>
## 17. Ports, protocol stubs, and component boundaries

### 17.1 Port opacity

`Port<Proto>` remains opaque in the core language.

Mantle MUST NOT expose raw untyped port messaging to safe user code.

### 17.2 Mandatory stub profile for interoperability

A runtime claiming component-port interoperability MUST implement the runtime side of:

```text
strata.port.stub.v1
```

### 17.3 Stub responsibilities

The runtime and generated stubs together MUST:

- generate typed client and server boundary shims;
- preserve the declared protocol-regime semantics;
- route messages across the component boundary;
- preserve reply-channel binding semantics where applicable;
- preserve authority and effect-boundary checks at component edges;
- handle backpressure by documented blocking or rejection behavior;
- contain external boundary failures rather than corrupting process state; and
- record or expose the selected `stub_profile` and `stub_ifacehash` for manifests.

### 17.3.1 Port connection and message authority

If a Strata protocol manifest declares connection, endpoint, server, client, send, receive, dispatch, reply, or message-specific capability requirements for a port, Mantle and the generated stubs together MUST reject connection establishment, endpoint acquisition, message acceptance, protected message dispatch, protected reply dispatch, or protected message send unless corresponding runtime capability evidence is present, valid, unexpired, unrevoked, policy-admitted, and within the declared descriptor.

Transport reachability, node authentication, archive validation, typehash compatibility, successful handshake, or possession of a `Port`, `RemotePort`, or connected endpoint handle is not sufficient authority when the port declares capability requirements.

Port authority validation MUST occur no later than the first boundary at which the protected operation could become visible to the peer, enqueue a protected message, dispatch protected server code, or consume protected reply-channel state. A runtime MAY validate earlier and cache positive validation only while the underlying capability evidence remains valid and unrevoked.

When a port authority check fails, the runtime MUST surface a port-authority denial or typed boundary failure. It MUST NOT silently downgrade the protocol, silently remove the authority requirement, retry under stronger ambient authority, or route the message through an unchecked boundary.

Port-authority denial diagnostics MUST distinguish at least the following policy-permitted classes when the runtime can observe them: missing capability, descriptor mismatch, expired capability, revoked capability, forged capability, stale capability, policy denial, unsupported requirement kind, and undecidable descriptor comparison.

### 17.4 `strict` protocols

For `strict` protocols, the runtime is not required to maintain fully dynamic handle-level session state in the core language. However, when generated stubs or optional monitors do track protocol progress, they MUST enforce the declared automaton faithfully.

### 17.5 `family` protocols

For `family`, the runtime MUST preserve the generated compile-time parameterization semantics. It is not required to implement full multiparty projection beyond what Strata requires.

For remote `family` ports, Mantle MUST use the family endpoint entries, family parameter bindings, endpoint role or index metadata, endpoint-to-process binding metadata, declared ordering guarantee, declared delivery guarantee, partition behavior, stub profile, and stub `ifacehash` emitted by the Strata protocol manifest when determining remote endpoint compatibility.

A runtime MUST reject a remote `family` endpoint whose manifest identity, parameter binding, endpoint role or index, endpoint count, process binding when required, stub identity, ordering guarantee, delivery guarantee, partition behavior, or authority requirement is incompatible with the admitted protocol manifest.

### 17.6 `open` protocols

For `open`, Mantle MUST at least preserve membership and signature-correct routing semantics established by the compiler and generated stubs.

Debug builds MAY include runtime monitors for additional invariants.

### 17.7 `unchecked` ports

For `unchecked`, the runtime MAY omit protocol validation beyond type compatibility as Strata allows, but the boundary MUST remain explicitly marked as unchecked in manifests and policy-visible metadata.

Unchecked status does not permit memory unsafety, authority bypass, mailbox typing bypass, or silent data corruption.

### 17.8 Exported-boundary rule

Mantle MUST assume that every imported or exported message-driven boundary has already declared one of the required protocol regimes. The runtime MUST NOT invent an implicit fifth regime.

### 17.9 Port backpressure

A port boundary MAY be synchronous, asynchronous, queue-backed, transport-backed, or stub-backed.

When a port cannot accept additional traffic, it MUST do one of the following:

- block the caller through a source-visible or runtime-documented blocking path;
- reject the operation with a source-visible or boundary-visible failure; or
- fail closed if neither blocking nor rejection can preserve safety.

A port MUST NOT silently drop protocol traffic that has been reported as accepted.

### 17.10 Port acceptance and ordering

Where a port implementation internally uses Mantle mailboxes or queued boundary events, a boundary event reported as accepted MUST satisfy the same commit, no-silent-drop, no-rollback, and destruction semantics as local message acceptance.

A runtime MAY document weaker cross-endpoint ordering than local same-sender FIFO only if that weaker ordering is already permitted by the declared protocol regime and generated stubs. It MUST NOT invent hidden reorderings that violate source-visible protocol guarantees.

### 17.11 External failure containment

Failures at external boundaries MUST be contained to the affected operation, port, process, supervision scope, component, or runtime according to documented policy.

External failure MUST NOT create type confusion, forged authority, invalid process state, or mailbox corruption.

### 17.12 Remote ports and cross-node protocol boundaries

A remote port is not a local mailbox alias. It is a protocol boundary that crosses transport, archive validation, authority validation, and partition observation.

Mantle MUST preserve the selected protocol regime across remote ports:

- `strict` remote ports MUST reject messages that do not match the exact protocol manifest and `typehash` expectations;
- `family` remote ports MUST admit only declared compatible family members according to the manifest fields described in Section 17.5;
- `open` remote ports MUST still validate envelope, archive, typehash, and policy constraints; and
- `unchecked` remote ports remain explicit trust boundaries and MUST be identified in diagnostics and manifests.

Port-boundary ordering may be weaker than local mailbox ordering unless a protocol explicitly imposes stronger sequencing. The runtime MUST document the ordering provided by each remote port stub.

---

<a name="mantle-v0-12-0-18-memory-model-visibility-zero-copy-and-destruction-semantics"></a>
## 18. Memory model, visibility, zero-copy, and destruction semantics

### 18.1 No tracing-GC requirement

Mantle does not require tracing garbage collection.

### 18.2 Implementation freedom

A runtime MAY use, internally:

- ownership lowering;
- regions;
- arenas;
- reference counting;
- stack allocation;
- custom allocators;
- move elision;
- zero-copy transfer; or
- hybrids of the above.

### 18.3 Preservation obligation

Whatever memory strategy is used, the runtime/backend pair MUST preserve:

- drop order;
- deterministic release points observable at the Strata boundary;
- resource destruction semantics;
- capability lifetime semantics;
- message-transfer ownership semantics; and
- type-visible behavior.

### 18.4 Runtime event model

Mantle defines the following abstract runtime events for semantic reasoning:

- `step_local(p, n)` — process-local execution events within one `init` or `step` activation;
- `materialize(msg)` — completion of message materialization for transfer;
- `accept_send(sender, receiver, msg)` — acceptance of a message transfer;
- `observe_receive(receiver, msg)` — the receiver’s observation of an accepted message as current input to `step`;
- `accept_spawn(parent, child, args)` — acceptance of a child init bundle and child creation;
- `child_runnable(child)` — the point at which the child may first be scheduled;
- `accept_delegate(sender, receiver, cap)` — acceptance of delegated capability transfer;
- `authorize(effect)` — capability validation for a specific effect attempt;
- `effect_commit(effect)` — irreversible completion of that effect attempt;
- `effect_deny(effect)` — checked denial of that effect attempt;
- `timer_ready(timer)` — timer readiness recorded by the runtime;
- `driver_reply_accept(reply)` — acceptance of a driver or port completion event into a process-visible queue or continuation;
- `revoke_commit(lease)` — revocation state committed for a lease;
- `revoked_use_fail(lease)` — a lease-mediated use failing because revocation was observed; and
- `destroy(value)` — destruction of a value at its source-visible lifetime end.

The runtime need not represent these events explicitly, but its observable behavior MUST be explainable as if such events exist.

### 18.5 Happens-before relation

Mantle defines a semantic happens-before relation as the transitive closure of the following edges:

1. process-local program order within one `init` or `step` activation;
2. `materialize(msg)` happens-before `accept_send(sender, receiver, msg)` for that message;
3. `accept_send(sender, receiver, msg)` happens-before `observe_receive(receiver, msg)` for that message;
4. `accept_spawn(parent, child, args)` happens-before `child_runnable(child)`;
5. `accept_delegate(sender, receiver, cap)` happens-before the receiver’s first authorized use of that delegated capability;
6. `authorize(effect)` happens-before either `effect_commit(effect)` or `effect_deny(effect)` for that same effect attempt;
7. `timer_ready(timer)` happens-before acceptance of any wake event or continuation triggered by that timer;
8. `driver_reply_accept(reply)` happens-before the receiving process observes that reply or continuation;
9. `revoke_commit(lease)` happens-before every later observed `revoked_use_fail(lease)` for that lease state; and
10. the last source-visible use of a value happens-before `destroy(value)`.

These edges are semantic requirements. A concrete backend may implement them with memory barriers, ownership transfer, queue synchronization, single-thread execution, compiler proof, or other mechanisms, but the observable behavior MUST match the model.

### 18.6 No shared mutable state

Mantle’s process isolation means there is no shared mutable process state outside the mechanisms defined by Strata and this specification.

If an implementation physically shares memory for optimization, it MUST preserve the semantics of:

- ownership transfer;
- immutable sharing;
- copy-on-write sharing; or
- explicitly capability-mediated shared resources.

It MUST NOT expose data races, stale mutable aliasing, or partial visibility as Strata-visible behavior.

### 18.7 Resource values

`Resource` values and `Cap<K>` values are deterministically destroyed at end of lifetime unless moved earlier.

Mantle MUST ensure implementation shortcuts do not convert deterministic destruction into eventual or best-effort destruction.

### 18.8 Message-transfer lifetime

Once a message or init bundle has been accepted by the runtime, its lifetime belongs to the receiver/runtime side.

The sender-side destruction path MUST NOT also run for that same ownership instance.

If a send, blocking send, spawn, or delegation fails before acceptance, the original value returns through the error path and remains the sender’s destruction responsibility.

### 18.9 Crashes and destruction

If a process crashes, owned values already in that process and no longer live from the source perspective MUST still be cleaned up in a way consistent with Strata’s destruction semantics, subject to the usual limits of abortive process-failure models.

If the concrete backend uses abortive process teardown, it MUST still preserve any source-visible guarantees that survive such a model and MUST document which lower-level cleanup mechanisms it relies upon.

### 18.10 Zero-copy and shared-handle optimizations

Zero-copy message transfer, shared backing buffers, handle indirection, and arena transfer are permitted only when they preserve:

- message materialization before acceptance;
- sender/receiver ownership boundaries;
- the happens-before semantics in this section;
- deterministic destruction;
- capability lifetime rules; and
- revocation semantics where capability-bearing values are involved.

After message acceptance, the sender MUST NOT retain mutable access to transferred state.

Shared backing storage is permitted only when it is:

- immutable;
- copy-on-write;
- reference-counted with synchronized lifetime; or
- protected by a capability-mediated protocol that preserves Strata’s aliasing guarantees.

An optimization is non-conforming if correctness depends on friendly timing, stale visibility, or data-race luck.

### 18.11 Cross-node visibility

Cross-node communication is not shared memory.

A remote send establishes only the ordering and visibility edges required by archive construction, transport delivery, receiver-side validation, receiver-side mailbox acceptance, and process dequeue. It does not create a general memory-visibility relation between nodes.

Causality primitives, including interval tree clocks, vector clocks, and version vectors, mediate distributed event ordering. They do not imply local shared-memory visibility and do not create additional source-level ordering beyond the semantics Strata and this specification define.

### 18.12 Archive-transfer lifetime

For archived remote messages, remote init bundles, module artifacts, and capability tokens:

- the sender retains ownership until the relevant remote acceptance point;
- untrusted bytes are not typed values before validation;
- validation failure returns ownership where Strata requires ownership return;
- typed access is permitted only after successful archive validation; and
- zero-copy archive access MUST NOT expose mutable shared state or allow lifetime extension beyond the validated archive scope.

---

<a name="mantle-v0-12-0-19-runtime-services-required-by-strata"></a>
## 19. Runtime services required by Strata

Mantle normatively realizes the runtime-facing obligations of Strata.

A conforming runtime MUST provide:

- process scheduling;
- mailbox management;
- supervision machinery;
- timers when the selected backend/runtime exposes timer services used by the standard library or generated code;
- capability dispatch;
- effect dispatch;
- resource-accounting behavior sufficient to preserve deterministic failure modes;
- optional revocation service when the profile is enabled;
- optional debug protocol monitors;
- cross-node transport when remote operations are used;
- code-distribution admission when remote spawn or upgrade requires artifact retrieval;
- cluster membership validation for distributed operations;
- heartbeat and partition detection for cluster-distributed operation;
- causality metadata for distributed supervision, revocation propagation, and membership changes;
- revocation propagation when `RevocationMode::ClusterPropagating` is used;
- repository-authority validation when signed-on-demand code distribution is used;
- cross-cluster federation support when `strata.dist.federation.v1` is claimed; and
- archive and wire-format validation for all typed distributed ingress.

The runtime MUST NOT alter source-visible semantics.

### 19.1 Time and timers

If timers are provided as part of the runtime or standard library on a given backend, their behavior MUST remain within Strata’s `clock`, `block`, and scheduler-nondeterminism model and MUST NOT introduce ambient authority.

A timer facility MUST use a monotonic time source for relative scheduling unless the API explicitly requests wall-clock behavior through an authorized `ClockRead` capability.

Timer readiness is best-effort unless the targeted API specifies stronger behavior. A timer becoming ready does not force immediate execution; it makes the associated event eligible under the scheduler model.

Timers MUST NOT violate:

- same-sender FIFO ordering;
- process-local single-message stepping;
- capability checks; or
- accepted-message ownership semantics.

Distributed timers used for partition stance, heartbeat deadlines, repository retries, revocation propagation, or reconciliation timeouts MUST use the same authority and nondeterminism discipline. Wall-clock hints in heartbeat payloads are diagnostic and MUST NOT become authority or ordering sources.

### 19.2 Policy interaction

Trust policy, build policy, provenance, publication, attestation, crypto policy, repository policy, cluster policy, transport policy, and federation policy artifacts are primarily toolchain, build, admission, or deployment concerns, not source semantics.

However, when those policies configure runtime admission, runtime authority, runtime driver enablement, transport admission, repository admission, membership admission, protocol-monitor behavior, profile activation, or feature availability, Mantle MUST apply them without changing semantic hashes or source meaning.

### 19.3 Fail-closed rule

If a requested runtime feature is required by the compiled program or active policy set and is unavailable, the runtime or loader MUST fail closed rather than silently run with weakened guarantees.

Fail-closed behavior MAY reject program load, reject component admission, reject cluster admission, reject repository admission, reject remote spawn, reject remote send before acceptance, terminate the affected process, terminate the supervision scope, fence a partitioned node, or terminate the runtime instance, depending on where faithful execution becomes impossible.

### 19.4 Resource-limit semantics

A conforming runtime MUST define resource-limit behavior for at least:

- process count or process allocation;
- mailbox allocation and bounded-mailbox capacity;
- runtime memory allocation;
- capability-table entries;
- driver handles;
- timer handles;
- port buffers;
- scheduler-worker or queue resources;
- transport sessions;
- transport streams;
- repository cache storage;
- repository fetch concurrency;
- membership records;
- heartbeat piggyback payload;
- partition-state records;
- causality metadata;
- revocation-propagation queues;
- archive-validation work buffers; and
- cross-cluster federation state.

When such a resource is exhausted, the runtime MUST either fail the operation at a defined boundary with the appropriate source-visible error or fail closed at the smallest runtime scope where faithful execution can no longer be preserved.

Resource exhaustion MUST NOT be disguised as a successful accepted transfer.

---

<a name="mantle-v0-12-0-20-observability-diagnostics-and-runtime-feature-declaration"></a>
## 20. Observability, diagnostics, and runtime feature declaration

### 20.1 Goal

Mantle observability exists to expose runtime truth clearly enough to debug correctness, progress, authority, distribution, and operational failures.

### 20.2 Minimum required observability

A conforming runtime MUST expose, directly or through a standard observability interface, enough information to obtain:

- process counts;
- per-process identity and lifecycle state;
- mailbox sizes or equivalent queue-depth metrics;
- send rejection counts by failure class;
- remote-send rejection counts by failure class;
- blocking-send wait and failure diagnostics where available;
- local-spawn and remote-spawn success, failure, target-acceptance, and child-start diagnostics classified by `spawn_kind`;
- crash counts and restart counts;
- supervisor intensity-limit trips;
- supervisor escalation events;
- distributed-supervision partition stance events;
- structural-spawn and ad-hoc-spawn counts derived from spawn-kind observations;
- reconciliation invocations, decisions, failures, timeouts, and committed actions;
- capability denial events or counters;
- distributed capability validation failures;
- membership issuance, renewal, attenuation, revocation, expiry, and rejection events;
- revocation events when the profile is enabled;
- revocation propagation state when cluster propagation is enabled;
- non-progress terminations or progress-budget overruns when `mantle.progress.v1` is claimed;
- resource-exhaustion and allocation-failure events;
- timer scheduling and firing diagnostics where timers are exposed;
- scheduler activity metrics sufficient to diagnose starvation, queue buildup, or worker monopolization;
- port rejection, closure, backpressure, and port-authority denial diagnostics when component-port interoperability is claimed;
- remote `family` endpoint compatibility rejection diagnostics when family protocols cross node boundaries;
- cluster membership changes and version-vector state;
- heartbeat statistics and peer liveness state;
- partition events and suspected partition identifiers;
- transport health, handshake failures, fallback attempts, session resumption, and teardown reasons;
- repository fetch events, cache hits, cache misses, signature failures, and admission denials;
- archive validation successes and failures by class;
- wire-format version rejection;
- message-observation and replay-capture events for accepted, dequeued, remote, port, driver, and external event messages when replay evidence is requested;
- ITC retirement proposals, commits, and evidence availability;
- cross-cluster authority use and denial when federation is claimed; and
- profile identifiers and concrete profile parameters in use.

Spawn observation events MUST include the following fields when the event is Strata-visible:

- `event_kind` — `spawn_requested`, `spawn_accepted`, `spawn_rejected`, `child_started`, `child_init_failed`, or `child_abnormal_exit`;
- `spawn_kind` — one of the canonical spawn-kind values defined in Section 11.6;
- `source_process_id` or equivalent source identity;
- `target_process_type` or process artifact identity;
- `target_process_id` when allocation or remote acceptance succeeds;
- `supervisor_process_id` when a supervisor owns the spawn;
- `locality` — `local`, `remote`, `distributed`, or `upgrade`;
- `required_cap_kind` when a first-class capability is required;
- `authority_result` — `accepted`, `denied`, `compiler_proven`, or `not_required`;
- `placement_repr` or placement artifact hash for remote and distributed spawns; and
- `failure_class` when the event records rejection or failure.

The runtime is not required to know source spans, plan hashes, or semantic artifact hashes, but it MUST preserve enough classification to let Strata tooling correlate runtime spawn events with authority-manifest spawn sites when those artifacts are supplied by the toolchain or harness.

### 20.2.1 Component-composition observability

When a runtime is launched from or otherwise bound to a `strata.component_composition` artifact, runtime events MAY include the composition identifier, deployment identifier, and component instance identifier when policy permits. These identifiers are observability correlation fields only. Their presence does not make Mantle the verifier of component-composition admission.

If composition identifiers are emitted, they MUST be stable for the execution epoch and MUST NOT be fabricated from runtime-local guesses when no composition artifact was supplied.

### 20.2.2 Message observation and replay capture

Mantle does not decide Strata determinism classes, but it owns the runtime observation boundary needed to capture message-driven nondeterminism. When a runtime, toolchain, harness, or policy requests replay evidence for Strata's `external_message` source, the runtime MUST expose a message-observation stream or equivalent canonical capture artifact sufficient to identify the received message payloads that entered the replay boundary.

A message-observation event SHOULD include, when policy permits:

- event kind, such as `message_accepted`, `message_dequeued`, `remote_message_accepted`, `port_message_accepted`, `driver_message_accepted`, or `external_event_message_accepted`;
- receiving process, port, or driver identity;
- sending process, node, port, driver, or external source identity when known;
- message type identity, archive `typehash`, or envelope identity;
- payload hash or policy-redacted payload reference;
- mailbox sequence or dequeue sequence when available;
- transport connection epoch for remote messages;
- scheduler-order correlation identifier when the event participates in an ordering capture;
- redaction class; and
- runtime feature declaration hash.

Payload capture and order capture are separate. Capturing `external_message` payloads does not by itself capture scheduler order, readiness races, timeout selection, or partition observation. Capturing scheduler order does not by itself capture payload contents. A replay-capture claim MUST state which of these dimensions are captured, simulated, fixed, redacted, or out of scope.

A runtime MAY redact message payloads, but a redacted capture MUST preserve payload hashes or policy-approved equivalence classes whenever the capture is used as reproducibility evidence. If policy forbids retaining payload hashes, the result MUST be marked incomplete for replay of `external_message`.

### 20.3 Stability of meaning

Metric names and APIs MAY vary across implementations, but their semantic meaning MUST be documented and stable enough for operational interpretation.

If a metric is used as conformance evidence, the implementation MUST document its collection point and the runtime event it represents.

### 20.4 Crash diagnostics

When a process crashes, the runtime SHOULD emit diagnostics including, where available:

- `ProcessId`;
- process type identity;
- supervisor identity;
- failure classification;
- currently handled message type identity if known;
- capability or resource context if relevant and policy-permitted;
- node identity for remote or distributed-supervision failures;
- causality stamp for distributed-supervision events; and
- restart decision if any.

### 20.5 Capability denials

Capability denials SHOULD identify:

- the process attempting the effect;
- the effect class;
- the authority kind sought;
- the cluster, node, repository, or cross-cluster scope if relevant; and
- the reason for denial, such as missing capability, narrowing mismatch, revoked lease, expired membership, forged handle, stale handle, invalid signature, crypto-policy denial, partition fencing, or policy denial.

The runtime MUST NOT expose more sensitive detail than policy permits, but it SHOULD provide enough detail to debug authorization failures.

### 20.6 Runtime feature declaration

A runtime feature declaration SHOULD be machine-readable and versioned.

A declaration MUST include, at minimum when applicable:

- declaration schema version;
- supported Mantle version;
- supported Strata version;
- claimed optional Strata profiles;
- claimed Mantle runtime profiles;
- heartbeat profile and parameters;
- partition profile and parameters;
- repository authority profile and parameters;
- transport profile and parameters;
- scheduler reduction window;
- non-progress containment class;
- mailbox logical-capacity model;
- wire-format version;
- distributed ITC-retirement support and evidence-retention duration;
- cross-cluster support;
- validity-window defaults;
- supported transport features;
- supported repository features;
- supported archive validation features;
- supported causality primitives;
- supported Strata exact-effect vocabulary relevant to runtime realization;
- supported Strata determinism source vocabulary;
- filesystem-observation classification model when filesystem operations are exposed;
- message-observation and replay-capture model when message-driven replay evidence is exposed;
- allocation-resource model;
- port-authority enforcement model when component-port interoperability is claimed;
- family-protocol manifest compatibility model when remote family protocols are supported;
- component-composition observability support;
- spawn-kind observability support;
- supported conformance-corpus version;
- backend identity;
- implementation-defined extensions; and
- measured performance-envelope identifier when runtime performance claims are published.

The declaration schema version for this specification is:

```text
mantle.feature_declaration.v5
```

### 20.6.1 Declaration schema version

The declaration MUST include:

```text
declaration_schema_version: "mantle.feature_declaration.v5"
```

The declaration MUST be self-describing enough that a parser can distinguish unsupported schemas from unsupported runtime features. A declaration whose `declaration_schema_version` is not exactly `"mantle.feature_declaration.v5"` is outside this specification and MUST NOT be used as conformance evidence for this runtime contract.

### 20.6.2 Non-progress containment class

The declaration MUST include one of:

```text
non_progress_containment: "none"
non_progress_containment: "detection_only"
non_progress_containment: "bounded_preemption"
non_progress_containment: "mantle.progress.v1"
```

If the value is `"none"`, the runtime MUST NOT claim non-progress containment for generated safe Strata code.

### 20.6.3 Mailbox logical-capacity model

The declaration MUST include:

```text
mailbox.logical_capacity_model: "message_count"
```

A runtime MAY expose additional physical capacity metrics, but `bounded(N)` conformance is interpreted as message-count capacity.

### 20.6.3.1 Effect, determinism, allocation, port-authority, and family-protocol fields

For runtimes targeting Strata v0.16.0, the declaration MUST include:

```text
strata.exact_effects_supported: [Text]
strata.determinism_sources_supported: [Text]
```

`strata.exact_effects_supported` MUST include every Strata exact effect whose runtime realization is provided by the runtime, standard library, compiler/runtime interface, or conformance harness. For a full Strata v0.16.0 runtime, this array MUST include `alloc`, `dist`, and `crypto` in addition to the other runtime-facing exact effects.

`strata.determinism_sources_supported` MUST include every Strata determinism source label for which the runtime, standard library, compiler/runtime interface, or conformance harness provides runtime-facing classification or observation support. For a full Strata v0.16.0 runtime, this array MUST include `fs_observation` and `external_message`.

If the runtime exposes filesystem operations to safe Strata, the declaration MUST include:

```text
fs_observation.classification_model: "mantle.fs_observation.v1"
fs_observation.state_dependent_failure_classes_declared: Bool
```

`fs_observation.classification_model` MUST be `"mantle.fs_observation.v1"` for the classification rules in Section 16.4.

`fs_observation.state_dependent_failure_classes_declared` MUST be `true` only when the filesystem driver and bindings distinguish failure variants whose selected variant can depend on pre-existing filesystem state. If this field is `false`, the toolchain MUST conservatively treat affected filesystem operations as requiring `fs_observation`.

If the runtime exposes process mailboxes, remote messages, port messages, driver messages, or external event messages to Strata execution, the declaration MUST include:

```text
message_observation.capture_model: "mantle.message_observation.v1"
message_observation.payload_capture_supported: Bool
message_observation.order_capture_supported: Bool
message_observation.redaction_supported: Bool
```

`message_observation.capture_model` MUST be `"mantle.message_observation.v1"` for the message-observation and replay-capture rules in Section 20.2.2. `payload_capture_supported` describes whether the runtime can expose message payload hashes or policy-redacted payload references for `external_message` capture. `order_capture_supported` describes whether the runtime can correlate message observations with scheduler-order capture. `redaction_supported` describes whether the runtime can emit policy-redacted capture artifacts while preserving the replay-evidence boundary.

The declaration MUST include an allocation-resource model:

```text
allocation.model: Text
allocation.failure_modes_declared: Bool
allocation.safepoint_on_allocation: Bool
```

`allocation.model` is implementation-defined but MUST be stable for the declaration. `allocation.failure_modes_declared` MUST be `true` only when allocation failure classes are documented and observable according to this specification. `allocation.safepoint_on_allocation` MUST match the runtime's actual scheduling behavior.

When component-port interoperability is claimed, the declaration MUST include:

```text
port_authority.enforcement_model: "mantle.port_authority.v1"
port_authority.denial_classes_declared: Bool
```

When remote `family` protocols are supported, the declaration MUST include:

```text
family_protocol.compatibility_model: "mantle.family_manifest.v1"
```

For composition observability, the declaration MUST include:

```text
component_composition.observability_supported: Bool
```

For spawn observability, the declaration MUST include:

```text
spawn_observability.kind_supported: Bool
spawn_observability.authority_result_supported: Bool
spawn_observability.placement_supported: Bool
```

A runtime MUST NOT claim support for `fs_observation`, `external_message` message observation, `alloc`, `port_authority`, remote `family` compatibility, component-composition observability, or spawn-kind observability unless it satisfies the corresponding obligations and conformance fixtures in this specification.

### 20.6.4 Distributed profile fields

The declaration MUST include the following fields for distributed runtimes:

```text
heartbeat.profile: Text
heartbeat.parameters: Map
partition.profile: Text
partition.parameters: Map
repo_auth.profile: Text
repo_auth.parameters: Map
transport.profile: Text
transport.parameters: Map
```

The default values are:

```text
heartbeat.profile = "mantle.heartbeat.swim.v1"
partition.profile = "mantle.partition.per_pair.v1"
repo_auth.profile = "mantle.repo_auth.threshold.v1"
transport.profile = "mantle.transport.strict.v1"
```

### 20.6.5 Runtime characteristic fields

The declaration MUST include:

```text
scheduler.reduction_window: U32
wire_format.version: Text
distributed.itc_retirement.enabled: Bool
distributed.itc_retirement.evidence_retention_ms: U64
distributed.cross_cluster.supported: Bool
performance.envelope_id: Text?
performance.claims_published: Bool
```

`scheduler.reduction_window` defaults to `2000`.

`distributed.itc_retirement.evidence_retention_ms` MUST be present when `distributed.itc_retirement.enabled` is `true`.

### 20.6.6 Validity-window default fields

The declaration MUST include:

```text
validity_window.defaults.member_none_max_ms: U64
validity_window.defaults.member_heartbeat_formula: Text
validity_window.defaults.member_active_renewal_ms: U64
validity_window.defaults.issuance_default_ms: U64
validity_window.defaults.cross_cluster_default_ms: U64
validity_window.defaults.repository_authority_default_ms: U64
```

The values MUST match the defaults defined in Section 25.4 unless deployment policy explicitly overrides them. Overrides MUST be visible in the declaration.

### 20.6.7 Representative declaration

```yaml
declaration_schema_version: mantle.feature_declaration.v5
mantle_version: "0.11.0"
strata_version: "0.15.0"
optional_strata_profiles:
  - revocation
  - strata.port.stub.v1
mantle_profiles:
  - mantle.progress.v1
heartbeat:
  profile: mantle.heartbeat.swim.v1
  parameters:
    T_ms: 1000
    K: 3
    direct_timeout_ms: 500
    indirect_timeout_ms: 500
    suspicion_mult: 5
    fanout: 3
partition:
  profile: mantle.partition.per_pair.v1
  parameters: {}
repo_auth:
  profile: mantle.repo_auth.threshold.v1
  parameters:
    threshold: 3
    participants: 5
transport:
  profile: mantle.transport.strict.v1
  parameters:
    default: QUIC
    fallback: TCP_TLS13_MTLS
    zero_rtt: false
    session_ticket_lifetime_ms: 86400000
    fallback_budget_ms: 5000
scheduler:
  reduction_window: 2000
non_progress_containment: mantle.progress.v1
mailbox:
  logical_capacity_model: message_count
strata:
  exact_effects_supported:
    - mut
    - alloc
    - spawn
    - send
    - fs
    - net
    - dist
    - crypto
    - env
    - args
    - stdio_read
    - stdio_write
    - clock
    - rng
    - ffi
  determinism_sources_supported:
    - clock
    - rng
    - env
    - args
    - stdio_read
    - fs_observation
    - net_observation
    - dist_observation
    - crypto_rng
    - ffi
    - scheduler
    - external_message
    - unknown
fs_observation:
  classification_model: mantle.fs_observation.v1
  state_dependent_failure_classes_declared: true
message_observation:
  capture_model: mantle.message_observation.v1
  payload_capture_supported: true
  order_capture_supported: true
  redaction_supported: true
allocation:
  model: mantle.alloc.resource_accounting.v1
  failure_modes_declared: true
  safepoint_on_allocation: true
port_authority:
  enforcement_model: mantle.port_authority.v1
  denial_classes_declared: true
family_protocol:
  compatibility_model: mantle.family_manifest.v1
component_composition:
  observability_supported: true
spawn_observability:
  kind_supported: true
  authority_result_supported: true
  placement_supported: true
wire_format:
  version: mantle.archive.v1
distributed:
  itc_retirement:
    enabled: true
    evidence_retention_ms: 3600000
  cross_cluster:
    supported: false
performance:
  claims_published: false
  envelope_id: null
validity_window:
  defaults:
    member_none_max_ms: 900000
    member_heartbeat_formula: "max(30min, 4*t)"
    member_active_renewal_ms: 86400000
    issuance_default_ms: 28800000
    cross_cluster_default_ms: 3600000
    repository_authority_default_ms: 604800000
```

### 20.7 Performance envelope

A runtime that publishes throughput, latency, process-count, mailbox, transport, upgrade, archive-validation, cryptographic, or recovery-performance claims MUST retain or publish a measured performance envelope.

A performance envelope MUST identify:

- runtime feature declaration;
- backend identity and version;
- target operating system and architecture;
- CPU class and relevant hardware features;
- scheduler strategy and reduction window;
- worker count and blocking-driver configuration;
- process-count range;
- mailbox policy and capacity;
- message size distribution;
- transport profile and fallback settings;
- crypto policy;
- archive-validation mode;
- repository/cache mode when code distribution is measured;
- supervision strategy when recovery is measured;
- warm-up procedure;
- measurement duration;
- percentile calculation method;
- failure-injection method when failure behavior is measured; and
- known limitations.

The envelope is not a language guarantee. It is the evidence boundary for operational claims. A runtime MUST NOT imply that a measurement under one feature declaration applies to a materially different declaration.

### 20.8 Conformance reporting

A conforming runtime MUST report the feature declaration used for conformance testing.

If the implementation supports multiple configurations, conformance applies to a specific declaration. A runtime MUST NOT use conformance results from one declaration to imply conformance for another materially different declaration.

---

<a name="mantle-v0-12-0-21-conformance-and-test-corpus"></a>
## 21. Conformance and test corpus

### 21.1 Required corpus structure

A Mantle implementation targeting Strata MUST ship and pass a conformance corpus containing:

- deterministic fixtures for core local semantics;
- deterministic fixtures for distributed semantics;
- adversarial fixtures for failure and race behavior;
- randomized or property-based stress tests for scheduler, transport, race, and visibility behavior where applicable; and
- profile-specific fixtures for any claimed optional profile or interoperability surface;
- cryptographic vectors for admitted and denied algorithms;
- transport downgrade, transcript-binding, identity-binding, capability-binding, resumption, and 0-RTT policy fixtures;
- reproducible-build and clean-versus-incremental artifact verification fixtures;
- hot-upgrade module-admission, migration, failure-containment, and supervisor-orchestration fixtures;
- reconciliation fixtures for every distributed-supervision decision;
- observability schema fixtures for required events, including message-observation and replay-capture events; and
- performance-envelope fixtures for any published runtime-performance claim.

Where this prose and a conformance corpus disagree, the prose governs and the corpus MUST be fixed.

### 21.2 Required deterministic fixtures

The conformance corpus MUST cover at least:

- same-sender FIFO delivery;
- cross-sender nondeterministic interleaving;
- message materialization-before-acceptance;
- accepted-message at-most-once delivery;
- no-silent-drop behavior for accepted local messages;
- bounded-mailbox rejection using message-count capacity semantics;
- `SendError` variant preservation where causes are runtime-observable;
- `send_blocking` receiver-death behavior proving blocked senders unblock with failure;
- timed or cancellable blocking-send behavior where such extensions are implemented;
- spawn commit-or-return behavior;
- child-init-panic-after-success behavior proving successful spawn is not retroactively rewritten as failure;
- dequeued-message-no-replay after panic;
- restart-new-`ProcessId` behavior;
- supervision start-order and stop-order behavior;
- restart-intensity enforcement;
- restart-throttling application;
- capability attenuation, derivation, borrowing, and delegation;
- authority-denial behavior for every built-in effect family;
- allocation-resource fixtures covering heap allocation, region or arena growth, mailbox-buffer growth, archive-buffer allocation, capability-table entry allocation, allocation failure, allocation safepoints, migration-time allocation, and resource-exhaustion diagnostics;
- filesystem-operation classification fixtures distinguishing `write_only_commit`, `state_observing`, and `state_observing_commit`, including read, stat, list, existence, symlink or alias resolution, permission-state, mount-state, capacity-state, and state-dependent failure-classification cases;
- message-observation fixtures distinguishing payload capture, scheduler-order capture, redacted payload capture, remote-message capture, port-message capture, driver-message capture, and incomplete `external_message` replay evidence;
- forged, stale, corrupted, or type-confused capability-handle fail-closed behavior where such cases can be induced by the test harness;
- revocation future-use-only behavior when `revocation` is claimed;
- effect-driver reentrancy behavior proving single-message stepping is preserved;
- port-stub interoperability behavior when `strata.port.stub.v1` is claimed;
- port-authority enforcement fixtures covering missing, mismatched, expired, revoked, forged, stale, policy-denied, and undecidable capabilities for connection and message authority requirements;
- remote `family` protocol manifest compatibility fixtures covering endpoint identity, parameter binding, role or index, endpoint count, process binding, stub identity, ordering guarantee, delivery guarantee, partition behavior, and authority requirement rejection;
- timer monotonic scheduling behavior where timers are exposed;
- resource-exhaustion behavior for process, mailbox, memory, capability-table, driver-handle, timer-handle, port-buffer, transport-session, repository-cache, heartbeat-payload, archive-validation, revocation-propagation, and cross-cluster limits as applicable;
- destruction-order behavior sufficient to show preservation of source-visible lifetime semantics;
- happens-before behavior sufficient to show send-to-receive visibility and capability-use authorization ordering;
- cross-node send commit-or-return for each `RemoteSendError` variant;
- cross-node spawn commit-or-return for each `RemoteSpawnError` variant;
- remote capability delegation commit-or-return;
- archive validation success and rejection for every malformed archive class;
- `typehash` mismatch rejection at wire boundary;
- version-vector merge fixtures for membership changes;
- vector-clock merge fixtures for revocation propagation;
- ITC fork/join fixtures, including causal ordering preservation;
- ITC retirement proposal and commit fixtures;
- reconciliation handler invocation for every `ReconcileDecision` variant;
- cross-cluster authority verification accept and reject where federation is claimed; and
- transport handshake success and failure under `mantle.transport.strict.v1`;
- transcript-binding mismatch rejection;
- downgrade-attempt rejection;
- node-identity binding failure;
- capability-binding failure;
- resumed-session policy validation; and
- 0-RTT rejection under the strict profile.

### 21.3 Required adversarial scenarios

The conformance corpus MUST include adversarial scenarios for at least:

- revocation race;
- supervisor crash cascade;
- mailbox overflow;
- blocking send and receiver death;
- scheduler fairness and progress;
- zero-copy visibility race;
- partition race between operation acceptance and partition observation;
- revocation propagation race between use at one node and revocation observation at another;
- cross-cluster capability forging attempts where federation is claimed;
- archive with invalid `typehash`, invalid alignment, invalid framing, invalid payload length, invalid trailer, and invalid integrity field;
- heartbeat suppression attack under each claimed heartbeat profile;
- repository unavailability during on-demand fetch;
- reconciliation handler panic;
- reconciliation handler timeout;
- concurrent membership issuance from two issuers;
- transport session reset during in-flight remote send;
- transport authentication failure;
- message-observation redaction that removes payload evidence required for replay;
- mismatch between external-message payload capture and scheduler-order capture;
- capability delegation interrupted before receiver acceptance;
- dynamic spawn outside lexical supervisor authority without the required spawn capability;
- structural supervisor child incorrectly reported as ad-hoc dynamic spawn;
- remote distributed-supervisor child missing placement or authority classification; and
- partition heal with conflicting distributed-supervision events.

### 21.3.1 Revocation race

The corpus MUST demonstrate that concurrent revocation and lease use produce one coherent outcome per operation and that later uses observe revocation.

For cluster-propagating revocation, the corpus MUST additionally demonstrate that `acknowledged_by`, `outstanding`, `unreachable`, and `wait_until_propagated` reflect vector-clock propagation state.

### 21.3.2 Supervisor crash cascade

The corpus MUST demonstrate that child failure, supervisor failure during failure handling, restart intensity, and escalation produce the required lifecycle observations without message replay.

For distributed supervisors, the corpus MUST additionally demonstrate ITC stamping of all runtime-visible distributed-supervision events.

### 21.3.3 Mailbox overflow

The corpus MUST demonstrate that `bounded(N)` means logical queued-message count, not byte size, segment count, transport-buffer size, or allocation pressure.

Remote mailbox overflow MUST surface as `RemoteSendError::Full(M)` or an equivalent Strata-preserving failure before receiver-side acceptance.

### 21.3.4 Blocking send and receiver death

The corpus MUST demonstrate that a sender blocked on `send_blocking` unblocks with failure when the receiver terminates or mailbox closure makes success impossible.

### 21.3.5 Scheduler fairness and progress

The corpus MUST include at least one stress case proving that continuously enabled runnable processes are eventually scheduled under the runtime’s declared scheduler model.

For `mantle.progress.v1`, the corpus MUST include progress-budget or preemption tests using the declared reduction window.

### 21.3.6 Zero-copy visibility race

The corpus MUST demonstrate that zero-copy transfer does not expose shared mutable state, stale mutable aliases, or use-after-free behavior.

### 21.4 Profile-specific conformance

A runtime claiming a profile MUST provide profile-specific fixtures.

For each heartbeat profile claimed:

- false-positive fixture;
- true-positive fixture;
- suspect-event fixture;
- failed-event fixture;
- recovered-event fixture; and
- declared-parameter fixture.

For each partition profile claimed:

- per-pair fixture for `mantle.partition.per_pair.v1`;
- gossip convergence fixture for `mantle.partition.gossip.v1`;
- minority-fencing fixture for `mantle.partition.quorum.v1`; and
- distributed-supervision partition-stance fixture.

For each repository-authority profile claimed:

- signing ceremony fixture;
- module-signature verification fixture;
- rotation fixture; and
- revocation fixture.

For each transport profile claimed:

- handshake fixture;
- fallback fixture;
- session-resumption fixture;
- plaintext rejection fixture;
- server-authenticated-only TLS rejection fixture; and
- 0-RTT rejection fixture for `mantle.transport.strict.v1`;
- transcript-binding fixture;
- downgrade-prevention fixture;
- node-identity-binding fixture;
- capability-binding fixture;
- session-resumption revalidation fixture; and
- key-update fixture.

For `strata.dist.federation.v1`, the corpus MUST include cross-cluster authority, transport, archive, partition, reconciliation, and policy-denial fixtures.

### 21.5 Conformance evidence for non-exhaustive properties

Some runtime properties cannot be exhaustively proven by a finite corpus. For those properties, a conforming runtime MUST provide evidence sufficient for review, including:

- feature declaration;
- backend architecture description;
- scheduler and reduction-window description;
- capability-handle integrity model;
- revocation coherence model;
- transport security model;
- repository trust model;
- archive-validation model;
- heartbeat and partition profile parameterization;
- failure-injection results;
- fuzzing or property-test results where applicable; and
- a statement of known limitations; and
- measured performance envelopes for any published performance claims.

---


<a name="mantle-v0-12-0-22-cross-node-transport"></a>
## 22. Cross-node transport

### 22.1 Requirements

Node-to-node transport MUST be mutually authenticated and encrypted.

A conforming runtime MUST NOT use:

- plaintext node-to-node transport;
- server-authenticated-only TLS for node-to-node transport;
- unauthenticated UDP for node-to-node protocol traffic;
- opportunistic encryption that permits silent downgrade to unauthenticated transport; or
- transport identity that is not bound to admitted `NodeId` and cluster membership state.

Cross-node transport MUST verify:

- source `NodeId`;
- destination `NodeId`;
- cluster membership capability;
- node public key binding;
- cluster root trust;
- active crypto policy;
- transport profile;
- certificate, credential, or membership validity window;
- revocation state;
- transport-session freshness; and
- downgrade-prevention state.

Node identity verification uses ML-DSA public keys bound to `NodeId`. Key establishment uses `ML-KEM-768` or `Hybrid<X25519, ML-KEM-768>` where the active crypto policy admits hybrid transition. Signatures use ML-DSA where a signature is required by the transport or artifact path. Content hashes use SHA-384 or SHA-512. Bulk encryption MUST be admitted by the active crypto policy.

Transport possession is not authority. A successful transport handshake proves a mutually authenticated channel under the active profile. Each authority-bearing operation still requires capability validation at the use site.

### 22.2 `mantle.transport.strict.v1`

`mantle.transport.strict.v1` is the normative default transport profile.

It requires:

- QUIC as the default node-to-node transport;
- TCP with TLS 1.3 only as fallback;
- mTLS or Mantle-equivalent mutual node authentication for both QUIC and TCP fallback;
- post-quantum or policy-admitted hybrid key establishment;
- transcript binding across handshake, node identity, cluster identity, crypto policy, selected transport profile, downgrade-prevention parameters, and application protocol selection;
- no 0-RTT application data;
- session resumption only through authenticated PSK resumption with fresh validation of identity, membership, revocation, crypto policy, and transport profile;
- maximum session-ticket lifetime of 24 hours unless policy sets a shorter lifetime;
- explicit key-update support for long-lived sessions;
- BBR2 congestion control where the backend transport stack supports it;
- fallback budget of 5 seconds across at most 3 attempts before declaring transport failure;
- explicit connection lifecycle events for establishment, liveness, graceful teardown, abortive teardown, fencing, and revocation; and
- liveness signals distinct from cluster heartbeat semantics.

Transport liveness is not cluster membership. A live transport session proves only that the runtime can currently communicate over that session and that transport authentication succeeded. Cluster membership and authority still require capability and membership validation.

### 22.3 Transcript binding

A strict-profile handshake transcript MUST bind at least:

- source `NodeId`;
- destination `NodeId`;
- source node public key identity;
- destination node public key identity;
- cluster identity;
- selected crypto policy;
- selected transport profile;
- key-establishment algorithm and parameter set;
- identity-signature algorithm and parameter set;
- bulk-encryption algorithm;
- application protocol identifier;
- supported archive/wire-format version;
- downgrade-prevention nonce or equivalent transcript element;
- resumption mode; and
- 0-RTT admission state.

A runtime MUST reject a session when the transcript is missing a required binding, contains a binding inconsistent with active policy, or fails verification.

### 22.4 Downgrade prevention

A strict-profile runtime MUST reject silent downgrade of:

- mutual authentication to server-authenticated-only transport;
- post-quantum or admitted hybrid key establishment to classical-only key establishment;
- ML-DSA node identity verification to a classical-only signature path;
- authenticated encryption to unauthenticated or weaker encryption;
- strict transport to a reserved or unsupported profile;
- no-0-RTT policy to an application-data 0-RTT path;
- archive or wire-format version to an unaccepted version; or
- capability-binding behavior to connection-possession-only behavior.

Downgrade attempts MUST be observable as transport-security failures.

### 22.5 Identity, membership, and capability binding

After handshake, the runtime MUST bind the session to:

- authenticated source node;
- authenticated destination node;
- cluster membership view used for admission;
- active crypto policy;
- transport profile;
- membership validity window;
- revocation observation state; and
- repository or federation scope when the session carries such traffic.

For authority-bearing operations, operation metadata MUST bind to the relevant capability check. The runtime MUST NOT treat a successful transport session, socket identity, IP address, repository reachability, certificate possession, or node identity alone as sufficient authority.

### 22.6 Resumption and 0-RTT

Session resumption MAY reduce handshake cost, but it MUST NOT skip:

- node identity validation;
- cluster membership validation;
- revocation checks;
- crypto-policy checks;
- transport-profile checks;
- transcript-binding checks; or
- capability validation for each authority-bearing operation.

`mantle.transport.strict.v1` forbids 0-RTT application data. A runtime MUST reject 0-RTT application data before interpreting it as a Strata remote send, remote spawn, repository fetch, heartbeat payload, membership update, revocation propagation, federation operation, or upgrade artifact.

### 22.7 Connection lifecycle

A transport session has at least the following states:

- resolving peer identity;
- handshaking;
- authenticated;
- draining;
- closed;
- failed; and
- revoked or fenced.

A session may carry remote sends, remote spawns, repository fetches, membership sync, heartbeat payloads, revocation propagation, and federation traffic only after it is authenticated and admitted by policy.

A runtime MUST close or fence a session when:

- node identity validation fails;
- cluster membership is revoked or expired;
- crypto policy is no longer satisfied;
- transport integrity validation fails;
- replay or downgrade is detected;
- partition profile fences the node; or
- policy requires teardown.

### 22.8 Transport feature declaration fields

A runtime claiming `mantle.transport.strict.v1` MUST declare:

```text
transport.profile
transport.parameters.default
transport.parameters.fallback
transport.parameters.zero_rtt
transport.parameters.session_ticket_lifetime_ms
transport.parameters.fallback_budget_ms
transport.parameters.max_fallback_attempts
transport.parameters.mutual_authentication
transport.parameters.key_establishment
transport.parameters.identity_signature
transport.parameters.bulk_encryption
transport.parameters.transcript_binding
transport.parameters.downgrade_prevention
transport.parameters.resumption_validation
transport.parameters.key_update
```

### 22.9 Transport failure surfaces

Transport failure before receiver-side remote-send acceptance MUST map to a `RemoteSendError<M>` variant that returns ownership of the message.

Transport failure before target-node remote-spawn acceptance MUST map to a `RemoteSpawnError<A>` variant that returns ownership of the init bundle.

Transport failure during cross-cluster operation MUST map to `CrossClusterError<T>` or a narrower Strata-equivalent error preserving authority, partition, timeout, and transfer-status information.

Transport failures MUST be distinguishable in observability even if the Strata-visible error enum maps multiple concrete conditions to one source-level variant.

### 22.10 Reserved transport profiles

The following identifiers are reserved:

```text
mantle.transport.balanced.v1
mantle.transport.tiered.v1
```

`mantle.transport.balanced.v1` is intended for profiles that admit 0-RTT only for idempotent operation classes. `mantle.transport.tiered.v1` is intended for profiles that select transport behavior by operation class. These statements are informative only. A runtime MUST NOT claim either profile under this specification.

<a name="mantle-v0-12-0-23-code-distribution-and-repository-role"></a>
## 23. Code distribution and repository role

### 23.1 Pre-shared default model

The default code-distribution model is pre-shared content-addressed code artifacts.

A remote spawn succeeds only when the target node already has the required content-addressed module artifact or can obtain it through an admitted distribution path.

The runtime MUST verify:

- module artifact hash;
- module signature where required by policy;
- artifact provenance where required by policy;
- `ifacehash` compatibility;
- `typehash` compatibility for archived init arguments and messages;
- protocol manifest compatibility;
- capability summary compatibility;
- archive-format compatibility;
- active crypto policy; and
- active build/admission policy.

### 23.2 Signed-on-demand distribution

Signed-on-demand code distribution is opt-in.

When enabled, it requires:

- content-addressed modules;
- ML-DSA module signatures or signatures admitted by active crypto policy;
- artifact provenance verification;
- archive and protocol manifest compatibility;
- repository authority verification;
- policy admission before execution; and
- fail-closed behavior on any verification failure.

A runtime MUST NOT execute unverified code, unsigned code where signature is required, code with incompatible artifacts, or code fetched from a repository lacking admitted authority.

### 23.3 Repository role architecture

A repository role is one or more nodes holding:

```strata
Cap<RepositoryAuthority<C>>
```

issued by the cluster’s admitted authority path.

Repository discovery occurs through cluster membership metadata. A node MUST NOT infer repository authority from network reachability, DNS naming, service discovery alone, or possession of a transport certificate alone.

Repository fetches use mutually authenticated QUIC streams under `mantle.transport.strict.v1`, or an admitted equivalent transport profile. Fetch requests are content-addressed GET operations by module hash.

### 23.4 Client cache policy

A Mantle runtime that fetches code artifacts SHOULD maintain a client cache.

The default client cache budget is 1 GiB unless deployment policy specifies a different value. The actual budget MUST be declared or observable.

The cache MUST support:

- content-addressed lookup;
- LRU or stronger eviction discipline;
- pinning for modules referenced by active placement policies;
- pinning for modules referenced by distributed supervisors;
- reference-counted or equivalent in-use eviction prevention;
- deduplication across identical content hashes where practical; and
- cache-hit, cache-miss, eviction, and pinning observability.

A runtime MUST NOT evict an artifact currently needed by an active process, active distributed supervisor plan, accepted upgrade plan, or in-flight validation operation.

### 23.5 Repository unavailability

If no repository node is reachable, the runtime enters cached-only mode for on-demand distribution.

In cached-only mode:

- remote spawn may proceed only for artifacts already cached and admitted;
- upgrade may proceed only for artifacts already cached and admitted;
- repository fetch attempts fail deterministically;
- remote spawn requiring an uncached artifact fails with `RemoteSpawnError::BackendUnavailable(args)` or the closest Strata-equivalent variant; and
- the runtime MUST NOT attempt to execute unverified, stale-unadmitted, or partially fetched artifacts.

### 23.6 Repository node obligations

A repository node MUST:

- hold `Cap<RepositoryAuthority<C>>`;
- advertise its repository role in membership metadata;
- serve content-addressed artifact requests for the artifact set it claims;
- document whether it holds the full cluster module set or a subset;
- authenticate clients through the transport subsystem;
- authorize clients through cluster membership and policy;
- return deterministic failure for missing or unauthorized content;
- expose observability for fetch events, signature failures, admission failures, cache state, and service health; and
- fail closed if repository authority is revoked or expires.

### 23.7 Repository and upgrade interaction

For `strata.upgrade.v1`, repository admission MUST validate migration artifacts, state schema versions, protocol compatibility, authority narrowing, and upgrade safe-point constraints before new code is activated.

A repository may supply upgrade artifacts. It does not decide upgrade admission. Admission is a runtime and policy decision made against Strata artifacts, Mantle transport state, repository signatures, and active deployment policy.

---

<a name="mantle-v0-12-0-24-cluster-membership-subsystem"></a>
## 24. Cluster membership subsystem

### 24.1 Responsibilities

The cluster membership subsystem validates and tracks:

- `Cap<ClusterMember<C>>`;
- `Cap<ClusterAdmin<C>>`;
- `Cap<MemberIssuance<C>>`;
- `Cap<RepositoryAuthority<C>>`;
- member validity windows;
- member scope;
- revocation state;
- node public-key binding;
- cluster root trust;
- membership version vectors;
- repository-role announcements;
- heartbeat eligibility;
- partition-detection scope; and
- cross-cluster admission metadata where federation is enabled.

Membership state is authority-bearing. It MUST NOT be inferred from transport reachability alone.

### 24.2 Capability lifecycle runtime obligations

Mantle MUST realize the runtime effects of Strata membership operations:

```strata
delegate_issuance
issue_member
renew_member
revoke_member
attenuate_membership
```

For each operation, the runtime MUST validate:

- issuer authority;
- target public key;
- cluster root trust chain;
- scope limits;
- validity window;
- active revocation state;
- version-vector update;
- policy admission; and
- audit and observability requirements.

Membership issuance and renewal MUST generate membership version-vector updates. Revocation MUST generate revocation state and, where cluster propagation is enabled, vector-clock propagation state.

### 24.3 Membership causality: version vectors

Membership changes are tracked with `std::causality::VersionVector`.

The version vector is keyed by member-issuance authority identity or another runtime-stable issuer identity that preserves the same semantics.

The runtime MUST ensure:

- membership changes are monotonic per issuer;
- changes are totally ordered per issuer;
- changes from different issuers are causally ordered where observations establish causality;
- merge is idempotent, commutative, and monotonic;
- stale membership state cannot overwrite newer state; and
- conflicting concurrent issuance is surfaced to policy and observability.

### 24.4 Validity-window defaults

Unless policy specifies stricter values, Mantle uses the following default validity windows:

| Capability kind and liveness policy | Default validity |
|---|---:|
| `Cap<ClusterMember<C>>` with `LivenessPolicy::None` | 15 minutes maximum |
| `Cap<ClusterMember<C>>` with `LivenessPolicy::Heartbeat { t }` | `max(30 minutes, 4 × t)` |
| `Cap<ClusterMember<C>>` with `LivenessPolicy::ActiveRenewal` | 24 hours |
| `Cap<MemberIssuance<C>>` | 8 hours |
| `Cap<CrossCluster<_, _>>` | 1 hour |
| `Cap<ClusterAdmin<C>>` | no default; explicit duration required |
| `Cap<RepositoryAuthority<C>>` | 7 days |

A policy MAY set shorter windows. A policy MAY set longer windows for `Cap<RepositoryAuthority<C>>` only when the repository authority profile, signing ceremony, and cluster policy admit that duration. The runtime MUST expose the effective defaults in the feature declaration.

### 24.5 Membership state propagation

Membership state MAY be propagated through heartbeat piggyback payloads or through a dedicated membership-sync protocol.

Under non-partitioned conditions, membership state SHOULD converge within a bounded time determined by the heartbeat profile, membership-sync interval, and transport health. The runtime MUST document its convergence target.

Membership propagation MUST be fail-closed with respect to authority. A node lacking current membership state MAY reject an operation or force revalidation; it MUST NOT silently admit authority based on unverifiable stale state.

### 24.6 Membership observability

The runtime MUST expose:

- current membership view;
- local node membership capability status;
- membership version vector;
- issuer identities;
- role announcements;
- validity-window expirations;
- renewals;
- revocations;
- rejected membership operations;
- membership-sync lag; and
- conflicts or concurrent changes requiring policy intervention.

---

<a name="mantle-v0-12-0-25-heartbeat-subsystem"></a>
## 25. Heartbeat subsystem

### 25.1 Profile architecture

Mantle defines three heartbeat profiles:

```text
mantle.heartbeat.swim.v1
mantle.heartbeat.phi_accrual.v1
mantle.heartbeat.fixed.v1
```

`mantle.heartbeat.swim.v1` is the default.

Profile selection is runtime configuration, not Strata language surface. The selected profile MUST be declared in the runtime feature declaration and MUST be consistent within a cluster membership view unless a policy-admitted profile-change protocol quiesces and restarts the affected cluster runtime scope.

### 25.2 Profile-independent obligations

All heartbeat profiles MUST produce the common events:

```text
Suspect(peer: NodeId)
Failed(peer: NodeId)
Recovered(peer: NodeId)
```

These events feed:

- cluster membership observability;
- partition detection;
- revocation propagation;
- distributed supervision;
- repository-role health;
- cross-cluster federation where enabled; and
- policy enforcement where liveness affects authority.

Heartbeats MUST be authenticated at the transport layer and bound to the sending node identity. A runtime MUST NOT accept unauthenticated heartbeat data as membership authority.

### 25.3 `mantle.heartbeat.swim.v1`

The SWIM profile uses the following default parameters:

| Parameter | Value |
|---|---:|
| Probe interval `T` | 1 second |
| Indirect probe count `K` | 3 |
| Direct timeout | 500 milliseconds |
| Indirect timeout | 500 milliseconds |
| `SuspicionMult` | 5 |
| Gossip fanout | 3 |

The suspicion timeout is:

```text
SuspicionTimeout = SuspicionMult × log(N + 1) × T
```

where `N` is the current membership-view size.

On direct timeout, the runtime probes through `K` indirect peers. Confirmed unreachability is gossiped with fanout 3.

For SWIM, `suspected_partition_id` is populated as:

```text
Sha384(canonical_encode(sorted(NodeId set of confirmed-unreachable peers)))
```

### 25.4 `mantle.heartbeat.phi_accrual.v1`

The phi-accrual profile uses:

- target heartbeat interval: 1 second;
- rolling statistical window for inter-arrival distribution;
- default phi threshold: 8;
- `Suspect` when `phi > threshold / 2`;
- `Failed` when `phi > threshold`; and
- `Recovered` when heartbeats resume and phi falls below the suspect threshold.

This profile does not populate `suspected_partition_id` by itself unless an implementation-specific partition profile supplies that value through another admitted path.

### 25.5 `mantle.heartbeat.fixed.v1`

The fixed-miss profile uses:

- fixed interval: 1 second;
- `Suspect` at `ceil(N / 2)` consecutive misses;
- `Failed` at `N = 5` consecutive misses;
- `Recovered` when an authenticated heartbeat is observed after suspect or failed state; and
- exponential backoff under congestion.

Backoff MUST NOT hide failed-peer observation indefinitely. The runtime MUST document the maximum backoff and its interaction with non-progress containment.

This profile does not populate `suspected_partition_id` by itself.

### 25.6 Heartbeat payload

A heartbeat payload contains at least:

- `NodeId`;
- monotonic heartbeat sequence;
- heartbeat profile identifier;
- membership-view digest;
- wall-clock hint for diagnostics only;
- optional membership version-vector delta;
- optional ITC retirement proposal;
- optional partition-subsystem payload;
- optional revocation-propagation payload; and
- optional repository-role health payload.

The maximum unfragmented heartbeat payload size is **16 KiB** after Mantle framing and before transport encryption.

Under payload pressure, piggyback data MUST be prioritized as follows:

1. revocation-propagation data;
2. membership version-vector delta;
3. partition-subsystem payload;
4. ITC retirement proposal;
5. repository-role health payload;
6. diagnostic wall-clock and optional implementation metadata.

If the payload budget is exceeded, the runtime MUST omit lower-priority piggyback data and expose the omission through observability. It MAY use a dedicated synchronization channel for omitted data.

### 25.7 Profile change

Live heartbeat-profile change is not supported by core Mantle.

A cluster MAY change heartbeat profile only by a policy-admitted quiescence and restart procedure or an implementation-specific safe-change protocol declared in the feature declaration. During profile change, the runtime MUST fail closed for operations whose correctness depends on a consistent heartbeat profile.

---

<a name="mantle-v0-12-0-26-partition-detection"></a>
## 26. Partition detection

### 26.1 Profile architecture

Mantle defines three partition profiles:

```text
mantle.partition.per_pair.v1
mantle.partition.gossip.v1
mantle.partition.quorum.v1
```

`mantle.partition.per_pair.v1` is the default.

The partition subsystem consumes heartbeat output and produces typed partition observations. It does not define a Strata-level total order over distributed events.

### 26.2 Profile-independent obligations

Partition detection MUST surface partition events to:

- remote send;
- remote spawn;
- distributed supervisors;
- revocation propagation;
- cluster-membership observability;
- repository fetch behavior;
- cross-cluster federation where enabled; and
- policy enforcement where partition stance matters.

The typed failure shape is:

```strata
struct PartitionDetected {
    observed_by: NodeId,
    unreachable: Set<NodeId>,
    suspected_partition_id: Option<Sha384>,
}
```

Partition events are nondeterministic observations. This specification governs observable outcomes and typed failure behavior, not one universal failure-detector algorithm.

### 26.3 `mantle.partition.per_pair.v1`

In the per-pair profile:

- each node maintains local per-peer unreachability state from the heartbeat subsystem;
- there is no cluster-wide consensus on partition state;
- `PartitionDetected.unreachable` is the local node’s per-pair view at detection time;
- `suspected_partition_id` is `None` unless the heartbeat profile supplies it; and
- SWIM-provided `suspected_partition_id` is used when present.

This profile is the default because it minimizes runtime assumptions and avoids pretending that failure detection is consensus.

### 26.4 `mantle.partition.gossip.v1`

In the gossip profile:

- per-pair state is gossiped cluster-wide;
- each node maintains an eventually consistent unreachability graph;
- `PartitionDetected.unreachable` reflects the merged view known to the observing node; and
- `suspected_partition_id` is populated from the canonical hash of the merged unreachability graph.

The runtime MUST expose convergence lag and conflicting observations.

### 26.5 `mantle.partition.quorum.v1`

In the quorum profile:

- partition observations are admitted through quorum-based partition consensus;
- minority partitions are fenced;
- fenced nodes MUST refuse distributed supervisor actions, membership issuance, repository authority actions, and cluster-propagating revocation issuance unless policy explicitly permits a narrower safe operation;
- fenced nodes MAY continue local process execution if local semantics remain faithful; and
- unfenced nodes fire partition stances and reconciliation behavior.

The quorum profile SHOULD be paired with SWIM or phi-accrual heartbeat. Pairing with fixed-miss heartbeat is permitted only when policy admits the false-positive and false-negative tradeoff.

### 26.6 Interaction with distributed supervision

Partition stance timing begins when the partition profile reports a `Failed` or partition-detected condition for the remote child’s node, not merely when a transport write fails.

On partition heal, the partition subsystem MUST notify distributed supervisors that had affected children so they can invoke reconciliation or resume waiting according to their partition stance.

### 26.7 Observability

The runtime MUST expose:

- selected partition profile;
- per-peer reachability state;
- partition events;
- suspected partition identifiers;
- unreachable sets;
- fencing state where applicable;
- partition-heal events;
- partition-observation source;
- distributed-supervision consumers notified; and
- policy decisions induced by partition state.

---

<a name="mantle-v0-12-0-27-causality-primitives-and-itc-management"></a>
## 27. Causality primitives and ITC management

### 27.1 Causality primitive assignment

Mantle uses:

- `std::causality::IntervalTreeClock` for distributed supervision events;
- `std::causality::VectorClock` for revocation propagation; and
- `std::causality::VersionVector` for cluster membership changes.

These primitives are runtime-managed. Ordinary application messages do not carry causality stamps by default.

### 27.2 ITC runtime obligations

For distributed supervision, Mantle MUST:

- fork interval tree clock state when a supervision event is generated;
- join interval tree clock state when a supervision event is observed;
- preserve causal ordering across node boundaries;
- attach ITC stamps before forwarding, persisting, reconciling, or emitting runtime-visible supervision events; and
- provide an opaque `CausalityContext` to reconciliation handlers.

ITC metadata is not a substitute for protocol-level ordering. It is an event-causality tool for distributed supervision and reconciliation.

### 27.3 ITC payload size management

Mantle uses heartbeat-piggybacked compaction with explicit liveness.

An ITC fork MAY be retired only when:

- the runtime has heartbeat-confirmed liveness information sufficient to consider the fork obsolete;
- the candidate fork has been failed, stopped, or otherwise removed from the relevant distributed-supervision tree;
- the retirement candidate is at least `3 × heartbeat profile Failed timing` old;
- the retirement proposal is visible through heartbeat piggyback or a dedicated causality-sync channel; and
- retirement is itself stamped as a causal event.

Compaction MUST NOT erase evidence needed to order still-live or still-reconcilable supervision events.

### 27.4 ITC retirement protocol

The minimal on-wire proposal is:

```strata
struct ItcRetirementProposal {
    fork_id: ForkId,
    retirement_stamp: ItcStamp,
    proposer: NodeId,
    proposal_hash: Sha384,
}
```

Evidence is retained by the proposer, keyed by `proposal_hash`, and queryable through an observability channel.

The default evidence retention window is **1 hour**. A runtime MAY retain evidence longer. Under storage pressure, it MAY evict evidence older than the configured retention window using oldest-first eviction, but it MUST expose eviction through observability.

Commit threshold is a majority of reachable cluster members proposing the same fork with compatible stamps.

On commit, the retirement stamp enters the interval tree clock on the next supervision event from the retiring node or on a dedicated retirement-commit event if no supervision event is pending.

Informative evidence shapes include:

```strata
enum RetirementEvidence {
    HeartbeatTimeout { last_seen_ms, timeout_duration_ms },
    SupervisorTerminated { supervisor, termination_cause },
    PartitionObserved { partition_id },
}
```

### 27.5 Vector clock for revocation propagation

Cluster-propagating revocation uses `std::causality::VectorClock`.

The vector clock is keyed by `NodeId`.

The runtime MUST:

- increment the local node counter when it issues a cluster-propagating revocation;
- merge clocks when observing revocation state from another node;
- preserve concurrent revocations without loss;
- associate vector-clock state with `RevocationToken`;
- expose propagation state through `acknowledged_by`, `outstanding`, and `unreachable`; and
- propagate revocation state through heartbeat piggyback or a dedicated propagation channel.

### 27.6 Version vector for membership

Cluster membership uses `std::causality::VersionVector`.

The version vector is keyed by issuer identity. It MUST be monotonic per issuer and merge monotonically on membership observation.

Membership version-vector state MUST be included in membership observability and MAY be piggybacked on heartbeat payloads.

### 27.7 Causality across profile boundaries

Heartbeat and partition profile selections do not change causality primitive semantics.

All heartbeat and partition profiles MUST supply observations sufficient for distributed supervision, revocation, and membership subsystems to maintain their required causality metadata.

---

<a name="mantle-v0-12-0-28-distributed-supervision"></a>
## 28. Distributed supervision

### 28.1 Distributed supervisor instance

A distributed supervisor manages local children, remote children, or both. It is still a supervisor: it owns lifecycle policy and failure observation for its declared children.

For every remote child, the runtime MUST maintain:

- process type identity;
- placement policy;
- current resolved node, if any;
- current `RemotePid<P>`, if accepted;
- required process artifact identity;
- partition stance;
- restart mode;
- restart intensity state;
- causality state;
- reconciliation handler identity where configured;
- node-spawn authority requirement; and
- membership and policy constraints.

### 28.2 Remote child lifecycle

Remote child lifecycle proceeds through:

1. placement resolution;
2. node and membership validation;
3. capability validation;
4. transport establishment;
5. artifact availability and admission validation;
6. init-bundle archive validation;
7. remote-spawn dispatch;
8. target-node acceptance;
9. remote child initialization;
10. steady-state observation;
11. failure, partition, stop, or restart; and
12. reconciliation where applicable.

Each transition MUST either commit at a defined acceptance point or fail with ownership return where Strata requires ownership return.

### 28.3 Partition stance realization

Partition stance fires when the partition profile reports the remote child’s node as failed, partitioned, or fenced according to that profile.

`WaitIndefinitely` holds the child in partition-wait.

`FailAfter(d)` treats the child as failed if the partition condition remains after `d`.

`FailAfterWithReconcile(d, handler)` treats the child as failed after `d` and invokes reconciliation on heal or when conflicting causality observations are available.

The runtime MUST expose stance timers and decisions through observability.

### 28.4 Reconciliation handler invocation

A reconciliation handler receives:

- the relevant remote process references or state handles authorized by Strata;
- an opaque `CausalityContext`;
- any explicit capabilities in its signature; and
- no ambient authority.

The default reconciliation timeout is **30 seconds**. The default memory budget is **64 MiB** of handler-local working memory unless the backend uses a stricter declared budget. These defaults MAY be overridden by policy and MUST be observable.

Handler panic produces `ReconcileError::HandlerPanic`.

Handler timeout produces `ReconcileError::Timeout`.

Resource exhaustion produces `ReconcileError::StateUnavailable`, `ReconcileError::AuthorityDenied`, or another Strata-equivalent error preserving the cause.

### 28.5 `RemotePid<P>` lifecycle

A `RemotePid<P>` is created on remote-spawn acceptance.

It remains valid only while:

- the remote node identity matches;
- the remote execution epoch matches;
- the remote process identity matches;
- the process type identity matches;
- the remote process remains live or in a state whose reference is still meaningful to the operation;
- membership and authority remain valid; and
- the transport/partition state permits the requested operation.

Staleness is checked at use. A stale remote reference MUST fail closed with the appropriate typed error.

### 28.6 Cross-node capability flow for supervision

A distributed supervisor requires:

```strata
Cap<NodeSpawn<Placement>>
```

and valid cluster membership authority to spawn or restart remote children.

Remote restart across nodes requires authority for the target placement, not merely authority for the source node.

The runtime MUST narrow authority at the remote-spawn boundary to the child’s declared needs. Supervisor possession of broad authority MUST NOT become ambient child authority.

---

<a name="mantle-v0-12-0-29-revocation-propagation"></a>
## 29. Revocation propagation

### 29.1 `RevocationMode::LocalOnly`

`RevocationMode::LocalOnly` is local revocation behavior.

A local-only revocation affects future uses observed by the issuing runtime according to Section 15. It does not require cluster-wide acknowledgement.

Local-only revocation MUST NOT be misreported as cluster-propagating in diagnostics, feature declarations, or `RevocationToken` state.

### 29.2 `RevocationMode::ClusterPropagating`

`RevocationMode::ClusterPropagating` extends revocation through cluster membership.

The runtime MUST track propagation with `std::causality::VectorClock` and MUST populate `RevocationToken` methods:

```strata
impl RevocationToken {
    fn acknowledged_by(&self) -> Set<NodeId> ! [] ~ [] @nondet;
    fn outstanding(&self) -> Set<NodeId> ! [] ~ [] @nondet;
    fn unreachable(&self) -> Set<NodeId> ! [] ~ [] @nondet;
    fn wait_until_propagated(&self, timeout: Duration)
        -> Result<Unit, PropagationTimeout>
        ! [clock] ~ [block] @nondet;
}
```

`acknowledged_by` returns nodes known to have observed the revocation.

`outstanding` returns reachable nodes in the relevant membership scope that have not yet acknowledged the revocation.

`unreachable` returns nodes that are currently partitioned, failed, fenced, or otherwise unreachable according to the partition profile.

`wait_until_propagated(timeout)` blocks the calling process according to Strata’s `~ [block]` model until all reachable nodes acknowledge or until timeout. It MUST NOT wait forever for nodes currently classified as unreachable unless policy explicitly requests that behavior.

### 29.3 Propagation transport

Revocation propagation MAY use heartbeat piggyback data or a dedicated propagation channel.

The runtime MUST retry propagation to unreachable nodes on partition heal, membership recovery, or transport recovery.

Propagation messages MUST be authenticated, integrity-protected, and bound to membership state.

### 29.4 Partition-tolerant revocation

A revoked capability remains revoked.

Unreachable nodes acknowledge on partition heal or on the first successful revocation-propagation exchange after recovery.

Holders in an unreachable partition observe revocation on partition heal or next validity check after the revocation is delivered, whichever comes first.

A runtime MUST NOT resurrect authority because the revocation was observed concurrently with a partition.

### 29.5 Revocation ordering and causality

Concurrent revocations MUST NOT overwrite each other.

Vector-clock merge MUST preserve all observed revocations. If a capability is both revoked and expired, the runtime SHOULD report the more specific cause where possible, but semantically the authority is invalid either way.

### 29.6 Revocation observability

The runtime MUST expose:

- revocation mode;
- issuing node;
- vector-clock state;
- acknowledged nodes;
- outstanding nodes;
- unreachable nodes;
- propagation channel status;
- retries;
- timeouts; and
- policy or authority failures.

---

<a name="mantle-v0-12-0-30-cross-cluster-federation"></a>
## 30. Cross-cluster federation

### 30.1 Base cross-cluster support

Base Strata supports cross-cluster delegation through:

```strata
Cap<CrossCluster<From, To>>
```

Mantle MUST validate cross-cluster capability use at the point of use.

Validation includes:

- source cluster root trust;
- destination cluster root trust;
- capability validity window;
- attenuation restrictions;
- operation set;
- destination scope;
- permitted protocol families;
- IFC-label restrictions when `ifc` is enabled;
- crypto-policy compatibility;
- archive-format compatibility;
- membership freshness for both clusters; and
- revocation state.

### 30.2 `strata.dist.federation.v1`

When `strata.dist.federation.v1` is claimed, Mantle MUST support:

- cross-cluster spawn;
- cross-cluster distributed supervision;
- cross-cluster reconciliation;
- cross-cluster remote ports;
- federation-aware protocol negotiation; and
- audit records for every cross-cluster authority use and denial.

Federated operation MUST NOT be enabled by transport reachability alone.

### 30.3 Cross-cluster transport

Cross-cluster transport MUST be mutually authenticated and encrypted.

Both clusters’ active crypto policies MUST be satisfied. Node identity verification MUST be valid against the relevant cluster root-trust data, and cluster admission MUST be validated for both source and destination scopes.

A cross-cluster transport session MAY be established only for operations admitted by both policy sets. If policies conflict, the runtime MUST fail with `CrossClusterError::CryptoPolicyMismatch(T)` or another Strata-equivalent failure preserving the cause.

### 30.4 Cross-cluster failure surfaces

Cross-cluster operation MUST surface:

- partition detection;
- source cluster not admitted;
- destination cluster not admitted;
- cross-cluster authority denied;
- crypto-policy mismatch;
- archive compatibility failure;
- protocol mismatch;
- timeout; and
- reconciliation failure.

These failures MUST map to `CrossClusterError<T>` or a narrower domain-specific error preserving equivalent information.

### 30.5 Cross-cluster membership interaction

Mantle uses per-cluster membership version vectors.

A cross-cluster capability MUST carry or reference the membership epochs, issuer identities, and root-trust data needed to verify both sides. Mantle does not require a single federation-wide version vector.

Where two clusters disagree about federation state, the runtime MUST fail closed for affected cross-cluster operations until policy and membership synchronization admit a coherent view.

---

<a name="mantle-v0-12-0-31-wire-format"></a>
## 31. Wire format

### 31.1 Format requirements

Mantle archive payloads used for distributed runtime operations MUST satisfy the Strata archival serialization contract.

The wire format MUST be:

- position-independent;
- relative-pointer based where pointer-like structure is needed;
- portable little-endian;
- alignment-defined by wire-format version;
- validated before typed access;
- prefixed by expected `typehash`;
- bounded by explicit payload length;
- compatible with deterministic builds and reproducible artifacts; and
- rejectable by byte-for-byte conformance vectors.

### 31.2 Mantle byte layout

The Mantle wire archive format for this specification is:

```text
mantle.archive.v1
```

A framed archive has:

```text
0x00  magic[8]              = "MANTLE\x0d\x0a"
0x08  format_version[2]     = 0x0001
0x0a  flags[2]
0x0c  header_len[4]
0x10  typehash_len[2]
0x12  typehash[typehash_len]
...   payload_len[8]
...   payload_align[2]
...   reserved[6]
...   optional_aead_tag_len[2]
...   optional_aead_tag[optional_aead_tag_len]
...   payload[payload_len]
...   trailer_format_version[2]
...   integrity_kind[2]
...   integrity_len[2]
...   integrity[integrity_len]
```

All integer fields are little-endian. All offsets are byte offsets from the start of the frame. `payload` begins at an offset aligned to `payload_align`. For `mantle.archive.v1`, `payload_align` MUST be one of `1`, `2`, `4`, `8`, or `16`.

The payload uses rkyv-inspired relative-pointer archive layout. Relative pointers are signed little-endian offsets from the address of the pointer field to the target field. A relative pointer MUST resolve inside the payload bounds and MUST satisfy the alignment of its target type.

### 31.3 Validation protocol

Before typed access, the runtime MUST validate:

- magic bytes;
- format version;
- header length;
- flags;
- typehash length and value;
- payload length;
- payload alignment;
- all relative pointers;
- all declared field alignment;
- payload bounds;
- optional AEAD tag shape where present;
- trailer version echo;
- integrity kind and integrity value; and
- policy-admitted archive type.

Validation failure MUST produce a typed `ArchiveValidationError` or map to the Strata-visible operation failure preserving the validation class.

No typed access to archive bytes is permitted before validation completes.

### 31.4 Versioning

`wire_format.version` in the runtime feature declaration MUST be:

```text
mantle.archive.v1
```

for this specification.

Readers MUST reject unsupported major wire-format versions. Readers MAY accept compatible minor extensions only when the extension is explicitly defined by the wire-format version and policy admits it.

Writers MUST emit the declared wire-format version.

### 31.5 Conformance vectors

The conformance corpus MUST include byte-for-byte fixtures for:

- empty struct;
- scalar record;
- nested record;
- enum;
- bounded byte array;
- message envelope;
- init bundle;
- capability token envelope;
- module artifact reference;
- ITC retirement proposal;
- revocation propagation payload;
- membership version-vector delta; and
- repository fetch response.

The corpus MUST include rejection fixtures for:

- bad magic;
- unsupported version;
- inconsistent header length;
- invalid typehash;
- typehash mismatch;
- invalid payload length;
- invalid alignment;
- out-of-bounds relative pointer;
- misaligned relative pointer target;
- invalid trailer echo;
- invalid integrity;
- forbidden flag; and
- valid bytes rejected by policy.

### 31.6 Integration with transport

The wire format is the payload of transport frames. Transport-layer authentication and archive-layer validation are distinct trust boundaries.

A valid transport frame does not imply a valid archive. A valid archive does not imply authority to execute the contained operation.

---

<a name="mantle-v0-12-0-32-repository-signing-authority"></a>
## 32. Repository signing authority

### 32.1 Profile architecture

Mantle defines three repository authority profiles:

```text
mantle.repo_auth.threshold.v1
mantle.repo_auth.delegated.v1
mantle.repo_auth.cluster_bound.v1
```

`mantle.repo_auth.threshold.v1` is the default.

### 32.2 Profile-independent obligations

Repository signatures MUST use ML-DSA or another signature algorithm admitted by the active crypto policy.

At module receipt, the runtime MUST verify:

- repository authority profile;
- signing authority;
- module hash;
- module signature;
- artifact provenance where required;
- archive manifest;
- `typehash` bindings;
- `ifacehash` and protocol manifests where relevant;
- validity window;
- revocation state;
- policy admission; and
- repository-role membership.

A signed module hash MUST be bound to the archive manifest and the type identities it claims.

### 32.3 `mantle.repo_auth.threshold.v1`

The threshold profile uses a 3-of-5 operational threshold by default.

The concrete threshold cryptographic construction is **NIST-approved or crypto-policy-admitted**. This specification does not define a mandatory ML-DSA threshold construction.

The threshold ceremony issues:

```strata
Cap<RepositoryAuthority<C>>
```

with bounded validity. The default repository authority validity is 7 days.

An online signing key MAY operate under `Cap<RepositoryAuthority<C>>` between ceremonies, subject to policy and revocation.

### 32.4 `mantle.repo_auth.delegated.v1`

The delegated profile uses:

- a single offline repository root;
- `RepositorySignerCert` signed by that root;
- bounded signer certificate validity;
- default signer certificate validity of 90 days;
- online signing keys operating under signer certificate authority; and
- rotation through a new signer certificate with an explicit grace period.

The runtime MUST reject signer certificates outside validity, outside scope, revoked, or not bound to the admitted repository root.

### 32.5 `mantle.repo_auth.cluster_bound.v1`

The cluster-bound profile uses:

```text
cluster root -> Cap<RepositoryAuthority<C>> -> module signature
```

`Cap<RepositoryAuthority<C>>` is issued by `Cap<ClusterAdmin<C>>`.

There is no separate repository root in this profile. Repository trust is bound to cluster trust.

### 32.6 Cross-profile interaction

Repository authority profile is independent of transport, heartbeat, and partition profile selection.

A cluster admits at most one repository authority profile at a time for a repository trust domain.

Live repository-authority profile change is not supported by core Mantle. Profile change requires policy-admitted quiescence, repository-signing cutover, cache revalidation, and cluster membership update.

### 32.7 Key management operational notes

This section is non-normative.

Operational deployments should use HSMs or equivalent key-protection mechanisms for repository roots and threshold participants, documented signing ceremonies, key rotation calendars, compromise-response procedures, and audited repository admission logs.

---

<a name="mantle-v0-12-0-33-architectural-rationale-and-portability-guidance"></a>
## 33. Architectural rationale and portability guidance

This section is non-normative.

### 33.1 No selective receive in core

Mantle intentionally does not provide BEAM-style selective receive.

A process handles messages in mailbox-dequeue order. Protocols that require priority, correlation, or deferred handling should express that structure explicitly through:

- router or classifier processes;
- typed reply channels;
- correlation identifiers;
- per-session child processes; or
- protocol-specific state machines in process state.

This keeps ownership transfer, FIFO reasoning, and bounded-mailbox behavior explicit.

### 33.2 No ambient `link` or `monitor` in core

Mantle also intentionally omits ambient peer lifecycle-notification primitives in core.

That choice keeps failure topology explicit in the supervision tree and avoids a second, implicit failure-observation plane that can bypass authority and structure.

Programs that need peer liveness information can use:

- explicit application protocols;
- supervision structure; or
- a future capability-mediated lifecycle-observation extension outside core Mantle.

### 33.3 Weak fairness in core; stronger progress via profile

Weak fairness is the largest portable scheduler guarantee that can span multiple backend classes without promising false latency properties.

`mantle.progress.v1` exists so implementations can claim stronger progress behavior without forcing every backend to pretend it is a soft-real-time runtime.

### 33.4 Why `bounded(N)` counts messages

Mailbox logical capacity is standardized in message counts because programs need a portable meaning for `Full`.

Bytes, queue-segment counts, allocator pressure, and transport buffers remain important, but they are physical resource limits, not the logical meaning of a bounded mailbox.

### 33.5 No automatic message replay

Accepted messages, accepted spawns, and completed effects are committed facts.

Automatic replay would break ownership transfer, duplicate visible effects, and blur the line between runtime failure and application-level recovery logic.

### 33.6 Portable protocol patterns

Portable Mantle designs typically use a small set of patterns to recover functionality that other runtimes sometimes hide in mailbox primitives:

- **priority handling:** separate control and data lanes through different processes;
- **request/reply correlation:** typed reply channels or explicit correlation IDs;
- **deferred work:** queue it in process state or forward it to a worker process;
- **session protocols:** use per-session child processes; and
- **peer lifecycle sensitivity:** use supervision or explicit heartbeat-style protocols.

### 33.7 Deployment bifurcation: core Mantle versus `mantle.progress.v1`

Core Mantle and `mantle.progress.v1` are both conforming runtime contracts, but they are not interchangeable for production supervised services.

A runtime that declares only core Mantle conformance MAY be suitable for:

- isolated, compute-bounded workloads that do not rely on supervision as a liveness mechanism;
- embedded or sandboxed execution substrates where the operator accepts responsibility for the weaker core-only progress contract; or
- tooling, test, or development runtimes.

A runtime that declares `mantle.progress.v1` is additionally suitable for:

- long-running supervised services;
- multi-tenant process hosts;
- workloads where a single misbehaving process must not monopolize scheduler workers; and
- environments where supervision is expected to observe non-progress as child failure.

Build tooling and deployment policy SHOULD treat `mantle.progress.v1` as the default required profile for supervised services, and SHOULD require explicit operator acknowledgement before deploying such services onto a core-only runtime.

This bifurcation is intentional. It keeps core Mantle portable across a wider set of backend classes, including substrates that cannot implement bounded preemption, while giving production runtimes a claimable contract that carries the guarantees supervised systems actually depend on.

### 33.8 Group restart interaction with `temporary` children

The combination of a group-restart strategy (`rest_for_one` or `one_for_all`) with a `temporary` child is worth internalizing explicitly.

Under the rules in Section 12.3:

- `temporary` children are never restarted automatically; and
- `temporary` siblings affected by a group restart MUST be stopped but not recreated.

Therefore, a `temporary` child placed inside a `one_for_all` supervisor disappears permanently the first time any of its siblings triggers strategy action. A `temporary` child placed inside a `rest_for_one` supervisor after the triggering sibling disappears permanently as well.

This is the intended inheritance from OTP supervisor semantics and not a defect. It exists so that one-shot setup processes, short-lived initializers, and intentional run-once tasks do not quietly resurrect themselves as a side effect of unrelated sibling failures. Programs that need a short-lived child that is also restart-resilient across sibling failures should declare it as `transient` instead.

### 33.9 Port boundary ordering may be weaker than local mailbox ordering

Section 17.10 permits a port boundary to document cross-endpoint ordering weaker than local same-sender FIFO, provided the weaker ordering is already permitted by the declared protocol regime and generated stubs.

This is worth calling out because it contradicts the mental model many readers carry over from local message passing. Local same-sender FIFO is a runtime guarantee inside a single Mantle instance. It is not automatically a port guarantee across component boundaries, across transports, or across stubs that intentionally reorder for efficiency or correctness.

Portable programs that require strict cross-endpoint ordering across a port MUST declare a protocol regime whose generated stubs enforce that ordering, or MUST encode ordering explicitly through sequence numbers and receiver-side reordering. Relying on local mailbox FIFO to propagate through a port is unsafe.

### 33.10 Why per-pair partition detection is default

Per-pair partition detection is the default because it makes the fewest claims. It reports what the local node can observe without pretending that failed-peer detection is global consensus.

### 33.11 Why SWIM is default

SWIM is the default heartbeat profile because it gives a practical balance of detection speed, gossip dissemination, and cluster-size scalability while preserving an explicit failure-detector boundary.

### 33.12 Why the repository is a role

The repository is a role rather than a full mesh so that code distribution has a clear authority boundary, clear observability, and clear cache behavior. Mesh distribution is easy to say and hard to secure. A repository role makes the blast radius legible.

### 33.13 Why validity windows are tiered

Membership validity windows are tiered by liveness policy because a node that is actively renewed or heartbeat-observed carries a different operational risk than a node admitted without liveness.

### 33.14 Why threshold repository authority is default

Threshold repository authority is the default because repository signing is a high-impact operation. Requiring multiple participants reduces single-key compromise risk. The concrete threshold construction is deliberately policy-admitted rather than hardcoded into this runtime contract.

### 33.15 Why strict transport is default

Strict transport is the default because node-to-node runtime traffic carries authority, code, archived messages, membership state, and supervision state. The runtime cannot treat that traffic as ordinary best-effort networking without turning the security model into confetti.

---

<a name="mantle-v0-12-0-34-non-normative-implementation-guidance"></a>
## 34. Non-normative implementation guidance

This section is non-normative.

### 34.1 Scheduler design

A practical Mantle implementation will usually want one of:

- one runnable queue per worker plus a global inject queue;
- a work-stealing pool; or
- an event-loop design with explicit blocking offload.

For `mantle.progress.v1`, reduction counting or compiler safepoints are usually the most direct way to make progress claims testable.

### 34.2 Mailbox implementation

Mailbox implementations benefit from separating:

- logical message-count capacity;
- physical memory accounting; and
- transport or segment allocation.

That separation makes `bounded(N)` unambiguous and keeps resource exhaustion from being misreported as logical fullness.

### 34.3 Capability handles

Compact handles with out-of-line metadata, generation counters, or sealed references are a practical way to provide:

- fast equality;
- cheap transfer; and
- strong stale-handle rejection.

### 34.4 Revocation

Revocation checks belong at capability use sites, not only at lease-transfer sites.

If cross-worker or cross-process coherence is needed, design the revocation state so that one observed revocation cannot later become “un-revoked” at another use site.

### 34.5 Driver and FFI isolation

Long-running or blocking host operations should generally run outside ordinary scheduler workers.

This is good engineering in the core profile and close to mandatory in practice for `mantle.progress.v1`.

### 34.6 Zero-copy transfer

Zero-copy is safe only when ownership transfer and visibility are explicit. Shared mutable buffers without synchronized lifetime and visibility are a correctness defect, not an optimization.

### 34.7 Conformance engineering

Run the adversarial corpus under:

- stress;
- randomized scheduling;
- resource injection; and
- tracing enabled and disabled.

Many runtime bugs hide only when the system is under load or when the observability path itself changes timing.

### 34.8 Transport-library selection

A practical implementation should prefer transport libraries that expose handshake state, peer identity, session resumption controls, congestion-control configuration, and 0-RTT disabling clearly enough for conformance testing.

### 34.9 Repository backend selection

Repository storage can be implemented on local filesystems, object stores, content-addressed stores, or custom services. The backend is not normative. The authority checks, content addressing, validation, and fail-closed behavior are normative.

### 34.10 Heartbeat profile selection

SWIM is the recommended general-purpose profile. Phi-accrual is useful where statistical failure detection is operationally understood. Fixed-miss detection is simple, but more brittle under variable latency and should be used with conservative policy.

### 34.11 Partition profile selection

Per-pair partition detection is the safest default. Gossip improves shared visibility but adds convergence complexity. Quorum is appropriate when fencing is needed, but it changes availability behavior and should be tested hard enough to make the pager sweat preemptively.

### 34.12 ITC implementation

Existing interval-tree-clock libraries may be used if they preserve fork, join, comparison, stamp, and compaction semantics required by Section 27. Library choice is not normative; observed causality behavior is.

---

<a name="mantle-v0-12-0-35-glossary"></a>
## 35. Glossary

**Accepted transfer**  
A move-taking operation whose value has been committed into the runtime or callee such that ownership does not return on later failure.

**Continuously enabled process**  
A process that remains runnable and is not blocked by its own operation, supervisor state, resource exhaustion, or runtime shutdown.

**Effect boundary**  
The runtime transition point where an exact effect request is validated and dispatched.

**Execution epoch**  
The runtime-instance scope within which `ProcessId` values are unique.

**Fail closed**  
Rejecting load, rejecting an operation, terminating a process, terminating a supervision scope, or terminating a runtime instance rather than continuing with weakened semantics.

**Happens-before**  
A semantic visibility relation requiring that observations after the edge cannot behave as if the earlier side of the edge had not completed.

**Logical mailbox capacity**  
The number of accepted queued messages allowed by `bounded(N)`, independent of byte usage or allocator pressure.

**Mailbox acceptance**  
The point at which the runtime has irrevocably accepted a message for the receiver.

**Mantle**  
The abstract runtime contract for executing Strata process-oriented programs.

**Non-progress**  
A state in which a process remains live but does not make scheduler-observable forward progress according to the runtime’s documented progress model.

**Non-progress containment**  
A runtime mechanism that ensures a non-progressing process cannot monopolize a scheduler worker indefinitely. Containment classes range from none, through detection-only, through bounded preemption, up to the full `mantle.progress.v1` profile.

**Operation commit point**  
The point at which an operation has crossed from fallible pre-acceptance behavior into committed runtime or external-effect behavior.

**Process instance**  
One runtime realization of a Strata `proc`, identified by a unique `ProcessId` within an execution epoch.

**Protocol monitor**  
Optional runtime instrumentation that checks generated or declared protocol progress at message-driven boundaries.

**Revocation future-use rule**  
The rule that revocation affects future lease-mediated uses and never retroactively cancels already-completed operations.

**Runtime capability kernel**  
The portion of Mantle responsible for authority tracking, validation, and effect dispatch.

**Single-message stepping**  
The invariant that one process handles at most one message at a time.

**Weak fairness**  
The guarantee that every continuously enabled runnable process is eventually scheduled.

**Archive validation**  
The runtime process of checking framed archive bytes, typehash, alignment, bounds, relative pointers, integrity, and policy before exposing typed values.

**Cluster membership subsystem**  
The runtime subsystem that tracks admitted nodes, membership capabilities, membership validity windows, node key bindings, roles, and membership causality.

**Cross-cluster federation**  
Runtime operation across two admitted clusters under explicit `Cap<CrossCluster<From, To>>` authority and policy admission.

**Distributed supervisor**  
A supervisor that manages at least one remote child or reconciles lifecycle events across nodes.

**Heartbeat profile**  
A selected runtime failure-detector heartbeat algorithm profile.

**ITC retirement**  
A runtime compaction process for interval-tree-clock metadata that retires obsolete forks while preserving necessary causal evidence.

**Partition profile**  
A selected runtime profile that converts heartbeat and reachability observations into typed partition observations.

**Repository authority**  
Authority to sign, serve, or admit repository code artifacts according to one of the repository authority profiles.

**Repository role**  
A cluster node role that serves content-addressed code artifacts under `Cap<RepositoryAuthority<C>>`.

**Remote acceptance**  
The point at which a remote Mantle runtime has accepted a message, init bundle, capability token, or artifact into the target runtime boundary.

**Remote process reference**  
A `RemotePid<P>` value identifying a process in a remote execution epoch on an admitted node.

**Transport profile**  
A selected runtime profile defining cross-node transport authentication, encryption, fallback, resumption, and failure behavior.

**Vector clock**  
A per-node causality clock used by Mantle for cluster-propagating revocation.

**Version vector**  
A per-issuer causality clock used by Mantle for cluster membership changes.

**Wire format version**  
The declared Mantle archive frame version used for typed distributed payloads.

---

<a name="mantle-v0-12-0-36-non-normative-references"></a>
## 36. Non-normative references

- **[RFC2119]** Bradner, S., *Key words for use in RFCs to Indicate Requirement Levels*, RFC 2119.
- **[RFC8174]** Leiba, B., *Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words*, RFC 8174.
- **[OTP-SUP]** Erlang/OTP supervisor documentation, used as a comparative reference for supervision strategies, restart intensity, and start/stop ordering.
- **[OTP-PROC]** Erlang process documentation, used as a comparative reference for monitor semantics deliberately omitted from core Mantle.
- **[OTP-STATEM]** Erlang `gen_statem` documentation, used as a comparative reference for selective receive and explicit postponement patterns.
- **[OTP-SCHED]** Erlang runtime scheduling documentation, used as a comparative reference for preemptive scheduling and reduction-counting style progress enforcement.
- **[STRATA]** Strata v0.16.0 — Distributed Layered Semantic Systems Language.

[RFC2119]: https://www.rfc-editor.org/rfc/rfc2119.html
[RFC8174]: https://www.rfc-editor.org/rfc/rfc8174.html
[OTP-SUP]: https://www.erlang.org/doc/apps/stdlib/supervisor.html
[OTP-PROC]: https://www.erlang.org/doc/system/ref_man_processes.html
[OTP-STATEM]: https://www.erlang.org/doc/system/statem.html
[OTP-SCHED]: https://www.erlang.org/docs/26/man/erlang

---
