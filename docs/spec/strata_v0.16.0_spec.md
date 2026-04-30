# Strata v0.16.0 — Distributed Layered Semantic Systems Language

**Status:** Versioned specification  
**Companion runtime specification:** Mantle v0.12.0  
**Audience:** language implementers, compiler authors, runtime authors, security reviewers, distributed-systems engineers, and advanced users  
**Normative language:** The keywords **MUST**, **MUST NOT**, **REQUIRED**, **SHALL**, **SHALL NOT**, **SHOULD**, **SHOULD NOT**, **RECOMMENDED**, **NOT RECOMMENDED**, **MAY**, and **OPTIONAL** in this document are to be interpreted as described in BCP 14 when, and only when, they appear in all capitals.

---


<a name="strata-v0-16-0-0-framing"></a>
## 0. Framing

Strata is a statically compiled systems language for distributed services, clustered systems, supervised process-based software, security-sensitive components, and native programs that must make authority visible.

Strata is **source-first but graph-backed**:

- source text is the authoring surface;
- canonical source filenames use the `.str` extension and the source content type is `text/x-strata`;
- typed IR is the compiler's canonical semantic form;
- semantic hashes, manifests, diagnostics, semantic edit plans, provenance, attestations, and publication bundles are build artifacts;
- content-addressing exists for tooling, caching, reproducibility, archival serialization, code distribution, provenance, and deployment bundles;
- content-addressing is not the only way to author code.

Strata defines language-level and build-level semantics. Mantle v0.12.0 is the companion runtime and abstract-machine contract that realizes those semantics operationally. The split is normative:

- Strata owns source syntax, type meaning, ownership, borrowing, effects, determinism classes, capability types, authority descriptors, protocol regimes, process declarations, supervision declarations, archive-byte semantics, semantic artifacts, policy artifacts, cryptographic obligations, provenance, and build reproducibility rules.
- Mantle owns scheduling, mailbox storage, process execution, local and remote delivery, restart mechanics, runtime capability validation, effect-driver dispatch, node-to-node transport realization, cluster-membership operation, partition observation, repository behavior, archive validation strategy, code-distribution realization, upgrade orchestration, observability, and runtime conformance execution.
- Mantle MUST NOT widen Strata semantics. A runtime may choose a scheduler, allocator, queue design, transport library, repository backend, and host integration strategy only where those choices preserve the Strata-visible meaning.
- Strata MUST NOT depend on a hidden Mantle implementation detail for source meaning. Runtime-specific optimizations are valid only when they preserve the portable language and artifact contracts defined here.

Distribution is a core primitive. It is explicit and typed, never transparent. A local process handle, a remote process handle, a cluster membership capability, a cross-cluster delegation, and a distributed supervisor are different language-level facts.

The center of gravity is intentional: **not text-only, not graph-only, not Mantle-runtime-bound, and not distributed by accident**.

<a name="strata-v0-16-0-1-purpose"></a>
## 1. Purpose

Strata exists to build:

- native executables, daemons, and services;
- distributed services and clustered systems;
- static and dynamic libraries;
- sandboxed component artifacts;
- supervised local and distributed process-based systems;
- security-sensitive software that must make authority visible;
- code intended to survive machine generation rather than merely tolerate it.

Its primary optimization target is not terseness. It is explicitness, analyzability, compilability, auditability, reproducibility, operational honesty, and typed distribution.

The design prefers visible costs over hidden magic:

- remote communication is not disguised as local communication;
- authority never appears through ambient membership or ambient I/O;
- cryptographic trust is represented by capabilities, artifacts, and policy;
- archival serialization is derived from types and validated at boundaries;
- hot code upgrade exists only through an explicit profile with migration obligations.

<a name="strata-v0-16-0-2-non-goals"></a>
## 2. Non-goals

Strata does **not** include:

- graph-only source of truth;
- mandatory database-backed authoring;
- ambient I/O of any kind;
- ambient cluster-membership autodiscovery;
- exceptions;
- shared mutable memory across processes;
- garbage collection in the core memory model;
- full dependent types;
- proof terms in the core language;
- mandatory global session typing;
- automatic multiparty protocol projection;
- user-defined effect handlers;
- runtime `eval`;
- distributed transparency;
- untyped remote-pid operations;
- hard real-time scheduling guarantees;
- classical-only cryptography in the core design;
- macros;
- custom operators or custom precedence;
- ad hoc overloading by type or arity;
- a package model that requires authors to work in hashes;
- proof-backed semantic equivalence as a core compiler obligation;
- handle-level dynamic protocol session-state tracking.

Distribution is in scope. Distribution transparency is not. The language exposes node locality, partition behavior, remote-send failure modes, and cross-cluster authority explicitly because pretending the network is a function call is how production systems acquire folklore instead of engineering.

Hot code upgrade is not in the base language. It is available only through the optional `strata.upgrade.v1` profile.

Soft real-time behavior is a mandatory design obligation of the Mantle runtime contract. Percentile latency targets are operational characteristics of a runtime build, not language-level worst-case execution guarantees.

<a name="strata-v0-16-0-3-threat-model-and-security-claims"></a>
## 3. Threat model and security claims

### 3.1 Core claims in safe Strata

In **safe Strata code** executing on Mantle, Strata claims:

- memory safety without garbage collection;
- deterministic destruction of resources and capabilities;
- explicit authority boundaries;
- no ambient access to filesystem, network, environment, arguments, stdio, clock, randomness, cluster membership, remote spawn, or cross-cluster federation;
- explicit and auditable `unsafe` and trusted boundaries;
- typed local and remote process handles;
- typed cross-node operations with checked failure modes;
- capability-attested cluster membership;
- post-quantum cryptography for signed artifacts, capability attestations, membership certificates, and node-to-node session establishment;
- protocol enforcement where a protocol is declared;
- no automatic replay of dequeued messages after panic;
- deterministic semantic artifacts for a fixed source, lockfile, compiler identity, build recipe, target configuration, and build environment;
- byte-identical archival encodings for the same value of the same type under the same archive-format version.

### 3.2 Additional claims when profiles are enabled

When optional profiles are enabled and used correctly, Strata additionally claims:

- information-flow checking within the `ifc` profile, including label preservation across archived cross-node values;
- constant-time checking within the `ct` profile;
- revocable future-use capability leases within the `revocation` profile;
- type-checked hot code upgrade within the `strata.upgrade.v1` profile;
- federated cross-cluster process operations within the `strata.dist.federation.v1` profile.

### 3.3 Explicit non-claims

Strata does **not** claim:

- hard real-time worst-case execution time;
- global consistency during arbitrary network partitions;
- prevention of split-brain without an appropriate partition stance and reconciliation strategy;
- global noninterference outside the `ifc` profile;
- side-channel resistance outside the `ct` profile;
- constant-time behavior across network boundaries;
- retroactive cancellation of already-completed operations after revocation;
- proof of semantic equivalence;
- correctness of unsafe, trusted, or foreign code beyond the reviewed claims attached to it;
- replay safety unless the program explicitly implements it;
- control of scheduler, timing, covert, or effect-observable channels beyond the profile and policy claims explicitly enabled.

<a name="strata-v0-16-0-4-core-specification-invariants"></a>
## 4. Core specification invariants

The following invariants are normative:

1. Mantle is the normative runtime contract for Strata v0.16.0.
2. Distribution is explicit and typed. The language never silently treats a remote operation as a local operation.
3. Policies do not change semantic hashes.
4. Hashing and normalization never trigger fresh solver queries.
5. Failed fallible transfers return ownership.
6. Accepted transfers are never rolled back.
7. `repro` mode fails closed.
8. Canonical manifests are functions of the final accepted build graph, not of incremental compiler cache state.
9. Assurance summaries are code-derived only; assurance realizations are build-scoped and policy-scoped.
10. Signed-object hashing targets are always named explicitly as payload-hash or signed-object-hash.
11. Arrays in hashed artifacts are deterministic by schema-defined ordering or by normative source-order preservation.
12. Free-form textual fields MUST NOT participate in semantic equivalence or artifact hashing; hashed text fields MUST use canonical grammars defined by this specification.
13. Publication filtering and redaction are fail-closed when publication mode is active.
14. Authenticated policy and attestation artifacts MUST expose a unique verification profile through the artifact payload, the signed wrapper, or both, without ambiguity.
15. Safe Strata code has no tracing-GC semantics. Memory is managed by ownership, borrowing, deterministic destruction, arenas, regions, and explicitly typed shared immutable handles.
16. A borrow MUST NOT cross a process, node, component, or FFI boundary.
17. Archival serialization is derived from type declarations and validated at trust boundaries.
18. Type hashes used for archival and remote protocol compatibility include fully qualified declaration structure.
19. Cross-node transport MUST be authenticated and encrypted.
20. Core cryptographic authentication and session establishment MUST use the post-quantum primitives named by this specification.
21. Scheduler interruption boundaries are mandatory. A Mantle-conforming runtime MUST preserve Strata's scheduler-visible semantics and core fairness obligations through compiler-inserted safepoints, runtime preemption, or an equivalent declared mechanism. Stronger bounded-progress guarantees are claimed only through `mantle.progress.v1`.
22. Dynamic allocation that requests runtime-managed storage is an exact operational effect and is never hidden inside otherwise pure computation.
23. Hot code upgrade is not implicit. It exists only when the `strata.upgrade.v1` profile is declared and its migration obligations are met.
24. Semantic query requests, semantic query responses, semantic diffs, semantic edit plans, semantic edit applications, schema catalogs, schema transition artifacts, and tooling events are build or tooling artifacts. They are not source text and do not become source-of-truth program nodes.
25. A semantic edit application applies source edits, rebuilds from source, and compares the observed semantic delta with the expected semantic delta. It MUST NOT mutate the semantic store directly.
26. Spawn authority is classified at each spawn site. Structural supervisor children, dynamic local spawn, dynamic remote spawn, dynamic simple-one-for-one children, distributed-supervisor remote children, and upgrade-orchestration spawns are distinct audit facts.


<a name="strata-v0-16-0-5-conformance-model"></a>
## 5. Conformance model

### 5.1 Responsibility split

Conformance is split across language/toolchain obligations and runtime obligations.

A **Strata-conforming toolchain** implements the source language, type system, ownership rules, effects, determinism analysis, capability typing, protocol checking, artifact generation, policy handling, archival derivation, cryptographic obligation checking, diagnostics, and reproducibility rules defined by this document.

A **Mantle-conforming runtime** implements the operational behavior required by the companion Mantle specification for the Strata programs and profiles it claims to execute.

A toolchain may produce native executables, libraries, sandboxed components, or deployment bundles, but output form does not change the source-visible semantics. A runtime may vary internally, but internal variation does not change Strata source meaning.

### 5.2 Conformance labels

The following labels are normative:

- **Strata-conforming toolchain** — a compiler, linker, artifact generator, policy evaluator, and diagnostic surface that satisfies the language and build obligations in this document.
- **Mantle-conforming runtime** — a runtime that satisfies the companion Mantle specification for a declared runtime feature set.
- **Reference Mantle** — the canonical runtime used to resolve runtime-contract ambiguity, publish reference conformance fixtures, and provide the default operational interpretation of this specification's runtime-facing requirements.
- **Compatible backend** — a backend that consumes Strata artifacts and attempts to preserve Strata semantics, but does not claim full Mantle conformance.
- **Profile-conforming backend** — a backend that claims a named subset of optional profiles and publishes the exact profile set, feature declaration, and conformance evidence used for that claim.
- **Non-conforming implementation** — an implementation that accepts Strata-like syntax or artifacts but fails any required semantic, artifact, safety, security, or runtime obligation.

An implementation MUST NOT use a narrower label to imply a broader one. In particular, accepting syntax is not toolchain conformance, and running generated code is not Mantle conformance unless the runtime obligations are satisfied.

### 5.3 Core toolchain conformance

A core-conforming Strata toolchain MUST implement:

- source parsing and formatting;
- type checking;
- ownership and borrow checking;
- refinements in the supported fragment;
- exact operational effect checking, including `alloc`;
- may-behavior checking;
- determinism analysis;
- capability typing and authority summaries;
- local and remote processes, mailboxes, sends, spawns, and supervision declarations;
- explicit process-handle locality via `LocalPid<P>`, `RemotePid<P>`, and `Pid<P>`;
- cluster membership capability checking;
- cross-node authority-flow analysis;
- placement-policy validation;
- archival serialization derivation and validation requirements;
- type-hash derivation for archival and remote protocol compatibility;
- protocol checking for declared protocols;
- post-quantum cryptographic obligation checking;
- semantic store construction;
- structured diagnostics and diagnostic catalog generation;
- package, component, composition, and lockfile manifests;
- assurance summary and assurance realization artifacts;
- trust-policy and build-policy artifact handling;
- provenance and reproducibility manifests;
- publication and attestation bundles when those modes are enabled;
- target and runtime feature declarations sufficient to bind generated code to a Mantle-conforming runtime; and
- compilation to an ahead-of-time output form that preserves Strata and Mantle semantics.

### 5.4 Optional security and distribution-profile conformance

Optional profiles are:

- `ifc`
- `ct`
- `revocation`
- `strata.upgrade.v1`
- `strata.dist.federation.v1`
- `strata.ct.attested.v1`

A conforming `ct` implementation MUST also implement `ifc`, because Strata's notion of secret-dependent constant-time checking depends on the confidentiality lattice.

A program MAY require one or more profiles. Compilation MUST fail if a required profile is unavailable.

`strata.upgrade.v1` enables hot code upgrade through version-stamped types, total migration functions, artifact admission, and supervisor-driven upgrade orchestration.

`strata.dist.federation.v1` enables federated cross-cluster operations beyond base cross-cluster capability delegation.

`strata.ct.attested.v1` is a reserved future-facing profile for constant-time claims backed by measured or attested execution properties. It is named here so policies can reject or reserve it, but this specification does not define its full realization semantics.

### 5.5 Runtime pairing and output forms

A Strata toolchain MUST bind each generated artifact to a runtime target declaration. The declaration MUST identify the Mantle feature set required to preserve the program's language-visible behavior.

Mantle-conforming toolchains MAY produce different output forms:

- native executables;
- static libraries;
- dynamic libraries;
- sandboxed component artifacts;
- deployment bundles;
- other ahead-of-time outputs that preserve Strata and Mantle semantics.

Output form variety does not permit runtime-behavior variety. Scheduling, messaging, supervision, archival, capability, cluster-membership, and transport-visible semantics are pinned by this specification and the companion Mantle runtime contract.

### 5.6 Normative conformance corpus

A conforming Strata/Mantle toolchain MUST ship and pass a normative conformance corpus covering at least:

- source snippets with expected AST and typed-IR hashes;
- manifest byte fixtures for every artifact schema;
- archival format fixtures, including type-hash prefixes, validation failure cases, and byte-for-byte encodings;
- cryptographic manifest fixtures, including admitted ML-KEM, ML-DSA, SLH-DSA, hybrid-transition, and denied-algorithm cases;
- transport-policy fixtures, including plaintext rejection, server-authenticated-only TLS rejection, transcript-binding failure, downgrade failure, identity-binding failure, capability-binding failure, and 0-RTT policy rejection;
- cross-node send and spawn fixtures;
- local and remote pid locality-inspection fixtures;
- placement-policy resolution fixtures;
- partition-stance fixtures;
- reconciliation-handler fixtures for every `ReconcileDecision` variant;
- membership capability lifecycle fixtures;
- cross-cluster delegation fixtures;
- revocation propagation fixtures;
- IFC accept/reject fixtures, including elevated-`pc` downgrade cases and cross-node label preservation;
- send/spawn commit-or-return fixtures;
- hot-upgrade fixtures covering safe-point admission, migration coverage, authority narrowing, protocol compatibility, failed migration, and supervisor rollback behavior;
- assurance-summary vs assurance-realization fixtures, including at least four realization deltas over the same summary varying by policy set, policy expiration, reviewer identity, and activation-edge shape;
- fixtures proving semantic hashes do not change under trust/build policy changes;
- array-ordering fixtures for all artifact array-ordering modes;
- reproducible-build fixtures that compare clean and incremental builds under identical inputs;
- `build_env` changes that force `repro` failure;
- `resolver_input_hash` stability fixtures;
- `scbor-v1` duplicate-key rejection, Unicode normalization, payload-hash versus signed-object-hash, and signed-wrapper verification vectors;
- deterministic `fact_id` assignment fixtures and `normhash` stability fixtures using identical frozen refinement facts;
- signed trust-policy, build-policy, and attestation-profile verification fixtures, including authentication-profile mismatch rejection;
- publication redaction success and fail-closed publication failure fixtures;
- local and remote port-stub profile interoperability, `PortEntry` invariant fixtures, and port connection/message authority fixtures;
- cross-node `family` protocol endpoint, binding, ordering, delivery, partition, and stub-compatibility manifest fixtures;
- component-composition admission fixtures covering satisfied imports, unsatisfied imports, capability narrowing, capability widening rejection, ifacehash mismatch, typehash/archive mismatch, runtime-feature mismatch, and cross-component authority-flow reporting;
- least-authority and excess-authority query fixtures for `GetAuthoritySummary`, `ComputeLeastAuthoritySignature`, and `FindExcessAuthority`;
- `external_message` determinism and replay-capture fixtures, including message-content capture distinct from scheduler-order capture;
- `alloc` exact-effect fixtures covering heap-backed allocation, arena and region growth, stack-local non-allocation, allocation failure, migration-time allocation, and constant-time rejection;
- deterministic diagnostic replay fixtures, diagnostic occurrence-hash stability fixtures, precision-diagnostic fixtures for may-behavior overdeclaration and determinism imprecision, and diagnostic-code catalog fixtures;
- Level 3 equivalence witness fixtures for explicit I/O tables, property-based suites, fuzz campaigns, metamorphic tests, mixed suites, generator hashes, oracle-result hashes, effect-trace modes, sample counts, and stale-witness invalidation;
- semantic edit plan fixtures covering operation classes, estimated scope, review summary, source application, rebase, conflict rejection, stale-plan rejection, regenerated plans, and observed-delta comparison;
- schema catalog and schema transition fixtures covering compatible, breaking, lossless, lossy, manual, unsupported, and rejected schema transitions;
- scheduler interruption-boundary fixtures and declared non-progress-containment fixtures;
- observability-schema fixtures for runtime events that are required by the companion Mantle specification, including message-observation replay-capture events; and
- measured-performance-envelope fixtures whenever an implementation publishes performance claims.

Where prose and corpus disagree, prose governs and the corpus MUST be corrected.

<a name="strata-v0-16-0-6-source-language"></a>
## 6. Source language

### 6.1 Lexical rules

- Source files are UTF-8.
- Identifiers are ASCII in this specification.
- Braces and semicolons are significant.
- Indentation has no semantic meaning.
- Comments and whitespace never affect semantic hashes.
- One canonical formatter exists.

### 6.2 Surface-language restrictions

- No operator overloading.
- No implicit conversions.
- No default arguments.
- No variadics.
- No custom operators.
- No custom precedence.
- No ad hoc overloading by type or arity.
- Partial application exists only through explicit closure syntax.
- Every named binding, including local bindings, MUST be annotated.

### 6.3 Compile-time range syntax

Strata defines half-open integer range syntax:

```strata
A .. B
```

This denotes the range `[A, B)` and is valid only where compile-time integer ranges are permitted.

### 6.4 Top-level declarations

Core top-level declarations are:

- `module`
- `import`
- `type`
- `record`
- `enum`
- `fn`
- `proc`
- `protocol`
- `component`
- `capability`
- `extern`
- `security`

Transient expression types MAY be inferred internally by the compiler, but omission at declaration boundaries is not part of the language.

### 6.5 Callable declaration grammar

Strata callable declarations have one normative grammar.

```ebnf
CallableDecl ::=
    "fn" Ident "(" ParamList? ")" ReturnClause
    ExactEffectClause
    MayBehaviorClause
    DeterminismClause?
    ConstantTimeClause?
    IfcClause?
    TrustClause?
    (Block | ";")

ReturnClause ::= "->" Type

ExactEffectClause ::= "!" "[" EffectList? "]"

MayBehaviorClause ::= "~" "[" BehaviorList? "]"

DeterminismClause ::= "@pure" | "@det" | "@nondet"

ConstantTimeClause ::= "@constant_time" "(" "checked" | "trusted" ")"

IfcClause ::= "ifc" "pc" "<=" SecurityLabel

TrustClause ::= "trust" "[" TrustClaimList? "]"
```

`IfcClause` is legal only when the enclosing package or component enables the `ifc` profile, or when the callable is in a compilation unit requiring that profile.

### 6.6 Canonical modifier order

Callable modifiers MUST appear in this exact order:

1. return clause
2. exact effect clause
3. may-behavior clause
4. determinism clause
5. constant-time clause
6. IFC clause
7. trust clause

This order is normative for source syntax, typed IR, canonical rendering, manifests, and assurance-artifact derivation.

Omitted clauses are represented in typed IR using explicit defaults:

- determinism assertion: absent
- constant-time assertion: absent
- IFC entry-pc bound: absent
- trust claims: empty list

### 6.7 Security-label grammar

Strata defines a concrete source grammar for IFC labels.

```ebnf
SecurityLabel ::= "(" ConfElem "," IntElem ")"
ConfElem      ::= Ident
IntElem       ::= Ident
```

Rules:

- unqualified label elements are resolved against the currently active confidentiality and integrity lattices in scope;
- source syntax MUST NOT embed lattice IDs directly;
- manifests and typed IR MUST use the structured `LabelEntry` form defined in Section 20;
- the canonical textual rendering of a source-level `SecurityLabel` is the formatter-normalized tuple syntax above with no extra whitespace except a single space after the comma.

### 6.8 Canonical textual renderings

The following textual representations are canonical when used in hashed artifacts:

- `TypeSigRepr` — canonical formatter output for a type or callable signature;
- `PredicateRepr` — canonical formatter output for the supported refinement predicate grammar;
- `DescriptorRepr` — canonical formatter output for capability descriptors.

Hashed artifacts MUST use these canonical renderings when a textual representation is required.

---

### 6.9 Distribution syntax note

Distribution adds no macro syntax and no embedded placement DSL. Placement policies use ordinary struct literal syntax:

```strata
spawn_with_policy(
    Placement {
        region: Region::Exact("us-east"),
        colocation: Colocation::Any,
        load: LoadConstraint::BelowThreshold(0.7_f64),
        capabilities: CapabilityConstraint::Has::<Cap<Gpu>>,
    },
    args,
)
```

Unspecified `Placement` fields default to `Any`.

<a name="strata-v0-16-0-7-identity-hashing-and-compatibility"></a>
## 7. Identity, hashing, and compatibility

Every top-level item has up to four identities.

### 7.1 `symbol`

`symbol` is the source-facing identity, for example:

```strata
pkg::module::name
```

Humans read and import `symbol`.

### 7.2 `ifacehash`

`ifacehash` is the hash of the normalized public contract. It includes:

- item kind;
- visibility;
- normalized public type signature;
- exact effect set;
- may-behavior set;
- explicit determinism assertion, if any;
- explicit constant-time assertion, if any;
- explicit IFC entry-pc bound, if any;
- visible capability requirements;
- visible protocol contracts;
- visible refinement aliases;
- ABI annotations;
- required security profiles.

`ifacehash` is the compatibility identity.

### 7.3 `implhash`

`implhash` is the hash of the normalized typed implementation. It includes:

- normalized typed IR;
- canonicalized local names;
- referenced item hashes;
- local contracts that affect behavior;
- lowered protocol attachments;
- active security-profile annotations that affect semantics.

`implhash` is the implementation identity.

### 7.4 `normhash`

`normhash` is an optional normalization hash used only for semantic diffing and equivalence tooling.

`normhash` MUST NOT be used for linkage, lockfiles, or compatibility.

### 7.5 Compatibility rules

- Renaming an item changes `symbol`, but not necessarily `ifacehash` or `implhash`.
- Changing an implementation without changing its public contract changes `implhash`, but not `ifacehash`.
- Changing the public contract changes both.
- Source imports are always by `symbol`.
- Lockfiles pin dependencies by package identity, `ifacehash`, and artifact hash.
- Exact artifact pinning MAY additionally use `implhash`.

### 7.6 Semantic hashes versus assurance and policy

`ifacehash`, `implhash`, and `normhash` are **semantic** identities.

They MUST be functions only of:

- normalized source declarations relevant to semantics;
- normalized typed IR;
- canonical protocol attachments and callable contracts that affect language-visible behavior.

They MUST NOT depend on:

- trust-policy activation, expiration, signature state, or reviewer identity;
- build/admission policy decisions;
- provenance, attestation, or audit manifests;
- `build_env`, `build_recipe`, or their contents;
- assurance summaries or assurance realizations;
- source-level `trust [...]` clauses.

Source-level `trust [...]` clauses are parsed and preserved, but they are **assurance metadata**, not semantic behavior. They MAY affect build admission, assurance classification, provenance, publication, and attestation. They MUST NOT change semantic hashes.

Two artifacts that differ only in trust/build policy, assurance metadata, assurance realization, publication policy, or attestation state MUST have identical `ifacehash`, `implhash`, and `normhash`.

### 7.7 Hash targets for signed objects

Whenever a signed artifact exists, the spec distinguishes two hash targets:

- **payload hash**: hash of the unsigned Strata artifact envelope encoded as canonical `scbor-v1`;
- **signed-object hash**: hash of the canonical signed container bytes.

Fields carrying these hashes MUST name the target explicitly, using `*_payload_hash` or `*_signed_hash`.

No field named merely `*_hash` may refer ambiguously to either target when a signed form exists.

### 7.8 `typehash`

`typehash` is the archival and wire-compatibility identity of a type declaration.

It is computed as:

```text
SHA-384(
    module_path
    || type_name
    || canonicalized_declaration_tree(
           field_names,
           field_types,
           attributes,
           ordering_metadata
       )
)
```

Rules:

- renaming a field changes `typehash`;
- reordering fields changes `typehash`;
- adding, removing, or changing a field changes `typehash`;
- changing an attribute that affects archival, protocol, layout, authority, or IFC behavior changes `typehash`;
- free-form comments and whitespace do not change `typehash`;
- `typehash` is included in archival prefixes and remote protocol negotiation;
- a wire boundary MUST reject a received archive whose `typehash` does not match the expected type unless an explicit versioned migration path is active under `strata.upgrade.v1`.

`typehash` is distinct from `ifacehash`. Two public interfaces may remain source-compatible while their archival representation changes. Conversely, an internal type may have a `typehash` even when it has no public `ifacehash`.

### 7.9 Node and cluster identities

`NodeId` is the cryptographic identity of one Mantle runtime instance. It is derived from the SHA-384 hash of the node's ML-DSA public key in the canonical node-identity encoding.

`Cluster<Name>` is a phantom-parameterized type naming a bounded set of nodes under a shared cluster root authority.

`Cap<ClusterMember<C>>` proves that the holder is an admitted member of cluster `C` within the capability's validity window and scope.

---

<a name="strata-v0-16-0-8-core-types"></a>
## 8. Core types

### 8.1 Built-in scalars and scalar-like atoms

Built-in machine scalars are:

- `Bool`
- `U8 .. U128`
- `I8 .. I128`
- `F32`
- `F64`
- `Char`
- `Unit`

Built-in opaque scalar-like atoms are:

- `ProcessId`
- `NodeId`
- `TypeHash`

These atoms are not arithmetic types. They are nominal, opaque identity values with scalar-like equality and hashing behavior.

### 8.2 Built-in compounds

- `String`
- `Bytes`
- tuples
- fixed arrays `[T; N]`
- slices `&[T]`
- records
- enums
- `Option<T>`
- `Result<T, E>`
- `LocalPid<P>`
- `RemotePid<P>`
- `Pid<P>`
- wildcard process handles `Pid<_>`
- `Port<Proto>`
- `RemotePort<Proto>`
- `Cap<K>`
- `RawPtr<T>`
- `InitArgs<P>`
- `Archive<T>`
- `Arc<T>`

#### 8.2.1 Built-in cryptographic value types

The following cryptographic value wrappers are built-in nominal types. They are not byte aliases. Raw-byte import, export, parsing, serialization, signing, verification, encapsulation, and decapsulation are available only through checked `std::crypto` APIs and MUST declare `crypto` effects where key material or cryptographic computation is involved.

Normative NIST-standard names are used in new Strata source and artifacts:

- `MlDsaPublicKey<Params = ML_DSA_65>`
- `MlDsaPrivateKey<Params = ML_DSA_65>`
- `MlDsaSignature<Params = ML_DSA_65>`
- `MlKemPublicKey<Params = ML_KEM_768>`
- `MlKemPrivateKey<Params = ML_KEM_768>`
- `MlKemCiphertext<Params = ML_KEM_768>`
- `MlKemSharedSecret<Params = ML_KEM_768>`
- `MlKemKeyExchange<Params = ML_KEM_768>`
- `Sha384`
- `Sha512`

`MlDsaPrivateKey`, `MlKemPrivateKey`, and `MlKemSharedSecret` are secret-bearing values. They are move-only, non-`Copy`, non-`Clone`, non-debug-printable, and zeroized on deterministic destruction unless a target explicitly rejects zeroization support at admission. Equality for secret-bearing values is unavailable except through constant-time checked APIs.

`Sha384` is the canonical 48-byte SHA-384 digest value type. `Sha512` is the canonical 64-byte SHA-512 digest value type. Both are fixed-size digest values, not streaming hash contexts.

Type aliases for the NIST-submission names of these algorithms:

```strata
type DilithiumSignature = MlDsaSignature<ML_DSA_65>;
type DilithiumPublicKey = MlDsaPublicKey<ML_DSA_65>;
type DilithiumPrivateKey = MlDsaPrivateKey<ML_DSA_65>;
type KyberKeyExchange = MlKemKeyExchange<ML_KEM_768>;
```

New normative specifications, manifests, diagnostics, and generated code SHOULD use `MlDsa*` and `MlKem*` names. Toolchains MAY accept `Dilithium*` and `Kyber*` aliases for source compatibility, but canonical semantic artifacts MUST serialize the standard `ML-DSA` and `ML-KEM` identifiers.

### 8.3 Optional-profile types

These exist only when the corresponding profile is enabled:

- `Labeled<T, C, I>` in `ifc`
- `Lease<T>` and `Revoker<T>` in `revocation`
- version-stamped state types and migration handles in `strata.upgrade.v1`

### 8.4 Type properties

- Records and enums are nominal.
- Pattern matching is exhaustive by default.
- Non-exhaustive matches are compile errors.
- `LocalPid<P>` identifies a process instance on the current node.
- `RemotePid<P>` identifies a process instance on another node and carries `(NodeId, ProcessId, TypeHash)` in its archival representation.
- `Pid<P>` is a sum type of `LocalPid<P> | RemotePid<P>`.
- `Pid<_>` is an existential process handle: it denotes some process instance of unknown concrete process type.
- `RawPtr<T>` is an unsafe-only foreign-pointer type. It is valid only in `unsafe` code and FFI signatures.
- `Port<Proto>` identifies a declared component port boundary on the current node.
- `RemotePort<Proto>` identifies a declared component port boundary crossing a node boundary.
- `Archive<T>` is the validated archived representation of a value of type `T`.
- `Arc<T>` is a standard-library shared immutable handle. `Arc<T>` is permitted only when `T: Share` and the handle's mutation surface is absent.
- Protocol checking is boundary-level and static in this specification.

### 8.5 `ProcessId`

`ProcessId` denotes the runtime identity of a single process instance.

Rules:

- `ProcessId` is unique within a node execution epoch;
- `ProcessId` MUST NOT be reused within the same node execution epoch;
- restarting a process always produces a new `ProcessId`, even if the restarted process occupies the same supervisor slot or symbol;
- Mantle MAY reuse underlying identifier values across different node execution epochs, but identities from different epochs MUST NOT be treated as equal within any single artifact set or runtime-visible bookkeeping context;
- `ProcessId` is suitable for equality, hashing, diagnostics, policy bookkeeping, manifests, and runtime metadata;
- the canonical diagnostic rendering of `ProcessId` is stable within Mantle's diagnostic profile and MUST NOT be used as a wire identity without its associated `NodeId`.

### 8.6 `NodeId`, `NodePublicKey`, and `Cluster<Name>`

`NodeId` is the canonical identity of one Mantle node. A node is one Strata runtime instance participating in zero or more clusters.

`NodePublicKey` is the canonical ML-DSA public key used for node identity and cluster membership verification. In the base profile it is a purpose-specific wrapper over `MlDsaPublicKey<ML_DSA_65>`. If a policy admits a stronger ML-DSA parameter set, the node-identity encoding MUST include the algorithm and parameter-set identifier before the public-key bytes are hashed into `NodeId`.

`Cluster<Name>` is a phantom-parameterized cluster identity. `Name` is a const string. The type distinguishes clusters at compile time where the cluster is statically known:

```strata
type Prod = Cluster<"production">;
type Staging = Cluster<"staging">;
```

`Membership<C>` is a runtime-observable membership state for cluster `C`. Holding `Membership<C>` is not authority by itself. Authority is represented by `Cap<ClusterMember<C>>`, `Cap<ClusterAdmin<C>>`, or `Cap<MemberIssuance<C>>`.

### 8.7 `InitArgs<P>`

`InitArgs<P>` is a reserved compiler-known type operator.

For any process type `P`, `InitArgs<P>` denotes the tuple of the parameter types of `P::init` in declaration order.

Rules:

- `InitArgs<P>` MAY appear in user-visible type positions, diagnostics, manifests, and standard-library signatures.
- `InitArgs<P>` is not user-definable.
- `InitArgs<P>` cannot be partially applied or pattern-rewritten by users.
- Changes to the signature of `P::init` change `InitArgs<P>` accordingly.
- Any public contract that mentions `InitArgs<P>` necessarily changes its interface identity when `P::init` changes.

### 8.8 Rationale note on `Pid<P>` and `Port<Proto>`

Per-handle dynamic session-state tracking remains deferred.

The rationale is:

- preserve a simple handle model;
- avoid forcing every message send or port call into a proof obligation;
- keep process and protocol compatibility expressible through type identity, protocol manifests, and archive validation;
- make distribution explicit through handle locality rather than through hidden session-state machinery.

This deferral does not imply runtime neutrality. Mantle remains the normative runtime.

### 8.9 `Pid<_>` core operations

The following are the core-language operations that accept or inspect process handles:

```strata
fn pid_id(pid: Pid<_>) -> ProcessId ! [] ~ [] @pure;
fn pid_alive(pid: Pid<_>) -> Bool ! [] ~ [] @nondet;

fn is_local<P>(pid: &Pid<P>) -> Bool ! [] ~ [] @pure;
fn as_local<P>(pid: Pid<P>) -> Option<LocalPid<P>> ! [] ~ [] @pure;
fn as_remote<P>(pid: Pid<P>) -> Option<RemotePid<P>> ! [] ~ [] @pure;
fn pid_node<P>(pid: &RemotePid<P>) -> NodeId ! [] ~ [] @pure;

fn delegate<K>(cap: Cap<K>, target: LocalPid<_>)
    -> Result<Unit, DelegateError<Cap<K>>> ! [send] ~ [] @nondet;

fn delegate_to_node<K>(cap: Cap<K>, target: RemotePid<_>)
    -> Result<Unit, DelegateToNodeError<Cap<K>>> ! [send, net, crypto] ~ [block] @nondet;

fn transfer_cap<K>(cap: Cap<K>, target: LocalPid<_>)
    -> Result<Unit, TransferError<Cap<K>>> ! [send] ~ [] @nondet;
```

No implicit local/remote dispatch exists. A caller that holds `Pid<P>` MUST inspect locality before selecting a local or remote operation.

### 8.10 `RemotePid<P>` specifics

A `RemotePid<P>` can be constructed only by:

- successful `spawn_remote`;
- successful `spawn_with_policy` or `spawn_anywhere` when the chosen node is remote;
- receipt of a `RemotePid<P>` in a typed message;
- explicit archival validation of a remote handle under an authorized protocol boundary.

Rules:

- `RemotePid<P>` equality compares both `NodeId` and `ProcessId`;
- `RemotePid<P>` archival representation includes `NodeId`, `ProcessId`, and the expected `typehash` for `P`;
- a `RemotePid<P>` outlives the referenced process as a name, not as a liveness guarantee;
- liveness checks are nondeterministic and may race with remote termination;
- sending to a stale `RemotePid<P>` fails through `RemoteSendError`.

### 8.11 `Port<Proto>` and `RemotePort<Proto>` contract

`Port<Proto>` and `RemotePort<Proto>` are opaque in the core language.

Rules:

- the core language defines no raw message operations on either type;
- operational use of interoperable local ports is provided through `strata.port.stub.v1`;
- operational use of interoperable remote ports is provided through `strata.port.remote_stub.v1`;
- `RemotePort<Proto>` stubs MUST expose partition, delivery, ordering, authentication, and archive-validation behavior;
- selected stub profiles and generated stub interface identities MUST be recorded in protocol manifests;
- `stub_profile` is present if and only if `stub_ifacehash` is present;
- both `stub_profile` and `stub_ifacehash` are absent for `unchecked` ports.

<a name="strata-v0-16-0-9-ownership-borrowing-and-resources"></a>
## 9. Ownership, borrowing, and resources

Strata uses move semantics by default.

### 9.1 Core rules

- Values move by default.
- `Copy` values duplicate implicitly.
- Immutable borrows use `&T`.
- Exclusive mutable borrows use `&mut T`.
- Borrows are lexical.
- Borrows cannot cross process boundaries.
- Borrows cannot cross node boundaries.
- Borrows cannot cross component boundaries.
- Borrows cannot cross FFI boundaries.
- Mutable shared state across processes is forbidden.
- Remote pids do not expose borrowed references to remote state.

### 9.2 Marker constraints

Built-in marker constraints are:

- `Copy`
- `Send`
- `Share`
- `Resource`
- `Archive`
- `Eq`
- `Ord`
- `Hash`

`Cap<K>` values are affine by default and are never `Copy`.

Capability kinds MAY opt into `Share` only if their semantics are explicitly declared share-safe.

`Archive` marks types whose values can be serialized into the Strata archival format. Most records, enums, arrays, scalar values, strings, bytes, pids, and capabilities satisfy `Archive` automatically when all contained fields satisfy `Archive`. Types containing borrows, raw pointers, host handles, or non-archival FFI values do not satisfy `Archive` unless wrapped by an explicitly specified archival adapter.

### 9.3 Resource semantics

`Resource` values and `Cap<K>` values are deterministically destroyed at end-of-lifetime unless moved earlier.

There is no tracing-GC semantic model. Mantle uses ownership lowering, deterministic destruction, arenas, regions, and explicit reference-counted immutable sharing where required. Observable release semantics MUST match source semantics.

`Arc<T>` is the standard shared immutable handle. It is valid only for `T: Share`. Interior mutability through `Arc<T>` is not part of safe Strata.

Cyclic data structures MUST be modeled as process communication, explicit graph indices inside an owned arena, or other forms that preserve deterministic ownership of the arena root.

### 9.4 Fallible ownership transfer

Any operation that consumes a non-`Copy` value and can fail before commit MUST follow commit-or-return semantics:

- on success, ownership transfer is committed;
- on failure, ownership of the consumed value is returned in the error path.

This rule is normative for all fallible move-taking APIs, including local send, remote send, delegation, transfer, local spawn, remote spawn, archival validation that consumes buffers, and upgrade migration.

### 9.5 Successful-transfer point

Once an authority-bearing message, capability payload, archived value, or init-argument bundle has been accepted by the runtime or callee, ownership has left the sender and MUST NOT be rolled back, even if the sender panics immediately afterward.

<a name="strata-v0-16-0-10-refinement-fragment-and-descriptor-algebra"></a>
## 10. Refinement fragment and descriptor algebra

Strata supports a deliberately small, decidable refinement fragment over ordinary data and authority descriptors.

### 10.1 Supported refinement fragment

This specification supports:

- quantifier-free integer predicates;
- finite-set membership and subset checks;
- exact string match;
- string and path prefix checks;
- enum-tag predicates;
- exact hostname match;
- finite hostname-set membership;
- exact port match;
- finite port-set membership;
- bounded integer ranges.

If a predicate or descriptor comparison falls outside the supported fragment, compilation fails.

### 10.2 Predicate grammar

The canonical predicate grammar for `PredicateRepr` is:

```ebnf
Predicate ::= OrExpr
OrExpr    ::= AndExpr ("||" AndExpr)*
AndExpr   ::= RelExpr ("&&" RelExpr)*
RelExpr   ::= AddExpr RelOp AddExpr
            | "!" RelExpr
            | "(" Predicate ")"
RelOp     ::= "==" | "!=" | "<" | "<=" | ">" | ">=" | "in" | "subset_of" | "starts_with"
AddExpr   ::= Atom (("+" | "-") Atom)*
Atom      ::= IntLit | StringLit | Ident | CallExpr
```

Only productions reducible to the supported refinement fragment are legal.

### 10.3 Data refinement aliases

Examples:

```strata
type Port = U16 where self > 0_u16;
type NonEmptyBytes = Bytes where len(self) > 0_u64;
type LogPath = String where starts_with(self, "/var/log/myapp/");
```

### 10.4 Authority descriptors

Capability values are opaque runtime handles paired with type-level authority descriptors.

The compiler reasons over descriptors, never by inspecting runtime capability payloads.

Examples:

```strata
type LogDir = Cap<FsRead<{"/var/log/myapp/"}>>;
type ApiDial = Cap<NetDial<{"api.example.com"}, {443_u16}>>;
type Stdout = Cap<StdioWrite<{stdout}>>;
type SpawnWorkers = Cap<Spawn<{Worker}>>;
```

### 10.5 Descriptor grammar

The canonical descriptor grammar for `DescriptorRepr` is:

```ebnf
Descriptor ::= KindName "<" DescriptorArgs? ">"
DescriptorArgs ::= DescriptorArg ("," DescriptorArg)*
DescriptorArg ::= SetLiteral | IntLit | StringLit | Ident
SetLiteral ::= "{" SetItems? "}"
SetItems ::= SetItem ("," SetItem)*
SetItem ::= IntLit | StringLit | Ident
```

### 10.6 Narrowing relation

Each descriptor domain defines a decidable narrowing relation `⊑`.

Examples:

- exact path `⊑` containing path prefix;
- finite set `A ⊑ B` iff `A ⊆ B`;
- exact host `⊑` host set containing that host;
- exact port `⊑` port set containing that port;
- single process type `⊑` process set containing that type.

Attenuation requires proving `new_descriptor ⊑ old_descriptor`.

### 10.7 User-defined capability kinds

User-defined capability kinds MAY be parameterized by descriptors expressible in the supported fragment.

If a user-defined capability kind does not declare a narrowing relation, descriptor comparison is exact equality only.

### 10.8 Distribution authority examples

Examples:

```strata
type ProductionMembership = Cap<ClusterMember<"production">>;
type HubAdmin = Cap<ClusterAdmin<"hub">>;
type HubIssuer = Cap<MemberIssuance<"hub">>;
type HubToSpoke = Cap<CrossCluster<"hub", "spoke-east-1">>;
type GpuSpawner = Cap<NodeSpawn<GpuPlacement>>;
```

Narrowing rules for distribution descriptors include:

- narrower membership scope `⊑` broader membership scope when every permitted node, role, region, and capability class in the narrower scope is contained in the broader scope;
- narrower `NodeSpawn<PlacementA> ⊑ NodeSpawn<PlacementB>` when `PlacementA` is at least as restrictive as `PlacementB` for every placement dimension;
- `CrossCluster<From, To>` descriptors narrow only by attenuation terms, validity windows, IFC-flow restrictions, and permitted operation sets; the source and destination cluster names must match exactly.

Strictest-mode-wins applies to all capability delegations. Delegating weaker than received is a compile-time error when statically provable and a runtime admission failure otherwise.

---

<a name="strata-v0-16-0-11-capabilities-and-authority-lifecycle"></a>
## 11. Capabilities and authority lifecycle

Strata enforces no ambient authority.

### 11.1 Rule

External authority may enter only through:

- explicit capability parameters;
- explicit component imports;
- explicit supervisor-owned lexical child declarations;
- membership capabilities issued by a trusted cluster authority;
- cryptographically attested cross-cluster delegations.

Nothing else grants authority. Cluster membership discovery is never ambient. Remote spawn authority is never implied by network reachability.

### 11.2 Built-in capability kinds

This specification defines these built-in kinds:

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
- `NodeSpawn<Placement>`
- `ClusterMember<C>`
- `ClusterAdmin<C>`
- `MemberIssuance<C>`
- `CrossCluster<From, To>`

When `ifc` is enabled:

- `Declassify<FromConf, ToConf>`
- `Endorse<FromInt, ToInt>`

### 11.3 `Derivable`

`Derivable` is a per-kind marker controlling whether `derive` is legal.

Built-in kinds with `Derivable` are:

- `FsRead`
- `FsWrite`
- `NetDial`
- `NetListen`
- `EnvRead`
- `ArgsRead`
- `StdioRead`
- `StdioWrite`
- `ClockRead`
- `RngRead`
- `ClusterMember`

Built-in kinds without `Derivable` are:

- `Spawn`
- `NodeSpawn`
- `ClusterAdmin`
- `MemberIssuance`
- `CrossCluster`
- `Declassify`
- `Endorse`

User-defined capability kinds opt in to `Derivable` explicitly.

### 11.4 Capability operations

Strata distinguishes local authority operations, remote authority operations, membership operations, and cross-cluster operations.

**Attenuate**

Consumes a capability and returns a narrower one.

```strata
fn attenuate<K1, K2>(cap: Cap<K1>) -> Cap<K2>
where K2 ⊑ K1;
```

**Derive**

Produces a new narrower capability while retaining the broader source.

```strata
fn derive<K1, K2>(cap: &Cap<K1>) -> Cap<K2>
where K1: Derivable, K2 ⊑ K1;
```

**Delegate locally**

Transfers ownership to another local process.

```strata
fn delegate<K>(cap: Cap<K>, target: LocalPid<_>)
    -> Result<Unit, DelegateError<Cap<K>>>
    ! [send] ~ [] @nondet;
```

**Delegate to a remote node**

Transfers ownership to a remote process through archival serialization and cryptographic transport.

```strata
fn delegate_to_node<K>(cap: Cap<K>, target: RemotePid<_>)
    -> Result<Unit, DelegateToNodeError<Cap<K>>>
    ! [send, net, crypto] ~ [block] @nondet;
```

Remote delegation requires:

- `K: Archive` or a specified capability-token archival form;
- an authenticated remote node in the same cluster unless a valid `Cap<CrossCluster<From, To>>` authorizes federation;
- validation that the target process may receive `K`;
- commit-or-return semantics until the remote runtime accepts the delegated capability.

**Lease**

Available with the `revocation` profile.

```strata
fn issue_lease<K>(cap: Cap<K>) -> (Lease<Cap<K>>, Revoker<Cap<K>>);
```

### 11.5 Capability borrowing

Borrowing a capability permits temporary use without transfer.

Borrowing does not create a new handle.

If a broader capability must be retained while granting a narrower one, code MUST use `derive`, not plain borrowing.

Capability borrows cannot cross node boundaries. Remote use requires explicit delegation or transfer to a remote process.

### 11.6 Spawn authority

Process creation is authority-bearing.

Rules:

- dynamic local spawning outside a supervisor requires `Cap<Spawn<{P,...}>>`;
- dynamic remote spawning requires `Cap<NodeSpawn<Placement>>` and valid cluster membership;
- a `supervise` block grants lexical authority only for the child declarations named inside it;
- static child declarations do not imply general process creation authority;
- resource quotas for dynamic children are policy-level and supervisor-level concerns unless represented by a descriptor explicitly admitted by policy.

Every spawn site is classified for audit and query purposes. The canonical `spawn_kind` values are:

- `lexical_supervisor_child` — a statically declared child inside a `supervise` block;
- `dynamic_local` — an ad-hoc local `spawn` that consumes or proves `Cap<Spawn<...>>`;
- `dynamic_remote` — an ad-hoc remote spawn that consumes or proves node-spawn and cluster-membership authority;
- `simple_one_for_one_dynamic` — a dynamic child created from a supervisor template;
- `distributed_supervisor_remote_child` — a remote child created by a distributed supervisor plan; and
- `upgrade_orchestration_spawn` — a process creation site introduced by the upgrade profile's orchestration plan.

A toolchain MUST NOT collapse structural supervisor authority and ad-hoc spawn authority in authority manifests, semantic queries, or diagnostics. A spawn site whose classification cannot be reconstructed from the accepted source and generated supervisor plan MUST be reported as a diagnostic rather than silently treated as ordinary dynamic spawn.

### 11.7 Authority summaries

The compiler emits authority summaries recording:

- required capabilities;
- returned or otherwise escaping capabilities;
- capabilities delegated to child processes;
- cross-node delegation sites;
- cross-cluster delegation sites;
- membership issuance sites;
- remote spawn sites;
- spawn-site entries classified by `spawn_kind`, locality, supervisor ownership, and required capability kind;
- attenuation sites;
- derivation sites;
- declassification and endorsement sites when `ifc` is enabled;
- component-level exported authority surface.

### 11.8 Lease metadata

`Lease<T>` has mandatory metadata:

```strata
type Lease<T> with {
    validity_window: Duration,
    max_uses: Option<U32>,
    liveness_policy: LivenessPolicy,
};

enum LivenessPolicy {
    None,
    Heartbeat { timeout: Duration },
    ActiveRenewal,
}
```

Defaults:

- `validity_window` is policy-defined when omitted;
- `max_uses` defaults to `None`;
- `liveness_policy` defaults to `Heartbeat { timeout: Duration::seconds(30) }`.

`LivenessPolicy::None` is an explicit partition-tolerant choice. `ActiveRenewal` requires the issuer or lease service to confirm current validity before each use.

Delegation and attenuation obey strictest-mode-wins across validity windows, max-use limits, liveness policies, IFC restrictions, and operation sets.

### 11.9 Revocation modes

```strata
enum RevocationMode {
    LocalOnly,
    ClusterPropagating,
}
```

`LocalOnly` is the default. It invalidates future local uses known to the issuing runtime.

`ClusterPropagating` attempts revocation propagation across the holder's cluster using version-vector tracking. It returns a token:

```strata
type RevocationToken;

impl RevocationToken {
    fn acknowledged_by(&self) -> Set<NodeId> ! [] ~ [] @nondet;
    fn outstanding(&self) -> Set<NodeId> ! [] ~ [] @nondet;
    fn unreachable(&self) -> Set<NodeId> ! [] ~ [] @nondet;
    fn wait_until_propagated(&self, timeout: Duration)
        -> Result<Unit, PropagationTimeout>
        ! [clock] ~ [block] @nondet;
}

The method surface above is normative. Standard-library adapter functions MAY expose equivalent free-function forms, but diagnostics and generated documentation SHOULD render the method names `acknowledged_by`, `outstanding`, `unreachable`, and `wait_until_propagated`.

fn revoke_with_token<K>(revoker: Revoker<Cap<K>>, mode: RevocationMode)
    -> Result<RevocationToken, RevocationError>
    ! [send, net] ~ [] @nondet;
```

Revocation affects future uses only. It does not retroactively cancel already-completed operations.

### 11.10 Membership capability lifecycle

Cluster root authority SHOULD be held offline. Day-to-day issuance is performed by delegated member-issuance authority.

```strata
fn delegate_issuance<C>(
    admin: Cap<ClusterAdmin<C>>,
    scope_limits: MembershipScopeLimits,
    validity: Duration,
) -> Result<Cap<MemberIssuance<C>>, DelegationError>;

fn issue_member<C>(
    issuer: Cap<MemberIssuance<C>>,
    target_pubkey: NodePublicKey,
    scope: MembershipScope,
    validity: Duration,
) -> Result<Cap<ClusterMember<C>>, IssuanceError>;

fn renew_member<C>(
    issuer: Cap<MemberIssuance<C>>,
    existing: Cap<ClusterMember<C>>,
    new_validity: Duration,
) -> Result<Cap<ClusterMember<C>>, RenewalError>;

fn revoke_member<C>(
    issuer: Cap<MemberIssuance<C>>,
    target: NodePublicKey,
) -> Result<RevocationToken, RevocationError>;

fn attenuate_membership<C>(
    member: Cap<ClusterMember<C>>,
    narrower_scope: MembershipScope,
) -> Result<Cap<ClusterMember<C>>, AttenuationError>;
```

`Cap<ClusterAdmin<C>>` is not derivable. `Cap<MemberIssuance<C>>` is delegated explicitly with scope and validity bounds. `Cap<ClusterMember<C>>` is derivable only by attenuation.

### 11.11 Cross-cluster federation patterns

The base language supports cross-cluster delegation. Federated cross-cluster spawn and supervision require `strata.dist.federation.v1`.

All issuance shapes produce the same resulting capability type: `Cap<CrossCluster<From, To>>`.

```strata
fn issue_cross_cluster_to<From, To>(
    admin: Cap<ClusterAdmin<From>>,
    target_pubkey: NodePublicKey,
    attenuation: CrossClusterAttenuation,
    validity: Duration,
) -> Result<Cap<CrossCluster<From, To>>, IssuanceError>;

fn establish_cross_cluster<A, B>(
    admin_a: Cap<ClusterAdmin<A>>,
    admin_b: Cap<ClusterAdmin<B>>,
    terms: CrossClusterTerms,
) -> Result<Cap<CrossCluster<A, B>>, EstablishError>;

fn invite_cluster<From>(
    admin: Cap<ClusterAdmin<From>>,
    target_cluster_name: String,
    terms: CrossClusterTerms,
) -> Result<CrossClusterInvitation<From>, InvitationError>;

fn accept_invitation<To>(
    admin: Cap<ClusterAdmin<To>>,
    invitation: CrossClusterInvitation<_>,
) -> Result<Cap<CrossCluster<_, To>>, AcceptanceError>;
```

A `CrossCluster` capability may be attenuated by validity window, operation set, destination scope, permitted protocol families, and IFC-label flow restrictions.

<a name="strata-v0-16-0-12-error-model"></a>
## 12. Error model

Strata has no exceptions.

### 12.1 Domain failure

Represented with `Result<T, E>` or `Option<T>`.

This is the normal path for expected failure.

Cross-node operations use richer error types that surface network-specific and authority-specific failure modes in the type.

```strata
enum RemoteSendError<M> {
    NodeUnreachable(M),
    NodePartitioned(M),
    NodeStopped(M),
    RemoteStopped(M),
    RemoteCrashed(M),
    MailboxClosed(M),
    Full(M),
    ProtocolMismatch(M),
    AuthorityDenied(M),
    Timeout(M),
}

enum RemoteSpawnError<A> {
    NodeUnreachable(A),
    NodePartitioned(A),
    NoSuitableNode(A),
    AuthorityDenied(A),
    RemoteExhausted(A),
    BackendUnavailable(A),
    ProtocolMismatch(A),
}

struct PartitionDetected {
    observed_by: NodeId,
    unreachable: Set<NodeId>,
    suspected_partition_id: Option<Sha384>,
}

enum ReconcileError {
    MissingCausalityContext,
    ConflictingSupervisorEvents,
    StateUnavailable,
    HandlerPanic,
    Timeout,
    AuthorityDenied,
}

enum CrossClusterError<T> {
    PartitionDetected(T, PartitionDetected),
    SourceClusterNotAdmitted(T),
    DestinationClusterNotAdmitted(T),
    CrossClusterAuthorityDenied(T),
    CryptoPolicyMismatch(T),
    ArchiveCompatibilityFailure(T),
    ProtocolMismatch(T),
    Timeout(T),
    ReconcileFailed(T, ReconcileError),
}
```

`PartitionDetected`, `ReconcileError`, and `CrossClusterError<T>` are named standard error types. Cross-cluster APIs MAY define narrower domain-specific errors, but those errors MUST preserve equivalent partition, reconciliation, authority, crypto-policy, archive-compatibility, protocol, timeout, and transfer-status information.

Move-taking distribution errors MUST carry the moved value or init-argument bundle unless the operation reached the successful-transfer point.

### 12.2 Panic

Represented as a may-behavior.

A panic:

- aborts the current function activation;
- unwinds or traps according to the Mantle target policy;
- terminates the current process if it escapes a `step`;
- never causes automatic replay of the interrupted operation.

### 12.3 Divergence

Represented as a may-behavior.

A diverging callable may not terminate.

Non-progress detection on a remote process is handled by that process's node. The calling node observes only remote liveness, timeout, partition, and protocol outcomes exposed by typed operations.

### 12.4 Standard-library rule

Operations that are partial in other languages MUST expose checked APIs returning `Option` or `Result`.

Unchecked variants MUST explicitly declare `panic`.

Operations that cross nodes MUST expose their network, partition, protocol, timeout, authority, and remote-lifecycle failure modes explicitly in their return types.

<a name="strata-v0-16-0-13-effects-may-behaviors-and-determinism"></a>
## 13. Effects, may-behaviors, and determinism

Strata separates exact operational effects from may-behaviors.

### 13.1 Syntax

```strata
fn name(arg1: T1, arg2: T2) -> R ! [effect1, effect2] ~ [behavior1, behavior2]
```

### 13.2 Exact operational effects

Exact effects are:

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

Rules:

- exact effects are exact;
- missing an exact effect is a type error;
- declaring an unused exact effect is also a type error;
- effect order is canonicalized;
- effect polymorphism is explicit;
- every dynamic allocation that requests runtime-managed storage has `alloc`;
- every cross-node operation has `net`;
- every cross-node operation requiring cluster authority has `dist`;
- every operation using cryptographic key material has `crypto`.

#### 13.2.1 Allocation effect

`alloc` is the exact operational effect for dynamic allocation and runtime-managed storage requests.

A callable produces `alloc` when it may:

- allocate heap-backed storage;
- grow a heap object, dynamically sized value, string, byte buffer, vector, map, queue, mailbox buffer, or other runtime-managed container;
- create or grow an arena, region, slab, pool, reference-counted allocation, `Arc<T>`, or runtime-managed shared immutable object;
- allocate a process, timer, port buffer, driver handle, capability-table entry, archive buffer, or other runtime-managed resource table entry;
- request storage from a runtime allocator, component host, sandbox host, foreign allocator, or allocation driver; or
- run generated code whose storage demand is not proven to be fixed-frame, stack-local, or caller-provided.

Stack allocation, static allocation, and compiler-proven fixed-frame storage do not produce `alloc`. Moving, borrowing, or reusing caller-provided storage does not produce `alloc` unless the operation may request additional runtime-managed storage.

A callable that may allocate dynamically MUST declare `alloc`. A callable that declares `alloc` but performs no dynamic allocation is rejected as an unused exact effect. The compiler MAY erase allocation operations during optimization only when the erased operation no longer requests runtime-managed storage and all source-visible behavior, destruction behavior, failure behavior, safepoint behavior, effect summaries, and semantic hashes remain valid for the accepted build graph.

Allocation failure is a runtime-visible resource outcome. A Strata API that may expose allocation failure MUST report it through a checked result, a typed runtime failure surface, process abnormal termination, or another source-visible failure path admitted by the API contract. Safe Strata code MUST NOT observe undefined behavior from allocation failure.

If a migration function, generated stub, archive codec, protocol adapter, capability transformation, or hot-upgrade path requires dynamic allocation, the corresponding callable or generated boundary MUST carry `alloc` unless the toolchain proves that all storage is fixed-frame or caller-provided.

### 13.3 May-behaviors

May-behaviors are:

- `panic`
- `div`
- `block`

Rules:

- absence means the compiler proved absence within the supported analysis model;
- presence means the callable may exhibit that behavior;
- over-approximation is allowed for may-behaviors;
- a callable that declares a may-behavior the compiler proves absent is valid but imprecise;
- a toolchain MUST emit a stable precision diagnostic for provable may-behavior overdeclaration unless the active diagnostic profile suppresses precision diagnostics;
- build/admission policy MAY promote may-behavior overdeclaration diagnostics to errors for high-assurance builds;
- cross-node operations may declare `block` for acknowledgment, partition detection, remote capacity, or transport progress.

### 13.4 Determinism classes

- `pure`
- `det`
- `nondet`

### 13.5 Inferred determinism summary

Every callable receives an inferred determinism summary containing:

- class;
- source set.

Possible source labels are:

- `clock`
- `rng`
- `env`
- `args`
- `stdio_read`
- `fs_observation`
- `net_observation`
- `dist_observation`
- `crypto_rng`
- `ffi`
- `scheduler`
- `external_message`
- `unknown`

The canonical source order for determinism source arrays is the order listed above.

A callable whose asserted determinism class or asserted source set is weaker than the compiler-inferred summary is valid but imprecise. A toolchain MUST emit a stable precision diagnostic for determinism-class imprecision or determinism-source overdeclaration unless the active diagnostic profile suppresses precision diagnostics. A build/admission policy MAY promote such diagnostics to errors.

#### 13.5.1 Filesystem observation source

`fs_observation` means the callable's language-visible behavior may depend on pre-existing filesystem state rather than solely on explicit inputs and state created by the callable before observation.

A callable that performs an `fs` exact effect does not automatically acquire `fs_observation`. It acquires `fs_observation` when a filesystem operation returns, branches on, records, hashes, serializes, or otherwise makes language-visible any of the following:

- file or directory contents;
- metadata, including size, timestamps, permissions, ownership, link count, device identity, file kind, or equivalent host metadata;
- directory entries or enumeration order;
- path existence or non-existence;
- symlink, junction, alias, mount, or path-resolution state;
- filesystem permission state;
- filesystem capacity, quota, mount, device, or availability state;
- failure classifications whose selected variant depends on pre-existing filesystem state.

A write-only filesystem operation that commits caller-supplied bytes or metadata and does not expose pre-existing filesystem state, including state-dependent failure classification, may have the `fs` exact effect without `fs_observation`.

A callable that observes a file value supplied as an explicit immutable input need not acquire `fs_observation` merely because that value originally came from a file. The source is attached to the callable that performed or modeled the observation.

Toolchains MUST distinguish `fs` from `fs_observation` in determinism summaries, semantic manifests, semantic diffs, semantic edit plans, diagnostics, and query results. Mantle v0.12.0 defines the runtime-side filesystem-driver classification obligations that make this distinction observable at effect boundaries.

### 13.6 Meaning

`pure` means:

- no exact operational effects;
- no may-behaviors;
- same explicit inputs produce the same result.

`det` means:

- behavior is determined by explicit inputs;
- explicit borrowed and owned state;
- and state reachable through explicit capabilities and typed runtime handles;
- with no dependence on undeclared entropy, time, ambient state, filesystem observation, network observation, cluster state, or unmodeled observation sources.

`nondet` means behavior may vary for the same explicit inputs because it depends on one or more determinism sources above.

### 13.7 Scheduler-observable nondeterminism

A callable depends on `scheduler` when that dependence can change return values, error selection, or other language-visible state because of relative ordering among independently enabled events not totally ordered by the language, including:

- message arrival order from different senders;
- readiness ordering among multiple enabled operations;
- race windows across distinct processes;
- blocking progress dependent on receiver readiness or scheduler progress;
- partition-detection races;
- remote acknowledgment races.

Mantle defines the runtime-side scheduler and interruption model. A paired runtime MAY use cooperative, preemptive, or hybrid scheduling so long as it preserves this observable nondeterminism model and its declared runtime obligations.

### 13.8 External-message nondeterminism

A callable or process behavior depends on `external_message` when its language-visible result, state transition, emitted effects, or later process behavior depends on the contents of messages received from another process, node, component, port, runtime driver, or external event source and those message contents are not deterministically derivable from the callable's explicit inputs and modeled state.

`external_message` is distinct from `scheduler`. `scheduler` accounts for relative ordering, readiness, and race selection among independently enabled events. `external_message` accounts for the message payload stream itself. A process replay that needs to reproduce mailbox-driven behavior may therefore need to capture both message ordering and message contents.

The compiler MAY omit `external_message` for a step function only when the message value is an explicit modeled input of the replay boundary or when the task, harness, or policy declares the message stream fixed by construction. Otherwise, replay-sensitive summaries and semantic queries MUST include `external_message` whenever received message contents contribute to behavior.

Mantle defines the runtime-side message-observation and event-stream capture obligations that make this source replayable at runtime boundaries.

### 13.9 Blocking-send clarification

Wall-clock delay alone is not a determinism source.

A blocking local or remote send is classified `@nondet` only when receiver readiness, partition state, timeout, or scheduler progress may change return status or other language-visible state.

### 13.10 Effect-versus-source asymmetry note

`stdio_write` is an exact effect but not a determinism source because it is an observable side effect without injecting external data into the computation.

`stdio_read` is both an exact effect and a determinism source because it injects external data.

`fs` is an exact effect whenever filesystem authority is exercised. `fs_observation` is a determinism source only when pre-existing filesystem state or filesystem-state-dependent failure classification contributes to a language-visible result.

`crypto` is an exact effect when key material is used. It is a determinism source only when cryptographic randomness or external cryptographic state contributes to the result.

`send` and mailbox delivery are exact effects or process-runtime events, but message payload content is represented as `external_message` only when the payload stream is outside the deterministic replay boundary.

<a name="strata-v0-16-0-14-unsafe-trust-claims-assurance-and-policy"></a>
## 14. Unsafe, trust claims, assurance, and policy

Unsafe is a trust boundary, not an effect.

### 14.1 Unsafe forms

This specification defines:

- `unsafe fn`
- `unsafe extern`
- `unsafe { ... }`

### 14.2 Rules

- `unsafe fn` declares caller obligations the compiler does not verify;
- `unsafe extern` is required for foreign declarations;
- `unsafe {}` is the local block where unsafe obligations are discharged;
- safe wrappers MAY encapsulate unsafe internals;
- unsafe code does not automatically infect callers if wrapped safely.

### 14.3 Trust claims are assurance metadata

A `trust [...]` clause lists reviewed claims the compiler itself cannot prove.

Trust claims are **assurance metadata**, not semantic behavior.

Therefore:

- source-level trust clauses MUST be preserved in source and assurance artifacts;
- trust clauses and their activation state MUST NOT affect `ifacehash`, `implhash`, or `normhash`;
- trust and build policies affect only admission, assurance status, publication, provenance, and attestation artifacts.

### 14.4 Trust claims

Any declaration MAY carry a `trust [...]` clause.

Standard claim atoms are:

- `ffi_contract`
- `abi_sound`
- `deterministic`
- `constant_time`
- `side_effect_free`

Toolchains MAY add target-scoped claim atoms under a namespaced form such as `vendor.claim`.


### 14.5 Trust policies

Trust policies are build artifacts, not source declarations.

A trust claim is not active merely because it appears in source.

A trust claim becomes active only when matched by a valid trust policy artifact that:

- names the target `symbol`;
- matches the target `implhash`;
- includes the claimed property;
- is in scope for the current build;
- is not expired;
- passes authenticity verification under a recognized authentication profile.

If a required claim is inactive, compilation fails.

The default portable trust-policy authentication profile is:

```text
strata.trust.ml_dsa_scbor.v1
```

Under this profile:

- the trust-policy payload is encoded as `scbor-v1`;
- the payload is wrapped in an **untagged** `ML-DSA signed object`;
- the protected header MUST include `alg` and `kid`;
- the mandatory-to-implement algorithm is `ML-DSA-65`;
- detached payloads are not used;
- verification covers the exact canonical bytes of the policy payload.

The trust-policy payload MUST declare its `auth_profile_id`. Verifiers MUST reject a policy when the payload-declared profile and the signed-wrapper profile disagree.

Toolchains MAY support additional authentication profiles. Trust policies are **not portable by default** across toolchains unless they use a mutually understood authentication profile.

Toolchains MAY additionally implement the optional external-ingress signing profile:

```text
strata.signing.transition.v1
```

This profile permits verification of Ed25519/COSE-signed artifacts that originate outside the Strata trust domain, only when all of the following hold:

- the profile is explicitly enabled by build policy;
- the artifact is admitted as an external input and never as a native Strata artifact;
- the verifier records both the external signed-object hash and the ML-DSA signed-object hash produced at admission in provenance;
- admission into the Strata trust domain re-signs the artifact or reference bundle with `strata.trust.ml_dsa_scbor.v1`, `strata.build_policy.ml_dsa_scbor.v1`, or another explicitly admitted ML-DSA-based profile.

`strata.signing.transition.v1` is disabled by default and MUST NOT be treated as a portable default profile.


### 14.6 Build/admission policies

Build/admission policies govern deployment or build-time acceptance constraints such as:

- required security profiles;
- whether `unchecked` ports are forbidden;
- whether active trust claims are allowed;
- whether unsafe usage is allowed;
- whether `checked_only` constant-time is required;
- whether reproducible mode is mandatory;
- whether `strata.signing.transition.v1` may admit externally-originated Ed25519/COSE-signed inputs;
- whether host-dependent FFI is allowed;
- whether IFC-sensitive code may use operational effects outside trusted adapters;
- whether publication of local build artifacts is permitted and in what form.

The default portable build-policy authentication profile is:

```text
strata.build_policy.ml_dsa_scbor.v1
```

It uses the same signing and verification requirements as the portable trust-policy profile, applied to the canonical build-policy payload.

The build-policy payload MUST declare its `auth_profile_id`. Verifiers MUST reject a build policy when the payload-declared profile and the signed-wrapper profile disagree.

Toolchains MAY support additional authentication profiles. Build policies are **not portable by default** across toolchains unless they use a mutually understood authentication profile.


### 14.7 Assurance summary versus realization

For every callable and component boundary, the compiler emits:

- an **assurance summary**; and
- an **assurance realization**.

**Assurance summaries** are code-derived only. They record:

- declared trust claims;
- potential direct and transitive claim dependencies;
- declared or inferred IFC adapter role;
- source-declared constant-time mode, if any.

Assurance summaries MUST NOT depend on active trust policy, active build policy, reviewer identity, or signature state.

**Assurance realizations** are build-scoped. They record:

- the trust-policy payload hashes active in the build;
- the trust-policy signed-object hashes active in the build;
- the build-policy payload hashes active in the build;
- the build-policy signed-object hashes active in the build;
- active trust claims;
- whether the item is trust-dependent in this build;
- the effective constant-time assurance class in this build;
- the complete activation-edge set that justifies that class.

A callable is **trust-dependent** in a build if either:

- it directly relies on one or more active trust claims; or
- it transitively depends on a callable, foreign declaration, intrinsic, or adapter that relies on one or more active trust claims.

For constant-time code:

- a callable has assurance class `checked` only if it satisfies the checked constant-time rules and every constant-time dependency is also `checked`;
- a callable has assurance class `trusted` if it directly or transitively depends on any active `constant_time` trust claim or on any callable already classified `trusted`;
- a source-level annotation `@constant_time(trusted)` states that the callable permits a trusted realization path, but the **effective** class is determined only by the assurance realization for the current build.

Switching from one policy set to another MAY change assurance realization contents. It MUST NOT change the assurance summary or any semantic hash.

All activation edges that are active in a build MUST be recorded. Realizations MUST NOT record only a minimal subset when multiple justifications are active.

Formally: for every tuple `(source_symbol, source_implhash, claim_atom, activating_policy_id, activating_policy_payload_hash, activating_policy_signed_hash)` that is both reachable via the transitive-dependency closure from the realization entry's symbol and contributing to that entry's `trust_active` set or `effective_constant_time_assurance` class, exactly one `ClaimActivationEntry` MUST appear in that entry's `activation_edges`. Realizations MUST NOT elide redundant edges, MUST NOT merge distinct `(source_symbol, source_implhash)` origins into a single entry, and MUST NOT record edges that are not contributing to the entry's effective assurance.

### 14.8 Trusted adapters


A **trusted adapter** is a callable or component boundary wrapper recorded in the assurance summary with adapter role:

- `input`
- `output`
- `mapping`

Trusted adapters convert external or unlabeled values into labeled values, or vice versa, by:

- using explicit `endorse` / `declassify` operations; or
- depending on active reviewed trust claims.

### 14.9 Unsafe audit

Every successful build emits an unsafe audit artifact listing:

- all `unsafe fn`;
- all `unsafe extern`;
- all `unsafe {}` blocks;
- all raw pointer operations;
- all active and inactive trust claims;
- transitive unsafe dependencies;
- public APIs whose safety depends on extra conditions.

### 14.10 Cross-node and cryptographic assurance

Assurance summaries and unsafe audits MUST record:

- cross-node authority use;
- cross-cluster adapter use;
- membership issuance and renewal sites;
- post-quantum signing and verification obligations;
- archive-validation trust boundaries;
- unsafe code reachable from transport, serialization, cryptography, and FFI boundaries.

A trusted adapter may cross a component, node, or cluster boundary. Cross-cluster adapters are always trusted-adapter candidates because they may map authority, IFC labels, protocol regimes, and operational policy between separately administered clusters.

Trust claims involving cryptography MUST name the primitive family and version. A generic `constant_time` or `deterministic` trust claim is insufficient for admitting cryptographic implementation code under a policy that requires primitive-specific review.

---

<a name="strata-v0-16-0-15-processes-ports-messaging-spawns-and-supervision"></a>
## 15. Processes, ports, messaging, spawns, and supervision

Processes are first-class, isolated, supervised, and location-explicit.

### 15.1 Process definition

A process defines:

- state type;
- message type;
- mailbox policy;
- `init`;
- `step`.

The same `proc` declaration can execute locally or remotely. Placement is decided at spawn time, not declaration time.

```strata
proc Worker mailbox bounded(1024_u32) {
    type State = WorkerState;
    type Msg = WorkerMsg;

    fn init(cfg: WorkerCfg)
        -> WorkerState
        ! [] ~ [] @det;

    fn step(state: WorkerState, msg: WorkerMsg)
        -> ProcResult<WorkerState>
        ! [send] ~ [panic] @nondet;
}
```

### 15.2 `ProcResult`

```strata
enum ProcResult<S> {
    Continue(S),
    Stop(ExitReason),
}
```

### 15.3 Mailbox policy

Mailbox policies are:

- `bounded(N)`
- `unbounded`

Mailbox policy semantics apply identically to local and remote mailboxes. The difference is where the mailbox lives and which error type reports send failure.

### 15.4 Local send semantics

Canonical local API:

```strata
fn send_local<P>(pid: LocalPid<P>, msg: P::Msg)
    -> Result<Unit, SendError<P::Msg>>
    ! [send] ~ [] @nondet;
```

The surface alias `send` is permitted only when its argument type is statically `LocalPid<P>`:

```strata
fn send<P>(pid: LocalPid<P>, msg: P::Msg)
    -> Result<Unit, SendError<P::Msg>>
    ! [send] ~ [] @nondet;
```

`SendError<M>` MUST carry the original message `M`.

Rules for a single node:

- the runtime owns the mailbox;
- user code does not call raw `receive`;
- one process handles one message at a time;
- messages from the same sender to the same receiver preserve send order;
- no total order exists across different senders;
- `send_local` returning `Ok` means the message has been accepted into the receiver's mailbox;
- local delivery is at-most-once;
- `bounded` mailboxes may reject with `SendError::Full(msg)`;
- closed or terminated targets reject with one of:
  - `SendError::Stopped(msg)` — receiver terminated normally by returning `ProcResult::Stop` from `step`;
  - `SendError::Crashed(msg)` — receiver terminated abnormally via panic, divergence, watchdog termination, or runtime-detected failure;
  - `SendError::MailboxClosed(msg)` — mailbox was explicitly closed while the receiver remained otherwise live, or the receiver was closed by supervisor action before or during shutdown;
- Mantle MUST preserve the distinction among these three variants whenever their underlying cause is observable to the runtime; where the cause cannot be distinguished, `SendError::MailboxClosed(msg)` is the default;
- `unbounded` mailboxes do not reject for capacity, but memory growth is then a program concern.

Blocking variant:

```strata
fn send_blocking<P>(pid: LocalPid<P>, msg: P::Msg)
    -> Result<Unit, SendError<P::Msg>>
    ! [send] ~ [block] @nondet;
```

### 15.5 Remote send semantics

Remote send is explicit:

```strata
fn send_remote<P>(pid: RemotePid<P>, msg: P::Msg)
    -> Result<Unit, RemoteSendError<P::Msg>>
    ! [send, net] ~ [block] @nondet;
```

Rules:

- `send_remote` is the only core operation that sends to a `RemotePid<P>`;
- there is no implicit local/remote dispatch;
- `P::Msg` MUST satisfy `Archive`;
- the archived message includes the expected `typehash` for `P::Msg` and the target process type identity;
- the receiving node validates the archive before accepting the message into the target mailbox;
- same-sender FIFO is preserved per `(sender_pid, receiver_pid, connection_epoch)` when the transport session remains valid;
- no total order exists across different senders or across reconnected transport epochs unless a protocol declares a stronger ordering guarantee;
- `Ok` means the remote Mantle runtime has accepted the message into the target mailbox;
- failure before acceptance returns ownership of the message in `RemoteSendError<M>`;
- after remote acceptance, ownership has transferred and MUST NOT be rolled back;
- remote backpressure is represented by `RemoteSendError::Full(M)`, blocking behavior, or protocol-specific flow control.

`RemoteSendError<M>` variants are listed in Section 12.1.

### 15.6 Replay semantics

If a message is dequeued and `step` then:

- returns `Continue`, the message is consumed;
- returns `Stop`, the message is consumed;
- panics, diverges until killed, or is terminated by watchdog, the message is consumed.

Strata never automatically replays a dequeued message after panic or abnormal termination.

Remote processes obey the same replay semantics on the receiving node. The sender's node cannot force replay or rollback after remote acceptance.

### 15.7 Local spawn semantics

The canonical surface form is:

```strata
spawn P(a1, ..., aN)
```

The canonical standard-library form is:

```strata
fn spawn<P>(args: InitArgs<P>)
    -> Result<LocalPid<P>, SpawnError<InitArgs<P>>>
    ! [spawn] ~ [] @nondet;
```

`SpawnError<A>` MUST carry the original init-argument bundle `A` unless the successful-transfer point was reached.

Required error variants are:

- `Denied(A)`
- `Exhausted(A)`
- `BackendUnavailable(A)`

Spawn obeys commit-or-return semantics.

A Mantle runtime returns `Ok(pid)` only after it has accepted the init-argument bundle and committed ownership transfer. Subsequent panics during child initialization are child failures, not spawn failures.

### 15.8 Remote spawn and placement

Remote spawn APIs are:

```strata
fn spawn_remote<P>(node: NodeId, args: InitArgs<P>)
    -> Result<RemotePid<P>, RemoteSpawnError<InitArgs<P>>>
    ! [spawn, net, dist] ~ [block] @nondet;

fn spawn_with_policy<P>(policy: Placement, args: InitArgs<P>)
    -> Result<RemotePid<P>, RemoteSpawnError<InitArgs<P>>>
    ! [spawn, net, dist] ~ [block] @nondet;

fn spawn_anywhere<P>(args: InitArgs<P>)
    -> Result<RemotePid<P>, RemoteSpawnError<InitArgs<P>>>
    ! [spawn, net, dist] ~ [block] @nondet;
```

Remote spawn requires:

- `InitArgs<P>: Archive`;
- a valid `Cap<NodeSpawn<Placement>>` in scope;
- valid `Cap<ClusterMember<C>>` for the target cluster;
- target-node support for the expected process artifact;
- protocol and archive compatibility.

`Placement` is a standard-library struct whose fields are a closed set of constraints:

```strata
record Placement {
    region: Region,
    colocation: Colocation,
    load: LoadConstraint,
    capabilities: CapabilityConstraint,
}

enum Region { Exact(String), Any }
enum Colocation { With(Pid<_>), AntiColocation(Pid<_>), Any }
enum LoadConstraint { BelowThreshold(F64), Lowest, Any }
enum CapabilityConstraint { Has<K>(), None }
```

Unspecified fields default to `Any`. Placement evaluation is deterministic for a fixed membership view and policy input, but the result of remote spawn is `@nondet` because cluster state and network timing are observation sources.

Cross-cluster spawn is not permitted in base v0.16.0. It requires `strata.dist.federation.v1`.

### 15.9 Port stub profiles

The mandatory interoperability profile for local ports is:

```text
strata.port.stub.v1
```

The mandatory interoperability profile for remote ports is:

```text
strata.port.remote_stub.v1
```

Toolchains claiming component-port interoperability MUST implement the relevant profile.

`strata.port.stub.v1` requires toolchains to:

- generate typed client and server stubs from a declared port contract;
- record `stub_profile` and `stub_ifacehash` in the protocol manifest;
- preserve the semantics of the declared protocol regime;
- keep raw port operations outside the core language.

`strata.port.remote_stub.v1` additionally requires:

- archive validation for every message crossing the node boundary;
- explicit partition behavior;
- explicit delivery guarantee;
- explicit ordering guarantee;
- authenticated and encrypted transport;
- typed network and protocol failure returns.

#### 15.9.1 Port authority requirements

A port declaration MAY declare capability requirements for connection establishment, endpoint use, server-side dispatch, client-side invocation, or specific message classes.

Example surface forms:

```strata
export port api: strict RequestReply
    connect requires Cap<ApiClient<{"orders.read"}>>;

export port admin: strict AdminProtocol {
    connect requires Cap<ApiClient<{"orders.admin"}>>;
    send AdminCommand requires Cap<ApiClient<{"orders.write"}>>;
    recv AdminResponse requires Cap<ApiServer<{"orders.admin"}>>;
}
```

Possession of a `Port<Proto>`, `RemotePort<Proto>`, transport endpoint, node identity, successfully validated archive, or protocol-compatible stub is not sufficient authority to use a port when the port declares capability requirements.

If a port declares `connect requires`, the generated client stub MUST require the named capability before connection establishment or before obtaining a usable connected endpoint. If a port declares message-specific authority, the generated stub MUST require the corresponding capability before sending, accepting, dispatching, or receiving the protected message according to the declared direction.

Port authority requirements are part of the port contract. They MUST be emitted in the protocol manifest, included in semantic-store authority queries, considered by component-composition admission, and preserved by any generated local or remote stub profile that claims interoperability.

A port authority requirement MAY narrow a previously imported capability descriptor. It MUST NOT widen authority at the port boundary. If a generated stub cannot prove that a supplied capability satisfies the required descriptor within the supported descriptor-comparison fragment, it MUST reject the binding or emit a diagnostic requiring explicit policy admission.

### 15.10 Supervision

Supervision is a language construct. v0.16.0 defines local and distributed supervision.

Required strategies for both forms:

- `one_for_one`
- `rest_for_one`
- `one_for_all`
- `simple_one_for_one`

Required child modes:

- `permanent`
- `transient`
- `temporary`

Common rules:

- child start order is declaration order;
- child stop order is reverse declaration order;
- restart reruns `init`;
- no state is restored automatically unless `strata.upgrade.v1` migration explicitly provides it;
- side effects are never replayed automatically;
- restart intensity is explicit.

### 15.11 `LocalSupervisor`

`LocalSupervisor` has the v0.16.0 local supervision semantics and accepts only `LocalPid<...>` children.

```strata
supervise local one_for_one(max_restarts: 10_u32, within_ms: 60000_u64) {
    child worker: Worker = spawn Worker(cfg) as permanent;
    child logger: Logger = spawn Logger(log_cfg) as transient;
}
```

A local supervisor observes crashes, stops, restart intensity, and mailbox closure for children on the same node.

### 15.12 `DistributedSupervisor`

`DistributedSupervisor` accepts local and remote children. Each remote child declaration carries a partition stance. If omitted, the default is `FailAfter(Duration::seconds(30))`.

```strata
supervise distributed one_for_one(max_restarts: 10_u32, within_ms: 60000_u64) {
    child local logger: Logger = spawn Logger(log_cfg) as permanent;

    child remote worker: Worker = spawn_with_policy(worker_placement, cfg)
        as transient
        partition FailAfterWithReconcile(Duration::seconds(30), reconcile_worker);
}
```

Partition stances are:

```strata
enum PartitionStance {
    WaitIndefinitely,
    FailAfter(Duration),
    FailAfterWithReconcile(Duration, ReconcileHandler),
}
```

Every runtime-visible supervision event in a `DistributedSupervisor` tree MUST be stamped with `std::causality::IntervalTreeClock` causality metadata before emission, reconciliation, persistence, or cross-node forwarding. Reconciliation handlers receive an opaque `CausalityContext` by default.

```strata
fn reconcile<P>(
    a: RemotePid<P>,
    b: RemotePid<P>,
    ctx: CausalityContext,
) -> ReconcileDecision<P>;

enum ReconcileDecision<P> {
    KeepA,
    KeepB,
    KeepAWithMergedState(P::State),
    KeepBWithMergedState(P::State),
    KillBoth,
    KillBothAndRestart,
    KillBothAndRestartWith(InitArgs<P>),
    SuspendBothPendingOperator,
    DeferDecision(Duration),
}
```

The user supplies assessment logic. The runtime owns the action vocabulary. `ReconcileDecision` is a closed enum.

### 15.13 Causality primitives

`CausalityContext` exposes operations such as:

```strata
fn happened_before(ctx: &CausalityContext, a: EventId, b: EventId) -> Bool ! [] ~ [] @det;
fn concurrent(ctx: &CausalityContext, a: EventId, b: EventId) -> Bool ! [] ~ [] @det;
```

Expert code may import explicit clock types:

```strata
use std::causality::{IntervalTreeClock, VectorClock, VersionVector};
```

Runtime use:

- `std::causality::IntervalTreeClock` for distributed supervision events, including all events emitted by `DistributedSupervisor` trees;
- `std::causality::VectorClock` for capability revocation propagation under `ClusterPropagating`;
- `std::causality::VersionVector` for cluster membership changes.

Ordinary application messages do not carry causality stamps by default. FIFO-per-sender is sufficient unless the protocol declares a stronger ordering guarantee.

<a name="strata-v0-16-0-16-protocol-contracts"></a>
## 16. Protocol contracts

Strata keeps protocols optional internally but explicit at message-driven boundaries.

### 16.1 Regimes

Boundary modes are:

- `strict`
- `family`
- `open`
- `unchecked`

Any regime that may cross a node boundary may declare:

```strata
partition_behavior: reject | queue | degrade;
delivery_guarantee: at_most_once | at_least_once | exactly_once;
ordering_guarantee: fifo_per_sender | causal | total | none;
```

If omitted, defaults are:

- `partition_behavior: reject`
- `delivery_guarantee: at_most_once`
- `ordering_guarantee: fifo_per_sender`

All partition and delivery combinations are representable. All four ordering guarantees are representable. The compiler MUST warn for combinations that are unusual, dangerous, or expensive, including:

- `at_most_once + total`
- `exactly_once + none`
- `degrade + exactly_once`

### 16.2 `strict`

A `strict` protocol is a pairwise finite-state automaton.

```strata
protocol strict RequestReply {
    partition_behavior: reject;
    delivery_guarantee: at_most_once;
    ordering_guarantee: fifo_per_sender;

    state Idle {
        recv Request -> Waiting;
    }

    state Waiting {
        send Response -> Idle;
        send Error -> Idle;
    }
}
```

When a `strict` protocol crosses a node boundary, every message type in the protocol MUST satisfy `Archive`, and the remote endpoint MUST validate type hashes before accepting the first message.

### 16.3 `family`

A `family` protocol is a compile-time-parameterized family of strict endpoints.

```strata
protocol family FanOut<const N: U32> {
    partition_behavior: queue;
    delivery_guarantee: at_least_once;
    ordering_guarantee: causal;

    endpoint worker[i in 0 .. N] uses strict RequestReply;
}
```

`family` does not imply full multiparty protocol projection in this specification.

Cross-node family protocols MUST record enough endpoint and binding information in the protocol manifest for a tool or runtime admission check to determine, without inspecting source text:

- the family protocol identity;
- compile-time family parameter bindings;
- endpoint symbols;
- endpoint roles or endpoint indices;
- endpoint counts when bounded by a constant parameter;
- endpoint-to-process bindings when declared;
- endpoint placement and locality;
- partition behavior;
- delivery guarantee;
- ordering guarantee;
- generated stub profile;
- generated stub `ifacehash`; and
- compatibility with the selected Mantle runtime feature declaration.

The required schema fields are `family_endpoints` and `family_bindings` in `strata.protocol_manifest`. A cross-node `family` protocol whose manifest lacks these facts is incomplete and MUST be rejected by a conforming toolchain.

### 16.4 `open`

An `open` protocol declares an allowed message universe and optional monitorable invariants.

```strata
protocol open PubSub {
    partition_behavior: degrade;
    delivery_guarantee: at_most_once;
    ordering_guarantee: none;

    recv Subscribe;
    recv Unsubscribe;
    recv Publish;
}
```

For `open` protocols:

- the compiler checks message membership and handler signatures;
- the compiler checks invariants expressible over local state and local message observations;
- debug builds MAY emit runtime monitors for the rest;
- cross-node `open` protocols MUST still validate archives and declared message universe membership.

### 16.5 `unchecked`

`unchecked` is an explicit escape hatch.

It means:

- no protocol validation beyond type compatibility and archive validation;
- the boundary is intentionally unstructured;
- the boundary is recorded in manifests and MAY be denied by policy;
- remote unchecked boundaries still require authenticated transport, type-hash validation where a type is expected, and explicit failure returns.

### 16.6 Exported-boundary rule

Every imported or exported message-driven boundary MUST declare one of:

- `strict`
- `family`
- `open`
- `unchecked`

Plain call-return function exports are governed by their type signatures and do not require a protocol declaration unless they are exposed through a generated port stub.

<a name="strata-v0-16-0-17-security-profiles"></a>
## 17. Security profiles

### 17.1 IFC profile

The `ifc` profile adds information-flow control over confidentiality and integrity.

#### 17.1.1 Lattice declarations

An IFC-enabled package or component MUST declare one confidentiality lattice and one integrity lattice.

Example:

```strata
security ifc {
    confidentiality lattice corp_conf id "corp.conf.v1" {
        public < internal;
        internal < secret;
    }

    integrity lattice corp_int id "corp.int.v1" {
        untrusted < validated;
        validated < trusted;
    }
}
```

Each lattice MUST be:

- finite;
- bounded;
- acyclic;
- equipped with unique binary joins and meets where needed by the rules below.

Each confidentiality lattice MUST have a unique least element `c_bottom`.

Each integrity lattice MUST have a unique least element `i_bottom` and a unique greatest element `i_top`.

#### 17.1.2 Labels and flow

A security label is a pair:

```text
L = (C, I)
```

where `C` is a confidentiality element and `I` is an integrity element.

Flow from `L1 = (C1, I1)` to `L2 = (C2, I2)` is allowed iff:

- `C1 <=_C C2`
- `I2 <=_I I1`

This relation is written `L1 ⊑ L2`.

The influence join of two labels is:

```text
L1 ⊔ L2 = (join_C(C1, C2), meet_I(I1, I2))
```

#### 17.1.3 Labeled values

The IFC profile introduces:

```strata
Labeled<T, C, I>
```

A value of `Labeled<T, C1, I1>` may flow to `Labeled<T, C2, I2>` only if `(C1, I1) ⊑ (C2, I2)`.

#### 17.1.4 Default labels

Inside IFC-checked code:

- literals and ordinary unlabeled values created entirely within IFC-checked code have default label `(c_bottom, i_top)` before `pc` join;
- values entering from non-IFC code have default label `(c_bottom, i_bottom)` unless passed through a trusted adapter.

#### 17.1.5 Program-counter label

Every statement and expression is checked under a program-counter label `pc`.

At function entry, `pc` starts at the declared entry-pc bound for the callable.

Private IFC callables MAY have this bound inferred.

Public or exported IFC callables MUST declare it explicitly.

Syntax:

```strata
fn f(...) -> ... ifc pc <= (internal, validated);
```

#### 17.1.6 Core IFC checking rules

Let `label(e)` be the declared or inferred value label of expression `e` before `pc` join.

The effective influence label of `e` at use site is:

```text
infl(e, pc) = label(e) ⊔ pc
```

**Assignment**

`x = e` is permitted only if:

```text
infl(e, pc) ⊑ label(x)
```

**Variable initialization and return**

Initialization and return use the same rule as assignment.

**Branch and match**

If guard or scrutinee has effective label `Lg`, the nested `pc` for each branch is:

```text
pc' = pc ⊔ Lg
```

**Loops**

For `while` and `for`, the body is checked under `pc' = pc ⊔ Lcond`.

**Merge**

After a structured `if`, `match`, `for`, or `while`, `pc` is restored to the incoming `pc`.

**Calls**

At a call site under current `pc`, a call is legal only if:

```text
pc ⊑ callee.entry_pc_bound
```

Each argument is then checked against the callee’s parameter label rules using `infl(arg, pc)`.

This is the simplified Strata analogue of begin-label checking.

#### 17.1.7 Early return

Return checking always occurs under the current `pc`.

This rule applies equally to ordinary and early return.

Termination-sensitive channels remain outside the core IFC claims of v0.16.0. IFC labels attached to archived values MUST be preserved across node boundaries.

#### 17.1.8 Declassification and endorsement

Strata provides explicit escape hatches.

```strata
declassify(expr, to C2) using cap
endorse(expr, to I2) using cap
```

Rules:

- `declassify` may weaken confidentiality only;
- `endorse` may strengthen integrity only;
- `declassify` requires `Cap<Declassify<FromConf, ToConf>>`;
- `endorse` requires `Cap<Endorse<FromInt, ToInt>>`;
- both operations are checked under the current `pc`;
- neither operation lowers `pc`;
- all such sites are recorded in authority and audit manifests.

#### 17.1.9 Cross-component IFC interoperability

Each IFC-enabled component declares lattice IDs for confidentiality and integrity.

Labeled values may cross a component boundary only if:

- both components use identical lattice IDs; or
- the boundary passes through an explicit adapter component.

An adapter component MUST declare a mapping from source lattice elements to target lattice elements.

Any weakening of confidentiality or strengthening of integrity in that mapping requires the corresponding declassification or endorsement capability.

General lattice-homomorphism inference is out of scope for this specification. Cross-cluster boundaries are IFC-visible and may be admitted only when their `CrossCluster` delegation permits the relevant label flow.


#### 17.1.10 Core IFC non-claims

Core IFC in this specification constrains value flows and `pc`-mediated implicit flows. It does **not** label or mediate operational sinks.

The IFC profile in this specification therefore does not control:

- termination channels;
- timing channels;
- scheduler channels;
- covert channels through externally observable resource contention;
- effect-observable channels such as filesystem writes, network writes, or similar operational sinks.

Deployments needing stronger control over operational sinks MUST combine IFC with build/admission policy via `ifc_effect_mode`; see Section 21.3 and the non-normative high-assurance guidance in Section 28.

### 17.2 Constant-time profile


The `ct` profile provides constant-time checking for secret-processing code.

The `ct` profile depends on `ifc`.

A value is considered secret for `ct` if its confidentiality label is not `c_bottom`.

#### 17.2.1 Assurance classes

Strata distinguishes two assurance classes:

- `@constant_time(checked)`
- `@constant_time(trusted)`

`checked` means the compiler verified the Strata-level constant-time restrictions.

`trusted` means the property depends on one or more active trust claims.

A policy MAY require `checked` only.

#### 17.2.2 Checked constant-time restrictions

A `@constant_time(checked)` callable MUST satisfy all of:

- no exact effects except `mut` on allowed mutation targets;
- no may-behaviors;
- no `ffi`;
- no `alloc`, `spawn`, `send`, `fs`, `net`, `dist`, `crypto`, `env`, `args`, `stdio_read`, `stdio_write`, `clock`, or `rng`;
- no branching on secret-labeled values;
- no loop bounds depending on secret-labeled values;
- no memory indexing by secret-labeled values;
- no early returns based on secret-labeled values;
- calls only to other `@constant_time(checked)` callables or compiler-verified constant-time intrinsics;
- no crossing of node boundaries, because network behavior is not constant-time.

If the compiler cannot prove these restrictions, compilation fails.

#### 17.2.3 Allowed mutation targets

For `@constant_time(checked)`, mutation is allowed only when the target is:

- stack-local storage allocated in the current activation; or
- a uniquely owned mutable borrow `&mut T` that ownership analysis proves is unaliased for the duration of the call.

Mutation through shared or potentially aliased references is forbidden.


#### 17.2.4 Trusted constant-time

A callable marked `@constant_time(trusted)` MAY call:

- `@constant_time(checked)` callables;
- `@constant_time(trusted)` callables;
- foreign or intrinsic operations carrying an active `constant_time` trust claim.

Any callable that depends on such a trusted operation is itself `trusted`, not `checked`.

The effective trusted/checked classification is determined by the assurance realization for the active build, not by source annotation alone. See Sections 14.7 and 22.4.

### 17.3 Revocation profile


The `revocation` profile provides runtime-mediated revocable leases.

#### 17.3.1 Types and operations

```strata
fn issue_lease<T>(cap: T) -> (Lease<T>, Revoker<T>);
fn revoke<T>(revoker: Revoker<T>) -> Unit;
fn revoke_with_token<T>(revoker: Revoker<T>, mode: RevocationMode)
    -> Result<RevocationToken, RevocationError>;
```

#### 17.3.2 Semantics

- `Lease<T>` is a runtime-mediated wrapper.
- once revoked, future uses of the lease fail with `RevokedError`.
- revocation affects future uses only.
- revocation does not retroactively cancel already-completed operations.
- the revocation runtime profile MUST be declared by the component/runtime.

#### 17.3.3 Linearity and transport

- `Lease<T>` is affine by default and never `Copy`;
- `Lease<T>` is `Send` iff `T` is `Send`;
- `Lease<T>` is `Share` only if `T` is `Share` and the runtime supports shared-lease semantics;
- `Revoker<T>` is affine and never `Copy`;
- `Revoker<T>` MAY be `Send` when `ClusterPropagating` revocation is enabled and the runtime can propagate revocation through the membership subsystem.


### 17.4 Hot code upgrade profile: `strata.upgrade.v1`

`strata.upgrade.v1` provides type-checked hot code upgrade. It is not implicit, and it is not a dynamic patching mechanism.

Programs that do not enable this profile are unaffected by upgrade semantics. They may still be restarted by supervisors, but live state migration is unavailable.

The profile requires:

- version-stamped process state types;
- version-stamped archived message and persistent types;
- explicit migration functions for every admitted state transition;
- total source-state coverage for each migration function;
- supervisor-driven upgrade orchestration;
- code artifact signatures using the mandatory post-quantum signing profile;
- repository admission when artifacts are distributed or fetched on demand;
- compatibility checks over `ifacehash`, `typehash`, protocol manifests, capability summaries, archive format version, state schema version, and runtime feature declaration;
- authority preservation or authority narrowing across every upgraded boundary; and
- failure reporting through typed upgrade diagnostics and Mantle observability events.

Upgrade happens only at safe points:

- message boundary;
- explicit quiescence point;
- supervisor restart boundary;
- component boundary swap.

The profile forbids:

- implicit state casts;
- live stack rewriting;
- runtime `eval`;
- surprise ABI compatibility;
- unchecked protocol-boundary upgrade without policy admission;
- widening capabilities during migration;
- replaying already accepted messages as an upgrade recovery mechanism; and
- treating repository possession as upgrade authority.

Example:

```strata
upgrade Worker from v1 to v2
    requires state in {Idle, Draining}
    ! [mut]
    ~ []
    @det
{
    Idle(old) => IdleV2 {
        cfg: old.cfg,
        metrics: Metrics::zero(),
    }

    Draining(old) => DrainingV2 {
        pending: old.pending,
        shutdown_reason: old.reason,
    }
}
```

If a migration does not cover every admitted source-state variant, compilation fails.

A migration function is ordinary Strata code subject to ordinary type, ownership, effect, capability, determinism, and policy checking. If migration requires allocation, filesystem access, network access, clock access, randomness, FFI, or another operational effect, that effect MUST be declared and admitted by policy. If a migration is declared deterministic, the compiler MUST reject undeclared nondeterminism.

Capability migration across version boundaries is permitted only when the new version preserves or narrows the old authority descriptor. A lease remains valid against upgraded code only if migration preserves lease validity, liveness, max-use, and revocation semantics.

Protocol compatibility is checked at the exported-boundary level. Upgraded code MAY narrow accepted protocol families only when no live handle, remote handle, archived message, or supervisor declaration can depend on the removed behavior, unless policy admits a quiescent boundary swap.

Repository admission, artifact fetch, safe-point detection, migration execution, and supervisor rollback are Mantle runtime responsibilities. Strata defines the source-level obligations, type-checking rules, artifact compatibility conditions, and authority constraints that Mantle must preserve.

### 17.5 Federated distribution profile: `strata.dist.federation.v1`

`strata.dist.federation.v1` enables federated cross-cluster operations.

The profile permits:

- cross-cluster spawn;
- cross-cluster supervision;
- cross-cluster remote ports;
- additional cross-cluster capability kinds enabled by policy;
- federation-aware protocol negotiation.

The profile requires:

- a valid `Cap<CrossCluster<From, To>>`;
- explicit federation policy admission;
- cross-cluster protocol-version agreement;
- archive-format agreement;
- post-quantum mutual authentication;
- IFC label-flow restrictions when `ifc` is enabled;
- audit records for every cross-cluster authority use and denial.

### 17.6 Attested constant-time placeholder: `strata.ct.attested.v1`

`strata.ct.attested.v1` is reserved for future constant-time assurance backed by measured or attested execution properties. this specification names the profile for policy planning but does not define sufficient semantics for a program to claim it.

---

<a name="strata-v0-16-0-18-modules-packages-and-components"></a>
## 18. Modules, packages, and components

Strata defines three structural layers.

### 18.1 Module

A source namespace and compilation unit.

### 18.2 Package

A dependency and build unit.

### 18.3 Component

A deployment and authority boundary.

A component declares:

- imported capabilities;
- imported interfaces;
- imported and exported message-driven ports;
- exported functions;
- exported processes;
- cluster membership requirements;
- cross-cluster dependency declarations;
- remote spawn authority declarations;
- archive format version requirements;
- cryptographic primitive version requirements;
- ABI-safe boundary types;
- required runtime features;
- required optional security profiles.

Example:

```strata
component worker_service {
    import cap logs: Cap<FsRead<{"/var/log/myapp/"}>>;
    import cap spawn_worker: Cap<Spawn<{Worker}>>;
    import cap remote_worker: Cap<NodeSpawn<GpuPlacement>>;
    import cap member: Cap<ClusterMember<"production">>;

    require archive_format "strata.archive.v1";
    require crypto_policy "strata.crypto.pq_default.v1";

    export proc worker: Worker;
    export port api: strict RequestReply;
    export fn health() -> Bool ! [] ~ [] @pure;
}
```

Rules:

- source imports are by `symbol`;
- build resolution uses package identity, `ifacehash`, and artifact hash;
- exported message-driven boundaries must satisfy Section 16;
- components are portable across Mantle output forms, but runtime behavior is pinned by this specification.

### 18.4 Component composition and deployment admission

A component composition is an explicit build or deployment artifact describing how component instances are wired together. It is not source text, and it is not a replacement for component declarations. It records the selected component instances, capability bindings, interface bindings, port bindings, runtime-feature bindings, archive-format bindings, crypto-policy bindings, cross-component authority edges, unsatisfied imports, and admission result for a particular composition input set.

The canonical artifact schema is `strata.component_composition` in Section 20.26.

A deployment composition is admitted only if all of the following hold:

- every required component import is satisfied by an explicitly declared binding;
- every capability binding preserves or narrows the requested descriptor;
- every interface binding satisfies the required `ifacehash` or explicit compatibility rule;
- every archive boundary satisfies the required `typehash` and archive-format requirements;
- every port binding satisfies the declared protocol regime, stub profile, port authority requirements, family endpoint facts when applicable, delivery guarantee, ordering guarantee, and partition behavior;
- every runtime-feature requirement is provided by the selected Mantle target declaration;
- every cryptographic policy requirement is admitted by the active build/admission policy;
- every cluster-membership or cross-cluster dependency is explicitly bound or explicitly denied by policy; and
- every cross-component authority edge is recorded for semantic-store queries and admission diagnostics.

A composition artifact with `admission_result = "admitted"` MUST have an empty `unsatisfied_imports` array. A composition artifact with `admission_result = "rejected"` MUST carry or reference a diagnostic set explaining the rejection.

A Strata toolchain MUST compute cross-component authority-flow edges for every admitted `strata.component_composition` artifact. `FindAuthorityPath` and related semantic queries MUST include those edges when a composition artifact is in scope.

Component composition is a Strata toolchain and deployment-admission concept. Mantle may report composition identifiers in runtime observability when launched from a composition artifact, but Mantle is not the verifier of component-composition safety unless a separate deployment policy explicitly assigns it that role.

<a name="strata-v0-16-0-19-semantic-store-typed-ir-refinement-facts-diagnostics-equivalence-and-edit-plans"></a>
## 19. Semantic store, typed IR refinement facts, diagnostics, equivalence, and edit plans

### 19.1 Semantic store

Every successful build emits a rebuildable local semantic store containing:

- canonical AST;
- canonical typed IR;
- `symbol`;
- `ifacehash`;
- `implhash`;
- optional `normhash`;
- dependency graph;
- exact effect summaries;
- may-behavior summaries;
- determinism summaries;
- capability summaries;
- protocol summaries;
- cross-node authority-flow summaries;
- placement-policy summaries;
- archive-format summaries;
- cryptographic-obligation summaries;
- assurance summaries;
- unsafe audit data;
- optional security-profile summaries;
- cluster membership summaries;
- diagnostics;
- semantic query requests;
- semantic query responses;
- semantic diffs;
- optional equivalence witnesses;
- optional semantic edit plans;
- semantic edit applications;
- optional component-composition artifacts;
- diagnostic catalogs;
- schema catalogs;
- optional schema transition artifacts;
- optional tooling events.

The semantic store:

- is a build artifact;
- can be deleted and rebuilt from source;
- is not source control’s primary object;
- is queryable by tools.

#### 19.1.1 Required semantic-store query surface

A Strata-conforming toolchain MUST implement the `strata.semantic_query.v1` query surface over the final accepted build graph for every successful build.

The query surface is a toolchain and semantic-store obligation. Query requests and responses are not source-of-truth program nodes, and answering a query MUST NOT mutate source text, typed IR, semantic hashes, manifests, policy artifacts, or runtime artifacts.

A query SHOULD be represented by a canonical `strata.semantic_query_request` artifact when it is used as audit evidence, harness evidence, policy evidence, diagnostic evidence, semantic edit-plan evidence, or publication evidence. A `strata.semantic_query_response` used as evidence MUST reference the request artifact by `query_request_hash`.

The required query kinds are:

```text
FindSymbol(symbol)
FindByIfacehash(ifacehash)
FindByImplhash(implhash)
FindCapabilityConsumers(descriptor_repr)
FindCapabilityEscapes(descriptor_repr)
FindAuthorityPath(source_symbol, cap_descriptor_repr, sink_symbol?)
GetAuthoritySummary(symbol_or_hash)
ComputeLeastAuthoritySignature(symbol_or_hash)
FindExcessAuthority(symbol_or_hash, policy_hash?)
FindEffectUsers(effect_name)
FindMayBehaviorUsers(behavior_name)
FindDeterminismSourceUsers(source_label)
GetDeterminismSummary(symbol_or_hash)
CompareDeterminism(lhs_symbol_or_hash, rhs_symbol_or_hash)
FindDeterminismDelta(before_hash, after_hash)
FindReplayCaptureRequirements(symbol_or_hash)
FindMemoizationSafeCallables(policy_hash?)
FindProtocolBoundaries(regime?, protocol_id?)
FindPortAuthorityRequirements(port_symbol?, capability_kind?)
FindFamilyProtocolEndpoints(protocol_id?, family_symbol?, endpoint_symbol?)
FindRemoteSpawnSites(process_symbol?, placement_repr?)
FindSpawnSites(process_symbol?, spawn_kind?, locality?)
FindAdHocSpawnSites(process_symbol?)
FindStructuralSpawnSites(supervisor_symbol?)
FindComponentCompositions(component_symbol?)
FindUnsatisfiedComponentImports(composition_id?)
FindUncheckedPorts()
FindTypehashUsers(typehash)
FindArchiveBoundaryUsers(typehash?)
FindUnsafeReachability(symbol)
FindTrustClaimDependencies(symbol)
FindDiagnostics(code?, severity?, symbol?)
FindSemanticEditPlansAffecting(symbol_or_hash)
FindSemanticEditApplicationsAffecting(symbol_or_hash)
FindEquivalenceWitnesses(lhs_implhash?, rhs_implhash?)
```

A conforming implementation MUST reject an unrecognized query kind rather than treating it as an implementation-defined wildcard.

Query results MUST be deterministic for a fixed source, lockfile, compiler identity, build recipe, target configuration, build environment, and active policy set. Unless a query kind states otherwise, result arrays MUST be sorted by `(symbol, kind, ifacehash, implhash)` with absent hashes ordered before present hashes. Path queries MUST return paths in increasing tuple order of `(path_length, source_symbol, sink_symbol, edge_kind_sequence, hash_sequence)`.

`FindAuthorityPath` MUST include capability attenuation, derivation, delegation, cross-node delegation, remote-spawn authority use, cross-cluster delegation, cross-component capability binding, port connection authority, message authority, and authority escape edges visible in the authority manifest or in an admitted component-composition artifact. If the implementation cannot decide an edge within the supported descriptor-comparison fragment, it MUST report an explicit undecidable edge marker rather than silently omitting the path.

`GetAuthoritySummary` MUST return the maximum required caller authority, direct required capabilities, transitive required capabilities, escaping capabilities, delegated capabilities, authority sinks, attenuation and derivation edges, port authority requirements, component-boundary authority edges, and source artifact hashes used to compute the summary.

`ComputeLeastAuthoritySignature` MUST compute the least descriptor-level capability signature sufficient for the target callable or component to perform its accepted exact effects and authority-bearing operations under the supported descriptor algebra. When the least signature cannot be decided within the supported fragment, the response MUST mark the specific capability obligation as undecidable rather than silently returning a broader signature.

`FindExcessAuthority` MUST compare the target's declared, imported, or supplied authority against either the computed least-authority signature or the policy-selected authority allowance. It MUST report authority descriptors that are unused, broader than necessary, never reachable from accepted effects, or policy-disallowed. A response MAY classify findings as precision diagnostics, policy violations, or advisory review findings according to the active policy.

`FindPortAuthorityRequirements` MUST report connection, endpoint, server, client, send, receive, and message-specific capability requirements declared for ports and emitted in the protocol manifest.

`FindFamilyProtocolEndpoints` MUST report endpoint placement, endpoint-to-process binding, family parameter binding, role or index metadata, partition behavior, delivery guarantee, ordering guarantee, stub profile, and stub identity for every family endpoint visible in the protocol manifest.

`FindComponentCompositions` and `FindUnsatisfiedComponentImports` operate over component-composition artifacts admitted or rejected for the current build or deployment input set. When a query is evaluated without a composition artifact in scope, the response MUST make that absence explicit rather than treating every component as globally wired.

`FindDeterminismSourceUsers(fs_observation)` MUST find callables whose determinism summaries include filesystem observation, including callables that acquire the source through transitive calls.

`GetDeterminismSummary` MUST return the determinism class, source set, direct dependencies, transitive dependencies, and the artifact hashes used to derive that summary. `CompareDeterminism` MUST report class changes, source additions, source removals, and undecidable preservation obligations. `FindDeterminismDelta` MUST compare two admitted semantic artifacts or two explicit hash roots and return a deterministic delta over classes and sources. `FindReplayCaptureRequirements` MUST report the clock, RNG, environment, argument, stdio-read, filesystem-observation, network-observation, distributed-observation, scheduler, external-message, and unknown-source inputs that must be captured, fixed, simulated, or declared out of scope to replay the callable or process behavior under the selected policy. For process behavior, scheduler capture covers ordering and readiness decisions; external-message capture covers mailbox, port, driver, and remote-message payloads. `FindMemoizationSafeCallables` MUST report only callables that the selected policy admits as memoization-safe; absence from the result is not evidence of unsafety unless the response is untruncated and the policy is known.

`FindSpawnSites` MUST report the canonical `spawn_kind`, locality, source symbol, process symbol, supervisor symbol when applicable, required capability kind when applicable, descriptor representation when available, placement representation when available, and the policy hash that admitted or rejected the site. `FindAdHocSpawnSites` MUST report only dynamic local and dynamic remote spawn sites that are not covered by lexical supervisor declarations. `FindStructuralSpawnSites` MUST report lexical supervisor children, simple-one-for-one dynamic children, distributed-supervisor remote children, and upgrade-orchestration spawn sites.

`FindSemanticEditPlansAffecting`, `FindSemanticEditApplicationsAffecting`, and `FindEquivalenceWitnesses` operate only over artifacts available to the semantic store for the current build. Their absence MUST NOT be interpreted as proof that no external plan, application, or witness exists.


### 19.2 Typed IR refinement facts

Typed IR MUST record a canonical sequence of refinement-discharge facts for each callable body.

A refinement fact is represented by:

- `fact_id: U64`
- `scope_path: [U32]`
- `predicate_repr: Text`
- `origin_kind: Text`
- `origin_ref: OriginRefEntry`
- `depends_on_fact_ids: [U64]`

`predicate_repr` MUST be the canonical `PredicateRepr` defined in Section 10.

`origin_kind` values are:

- `param_refinement`
- `type_alias_refinement`
- `match_refinement`
- `control_assumption`
- `checked_assertion`

`OriginRefEntry` fields are:

- `source_symbol: Text?`
- `source_span: SpanEntry?`
- `source_type_alias: Text?`
- `source_match_arm: U32?`

Rules:

- `fact_id` is unique within a callable body;
- `fact_id` assignment is deterministic and MUST be the 1-based index of fact-introduction events discovered during preorder traversal of the callable’s normalized typed-IR syntax tree after type checking and refinement discharge, using canonical child order from the typed-IR grammar;
- `scope_path` is the path of child indices from the callable root to the syntactic region that introduced the fact;
- when multiple facts are introduced at the same syntax node, their local order is by `(origin_kind, predicate_repr, origin_ref)` using canonical textual or structured order;
- `depends_on_fact_ids` MUST be sorted ascending;
- the sequence of facts for a callable body MUST be sorted by `(scope_path, fact_id)`;
- only refinement facts serialized in typed IR may be used by normalization pass 5;
- no fresh solver queries are permitted during hashing or normalization.

### 19.3 Diagnostics

Diagnostics are structured artifacts, not plain strings.

Each diagnostic includes:

- stable code;
- stable diagnostic occurrence hash;
- severity;
- primary span;
- secondary spans;
- human-readable summary;
- optional text fix;
- optional semantic fix;
- related symbols and hashes;
- applicability level;
- optional `semantic_fix_plan_hash`;
- optional `semantic_fix_expected_delta_hash`;
- optional failed obligation entry.

Applicability values are:

- `not_applicable`
- `informational`
- `manual`
- `review_required`
- `machine_applicable`

If `applicability` is `machine_applicable`, `semantic_fix_plan_hash` MUST reference a valid `strata.semantic_edit_plan` artifact available to the semantic store, and `semantic_fix_expected_delta_hash` MUST be the hash of that plan's `expected_delta` entry under the canonical schema in Section 20.23.

A diagnostic MUST NOT label a fix `machine_applicable` unless applying the referenced plan to source text, rebuilding from source, and comparing the observed semantic delta can verify the expected delta. A diagnostic MAY include a human-readable text fix without a semantic edit plan, but such a fix MUST NOT be labeled `machine_applicable`.

A diagnostic occurrence hash is a deterministic SHA-384 hash over the canonical diagnostic occurrence payload: stable code, severity, primary span if present, secondary spans, related symbols, related hashes, failed obligation when present, diagnostic catalog hash, build recipe hash, target configuration hash, build environment hash, runtime feature declaration hash when present, policy input set hash when present, and the canonical source root or rejected source root hash. The occurrence hash excludes human-readable rendering text, localized messages, wall-clock emission time, and the occurrence hash field itself. It is intended for cross-iteration tracking of persisted, resolved, stale, and regenerated diagnostics.

A failed obligation entry records the failed static or artifact-level obligation in machine-readable form. It MUST identify the obligation kind, the subject symbol or hash when one exists, the expected condition, and the observed condition.

The following failed-obligation kinds are reserved for semantic edit, precision-diagnostic, and spawn-discipline workflows:

- `stale_plan_precondition`
- `write_set_conflict`
- `read_set_invalidated`
- `equivalence_witness_stale`
- `observed_delta_mismatch`
- `semantic_query_request_unavailable`
- `semantic_query_response_truncated`
- `may_behavior_overdeclaration`
- `determinism_class_imprecision`
- `determinism_source_overdeclaration`
- `spawn_discipline_violation`
- `dynamic_spawn_without_required_capability`
- `structural_spawn_authority_mismatch`

A diagnostic that reports one of these obligations MUST include the relevant plan hash, application hash, query request hash, query response hash, spawn-site entry hash, authority-manifest hash, determinism summary hash, or semantic-manifest hash in `related_hashes` when such an artifact exists.

Diagnostics for `may_behavior_overdeclaration`, `determinism_class_imprecision`, and `determinism_source_overdeclaration` are precision diagnostics. They report sound but unnecessarily broad declarations or assertions. A diagnostic catalog MUST assign stable codes and categories to these obligations so that the evaluation harness can measure precision without textual scraping.

The canonical diagnostic-set artifact schema is `strata.diagnostic_set` in Section 20.24.

#### 19.3.1 Deterministic diagnostic replay

For a fixed source tree, lockfile, compiler identity, build recipe hash, target configuration hash, build environment hash, runtime feature declaration, active policy input set, and diagnostic catalog, a Strata-conforming toolchain MUST produce byte-identical `strata.diagnostic_set` artifacts for the same accepted or rejected build result.

Diagnostic ordering MUST NOT depend on incremental compilation order, filesystem enumeration order, hash-map iteration order, thread scheduling, cache state, or previous failed builds. If multiple diagnostics are discovered concurrently, the emitted order is the canonical schema order defined for `strata.diagnostic_set`.

Human-readable summaries, explanatory notes, and free-form text fixes MUST NOT participate directly in semantic equivalence. When such text is represented in a hashed artifact, the artifact carries hashes of canonical text bytes or catalog templates rather than locale-dependent rendering state.

#### 19.3.2 Diagnostic code catalog

Every Strata-conforming toolchain MUST emit or publish a versioned diagnostic-code catalog for the stable diagnostic codes it can produce. The canonical artifact schema is `strata.diagnostic_catalog` in Section 20.27.

A diagnostic code is stable within a catalog version. A toolchain MUST NOT reuse the same diagnostic code for a materially different obligation, category, or applicability meaning within the same catalog version. A toolchain MAY add new codes in a later catalog version, but old diagnostic-set artifacts remain interpreted against the catalog hash recorded in the artifact.

Tools SHOULD match diagnostics by stable code and failed-obligation structure, not by human-readable message text.

### 19.4 Equivalence levels

Strata standardizes four tooling-level equivalence levels.

- **Level 0:** interface equality (`ifacehash` matches)
- **Level 1:** exact implementation equality (`implhash` matches)
- **Level 2:** normalized implementation equality (`normhash` matches)
- **Level 3:** test-backed equivalence (explicit witness artifact)

Proof-backed semantic equivalence remains out of scope for this specification.

A Level 3 equivalence claim is valid only when backed by at least one `strata.equiv_witness` artifact with `witness_kind = "test_backed"`, `equivalence_level = 3`, and `lhs_*` and `rhs_*` hashes matching the compared implementations. The witness MUST identify its test-suite kind, result payload, effect-trace mode, nondeterminism controls, runner identity, target configuration, and build environment. Arbitrary test logs, benchmark reports, or CI job URLs do not satisfy Level 3 unless their canonical result payload is referenced by a valid witness artifact.

Level 3 test-backed evidence may be based on explicit input/output tables, property-based generators, coverage-guided fuzzing campaigns, metamorphic relations, or a declared mixture of those modes. A witness does not become stronger than Level 3 merely because the test suite is large, generated, randomized, or coverage-guided.

A semantic edit plan with `required_equivalence_level = 3` MUST reference at least one valid `strata.equiv_witness` whose left-hand and right-hand hashes match the precondition and rebuilt target hashes after plan application.

### 19.5 Level 2 normalization passes

`normhash` MUST be computed after exactly these normalization passes, in this order:

1. alpha-renaming of locals;
2. let-normalization;
3. constant folding in the supported decidable fragment;
4. canonical ordering of commutative pure operations;
5. elimination of branches unreachable by syntactic contradiction after earlier normalization passes, or by canonical refinement facts already discharged and serialized into typed IR before hashing;
6. removal of no-op blocks and dead lets.

`normhash` MUST NOT include:

- target-dependent optimizations;
- cross-item inlining of public items;
- loop transformations;
- effect reordering;
- fresh SMT or other solver queries.

The proof basis for normalization is therefore frozen to syntax plus the serialized refinement facts already present in typed IR.

### 19.6 Semantic edit plans

Semantic edit plans are structured tool artifacts, not source-of-truth replacements.

A semantic edit plan describes one source-level transaction whose intended semantic effect is stated before the plan is applied. The canonical artifact schema is `strata.semantic_edit_plan` in Section 20.23.

The defined operation classes are:

- `rename`
- `signature_change`
- `effect_change`
- `may_behavior_change`
- `determinism_change`
- `capability_narrowing`
- `capability_widening`
- `authority_flow_change`
- `spawn_discipline_change`
- `mailbox_policy_change`
- `port_authority_change`
- `protocol_attachment`
- `protocol_replacement`
- `component_binding_change`
- `archive_boundary_change`
- `profile_requirement_change`
- `extraction`
- `inlining`
- `implementation_replacement`
- `diagnostic_repair`

A plan MUST record target symbols and hashes, base snapshot hashes, preconditions, read set, write set, conflict policy, rebase policy, stale-snapshot behavior, transformations, the expected semantic delta, required equivalence level, witness references when required, proposed text edits, applicability, atomicity, estimated scope, review summary, and an optional rationale hash.

The read set and write set are semantic access summaries. They are not a replacement for source spans. They exist so that tools can reject stale or conflicting plans before applying text edits. The read set records semantic facts the plan depends on; the write set records semantic facts the plan intends to change. Both sets MUST be conservative. A plan with an under-approximated write set MUST NOT be machine-applicable.

The estimated scope and review summary are the human- and agent-facing blast-radius surface of the plan. They do not decide whether the plan is valid; validity is decided by source application, rebuild, witness checking, and observed-delta comparison. They MUST be deterministic for the plan payload and MUST summarize affected symbols, components, authority edges, protocol boundaries, runtime features, profile requirements, and risk tags well enough that a reviewer can decide whether the plan requires human approval before application.

Applying a semantic edit plan MUST NOT mutate the semantic store directly. The tool applies the proposed source edits, rebuilds from source, recomputes the semantic store and all affected artifacts, and rejects the plan unless all preconditions still hold and the observed semantic delta matches `expected_delta` exactly.

A plan with `applicability = "machine_applicable"` MUST be `atomicity = "all_or_nothing"`. A failed machine-applicable plan MUST leave source text, semantic artifacts, manifests, and policy artifacts unchanged except for diagnostic output and a `strata.semantic_edit_application` artifact describing the failed attempt.

A plan MUST NOT claim that a capability, authority flow, effect, may-behavior, determinism source, protocol regime, archive boundary, unsafe obligation, trust claim, or profile requirement is unchanged unless the rebuilt semantic store verifies that fact.

Concurrent or multi-agent plan application is serialized by the applying tool. A plan whose base source root, semantic manifest, authority manifest, protocol manifest, read set, write set, or required witness is stale MUST be rejected, rebased, or returned for review according to its recorded `stale_snapshot_behavior` and `rebase_policy`. Rebase is never implicit for machine-applicable plans unless the plan explicitly admits rebase and the rebased plan receives a new hash.

A semantic edit application records the application event. The canonical artifact schema is `strata.semantic_edit_application` in Section 20.30. Application artifacts form plan history for audit and evaluation. They are not source text and are not semantic proof of correctness by themselves.

The canonical standalone semantic-diff artifact is `strata.semantic_diff` in Section 20.29. A semantic edit plan's `expected_delta` and an application's observed delta SHOULD be expressible as or reference standalone semantic diffs when the delta is used outside a single diagnostic or single plan.

Source remains authoritative after plan application.

### 19.7 Tooling event stream profile

`strata.tooling.agent_api.v1` is an optional tooling profile for agents, IDEs, harnesses, and build systems that need an append-only event stream over Strata artifacts.

The profile defines events for:

- `candidate_submitted`
- `diagnostic_set_emitted`
- `semantic_query_request_emitted`
- `semantic_query_response_emitted`
- `semantic_diff_emitted`
- `semantic_edit_plan_emitted`
- `semantic_edit_plan_rebased`
- `semantic_edit_plan_rejected_conflict`
- `semantic_edit_plan_rejected_stale`
- `semantic_edit_plan_regenerated`
- `semantic_edit_application_emitted`
- `equivalence_witness_invalidated`
- `artifact_emitted`
- `runtime_observation_imported`
- `harness_iteration_recorded`

Tooling events MUST reference canonical artifacts by hash whenever such artifacts exist. Plan rejection, rebase, regeneration, and equivalence-witness invalidation events MUST reference the affected plan, application, witness, diagnostic set, semantic manifest, or source root hash when such an artifact exists. The event stream is a coordination and audit surface only. It MUST NOT be treated as the source of truth for source text, typed IR, semantic hashes, manifests, policy decisions, or runtime behavior.

The canonical tooling-event artifact schema is `strata.tooling_event` in Section 20.32.

---

<a name="strata-v0-16-0-20-artifact-schemas-and-canonical-encoding"></a>
## 20. Artifact schemas and canonical encoding

All machine artifacts use `scbor-v1`, Strata’s deterministic CBOR profile. Canonical `.scbor` schema files, conformance vectors, and schema fingerprints are derived from the definitions in this section using the canonical schema-generation procedure; implementations use the generated forms, not the prose, as the authoritative schema surface.

JSON renderings are informational only and are not hashed.

### 20.1 `scbor-v1`

`scbor-v1` is defined as:

1. RFC 8949 deterministic-encoding requirements as the base;
2. **not** the length-first map-ordering variant;
3. the additional restrictions below.

#### 20.1.1 General restrictions

- preferred serialization MUST be used;
- indefinite-length items MUST NOT appear;
- map keys MUST be sorted in bytewise lexicographic order of their deterministic encodings;
- duplicate map keys are forbidden;
- unknown keys are forbidden unless a schema explicitly permits an `extensions` map;
- text strings MUST be valid UTF-8 and NFC-normalized before encoding;
- all timestamps are encoded as signed integer milliseconds since Unix epoch;
- machine artifacts MUST NOT contain floating-point values;
- machine artifacts MUST NOT contain CBOR tags inside hashed payloads;
- machine artifacts MAY contain only unsigned integers, negative integers, text strings, byte strings, arrays, maps, booleans, and null.

#### 20.1.2 Canonicalization pseudocode

The following pseudocode is normative:

```text
canon(node, schema):
  reject if node contains floating-point
  reject if node contains indefinite-length
  reject if node contains a CBOR tag in a hashed payload
  if node is text:
    normalize to NFC
    encode as UTF-8 text
  if node is timestamp:
    convert to signed integer milliseconds since Unix epoch
  if node is array:
    preserve schema-defined array ordering and canon() each element
  if node is map:
    reject duplicate keys after key canonicalization
    reject unknown keys unless schema permits extensions
    canon() each key and value
    sort pairs by canonical key bytes, lexicographically
    emit definite-length map in sorted order
  otherwise:
    emit preferred deterministic encoding for the primitive value
```

A conforming implementation MUST produce the same bytes as the algorithm above for the same logical artifact input.

#### 20.1.3 Conformance vectors

The normative conformance corpus MUST include byte-for-byte `scbor-v1` vectors, including:

- map-ordering examples;
- duplicate-key rejection examples;
- NFC normalization examples;
- timestamp encoding examples;
- full envelope examples;
- payload-hash versus signed-object-hash examples.

### 20.2 Artifact array-ordering conventions

Every array field in every hashed artifact MUST use one of exactly two ordering modes:

- **source order** — when declaration order is semantically relevant or explicitly preserved;
- **schema order** — when entries are sorted by an explicit key tuple given in the field definition.

If a field definition does not explicitly say source order, it uses schema order.

### 20.3 Common artifact envelope

Every machine artifact has this envelope:

- `schema_id: Text`
- `schema_version_major: U16`
- `schema_version_minor: U16`
- `artifact_kind: Text`
- `hash_alg: Text`
- `payload: Map`

A reader MUST reject unknown `schema_id` values and incompatible major versions.

Hashes are computed over the complete canonical `scbor-v1` bytes of the full unsigned artifact envelope unless a field explicitly names a signed-object hash target.

### 20.4 `strata.target_cfg`

Payload fields:

- `target_id: Text`
- `target_triple: Text`
- `mantle_runtime_version: Text`
- `archive_format_version: Text`
- `backend_id: Text`
- `backend_version: Text`
- `abi_mode: Text`
- `codegen_flags: [Text]` — schema order by text ascending
- `cpu_features_required: [Text]` — schema order by text ascending
- `cpu_features_forbidden: [Text]` — schema order by text ascending
- `link_mode: Text`
- `linker_id: Text`
- `linker_flags: [Text]` — source order
- `repro_mode: Bool`
- `extensions: Map?`

`target_cfg_hash` is the payload hash of this unsigned artifact envelope.

### 20.5 `strata.build_env`

Payload fields:

- `build_os: Text`
- `build_arch: Text`
- `locale: Text`
- `timezone: Text`
- `source_date_epoch_ms: I64?`
- `visible_env: [EnvVarEntry]` — schema order by `name`
- `aux_tools: [ToolVersionEntry]` — schema order by `(tool_id, version)`
- `extensions: Map?`

`EnvVarEntry` fields:

- `name: Text`
- `value: Text`

`ToolVersionEntry` fields:

- `tool_id: Text`
- `version: Text`

`build_env_hash` is the payload hash of this unsigned artifact envelope.

Any environment input that can affect a reproducible build MUST either be captured in `build_env` or be ignored.

### 20.6 `strata.build_recipe`

Payload fields:

- `package_id: Text`
- `compiler_id: Text`
- `compiler_version: Text`
- `backend_id: Text`
- `backend_mode: Text`
- `entry_roots: [Text]` — source order
- `requested_outputs: [Text]` — source order
- `enabled_profiles: [Text]` — schema order by text ascending
- `cluster_membership_required: [Text]` — schema order by text ascending
- `crypto_policy_id: Text`
- `optimization_profile: Text`
- `diagnostics_profile: Text`
- `user_flags: [Text]` — source order
- `trust_policy_payload_hashes: [Bytes]` — schema order ascending by bytes
- `trust_policy_signed_hashes: [Bytes]` — schema order ascending by bytes
- `build_policy_payload_hashes: [Bytes]` — schema order ascending by bytes
- `build_policy_signed_hashes: [Bytes]` — schema order ascending by bytes
- `extensions: Map?`

`build_recipe_hash` is the payload hash of this unsigned artifact envelope.

`build_recipe` captures build instructions and declared policy inputs. It is distinct from `target_cfg` and `build_env`.

### 20.7 `strata.semantic_manifest`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `build_recipe_hash: Bytes`
- `exports: [ExportEntry]` — schema order by `(symbol, kind)`

`ExportEntry` fields:

- `symbol: Text`
- `kind: Text`
- `ifacehash: Bytes`
- `implhash: Bytes`
- `normhash: Bytes?`
- `type_sig_repr: Text`
- `exact_effects: [Text]` — schema order by canonical effect order
- `may_behaviors: [Text]` — schema order by canonical behavior order
- `determinism_inferred: Text`
- `determinism_sources: [Text]` — schema order by canonical source order
- `determinism_asserted: Text?`
- `constant_time_asserted: Text?`
- `ifc_entry_pc: LabelEntry?`
- `capability_summary_hash: Bytes`
- `protocol_summary_hash: Bytes?`
- `required_profiles: [Text]` — schema order by text ascending
- `archive_typehashes: [TypeHashEntry]` — schema order by `(type_symbol, typehash)`
- `remote_spawn_authority_required: [Text]` — schema order by text ascending

`LabelEntry` fields:

- `conf_lattice_id: Text`
- `conf_element: Text`
- `int_lattice_id: Text`
- `int_element: Text`

### 20.8 `strata.assurance_summary`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `entries: [AssuranceSummaryEntry]` — schema order by `(symbol, kind, implhash)`

`AssuranceSummaryEntry` fields:

- `symbol: Text`
- `kind: Text`
- `implhash: Bytes`
- `trust_declared: [Text]` — schema order by text ascending
- `constant_time_asserted: Text?`
- `ifc_adapter_role: Text`
- `potential_direct_claim_dependencies: [ClaimDepEntry]` — schema order by `(claim_atom, source_symbol, source_implhash)`
- `potential_transitive_claim_dependencies: [ClaimDepEntry]` — schema order by `(claim_atom, source_symbol, source_implhash)`

`ifc_adapter_role` values are:

- `none`
- `input`
- `output`
- `mapping`

`ClaimDepEntry` fields:

- `source_symbol: Text`
- `source_implhash: Bytes`
- `claim_atom: Text`

### 20.9 `strata.assurance_realization`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `trust_policy_payload_hashes: [Bytes]` — schema order ascending by bytes
- `trust_policy_signed_hashes: [Bytes]` — schema order ascending by bytes
- `build_policy_payload_hashes: [Bytes]` — schema order ascending by bytes
- `build_policy_signed_hashes: [Bytes]` — schema order ascending by bytes
- `entries: [AssuranceRealizationEntry]` — schema order by `(symbol, kind, implhash)`

`AssuranceRealizationEntry` fields:

- `symbol: Text`
- `kind: Text`
- `implhash: Bytes`
- `trust_active: [Text]` — schema order by text ascending
- `trust_dependent: Bool`
- `effective_constant_time_assurance: Text`
- `activation_edges: [ClaimActivationEntry]` — schema order by `(claim_atom, source_implhash, activating_policy_payload_hash, activating_policy_signed_hash)`

`effective_constant_time_assurance` values are:

- `none`
- `checked`
- `trusted`

`ClaimActivationEntry` fields:

- `source_symbol: Text`
- `source_implhash: Bytes`
- `claim_atom: Text`
- `activating_policy_id: Text`
- `activating_policy_payload_hash: Bytes`
- `activating_policy_signed_hash: Bytes`

Changing from one policy that activates a claim to another policy that activates the same claim changes assurance realization if the activation edges differ.

### 20.10 `strata.authority_manifest`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `imports: [CapEntry]` — schema order by `(symbol, cap_kind, descriptor_repr)`
- `exports: [CapEntry]` — schema order by `(symbol, cap_kind, descriptor_repr)`
- `escapes: [EscapeEntry]` — schema order by `(source_symbol, cap_symbol, escape_kind, target_symbol)`
- `attenuations: [AttenuationEntry]` — schema order by `(source_symbol, input_cap_kind, output_cap_kind, input_descriptor_repr, output_descriptor_repr)`
- `derivations: [DerivationEntry]` — schema order by `(source_symbol, borrowed_cap_kind, derived_cap_kind, borrowed_descriptor_repr, derived_descriptor_repr)`
- `delegations: [DelegationEntry]` — schema order by `(source_symbol, cap_kind, descriptor_repr, target_process_symbol)`
- `cross_node_delegations: [DelegationEntry]` — schema order by `(source_symbol, cap_kind, descriptor_repr, target_process_symbol)`
- `cross_cluster_delegations: [DelegationEntry]` — schema order by `(source_symbol, cap_kind, descriptor_repr, target_process_symbol)`
- `membership_issuance: [MembershipIssuanceEntry]` — schema order by `(source_symbol, cluster_name, target_node)`
- `remote_spawns: [RemoteSpawnEntry]` — schema order by `(source_symbol, process_symbol, placement_repr)`
- `spawn_sites: [SpawnSiteEntry]` — schema order by `(source_symbol, process_symbol, spawn_kind, locality, supervisor_symbol)`
- `leases: [LeaseEntry]` — schema order by `(source_symbol, leased_cap_kind, descriptor_repr)`
- `downgrades: [DowngradeEntry]` — schema order by `(source_symbol, downgrade_kind, cap_kind)`

`CapEntry` fields:

- `symbol: Text`
- `cap_kind: Text`
- `descriptor_repr: Text`
- `shared: Bool`

`EscapeEntry` fields:

- `source_symbol: Text`
- `cap_symbol: Text`
- `escape_kind: Text`
- `target_symbol: Text?`

`AttenuationEntry` fields:

- `source_symbol: Text`
- `input_cap_kind: Text`
- `input_descriptor_repr: Text`
- `output_cap_kind: Text`
- `output_descriptor_repr: Text`

`DerivationEntry` fields:

- `source_symbol: Text`
- `borrowed_cap_kind: Text`
- `borrowed_descriptor_repr: Text`
- `derived_cap_kind: Text`
- `derived_descriptor_repr: Text`

`DelegationEntry` fields:

- `source_symbol: Text`
- `cap_kind: Text`
- `descriptor_repr: Text`
- `target_process_symbol: Text`

`MembershipIssuanceEntry` fields:

- `source_symbol: Text`
- `cluster_name: Text`
- `target_node: Text`
- `scope_repr: Text?`
- `validity_window_repr: Text?`

`RemoteSpawnEntry` fields:

- `source_symbol: Text`
- `process_symbol: Text`
- `placement_repr: Text`
- `required_cap_kind: Text?`
- `membership_cluster_name: Text?`

`SpawnSiteEntry` fields:

- `source_symbol: Text`
- `process_symbol: Text`
- `spawn_kind: Text`
- `locality: Text` — `local`, `remote`, `distributed`, or `upgrade`
- `supervisor_symbol: Text?`
- `required_cap_kind: Text?`
- `descriptor_repr: Text?`
- `placement_repr: Text?`
- `dynamic_reason: Text?`
- `policy_hash: Bytes?`

`spawn_kind` MUST be one of `lexical_supervisor_child`, `dynamic_local`, `dynamic_remote`, `simple_one_for_one_dynamic`, `distributed_supervisor_remote_child`, or `upgrade_orchestration_spawn`.

`LeaseEntry` fields:

- `source_symbol: Text`
- `leased_cap_kind: Text`
- `descriptor_repr: Text`

`DowngradeEntry` fields:

- `source_symbol: Text`
- `downgrade_kind: Text`
- `from_label: LabelEntry`
- `to_label: LabelEntry`
- `cap_kind: Text`

### 20.11 `strata.protocol_manifest`

Payload fields:

- `component_id: Text`
- `ports: [PortEntry]` — schema order by `(port_symbol, direction, regime)`
- `family_endpoints: [FamilyEndpointEntry]` — schema order by `(protocol_id, family_symbol, endpoint_symbol, endpoint_index_repr, process_symbol)`
- `family_bindings: [FamilyBindingEntry]` — schema order by `(protocol_id, family_symbol, parameter_bindings_hash)`

`PortEntry` fields:

- `port_symbol: Text`
- `direction: Text`
- `regime: Text`
- `protocol_id: Text?`
- `unchecked: Bool`
- `stub_profile: Text?`
- `stub_ifacehash: Bytes?`
- `partition_behavior: Text?`
- `delivery_guarantee: Text?`
- `ordering_guarantee: Text?`
- `client_cap_requirements: [CapRequirementEntry]` — schema order by `(requirement_kind, cap_kind, descriptor_repr)`
- `server_cap_requirements: [CapRequirementEntry]` — schema order by `(requirement_kind, cap_kind, descriptor_repr)`
- `message_cap_requirements: [MessageCapRequirementEntry]` — schema order by `(message_type_symbol, direction, cap_kind, descriptor_repr)`
- `connection_authority_mode: Text?`

`CapRequirementEntry` fields:

- `requirement_kind: Text` — `connect`, `endpoint`, `send`, `receive`, `dispatch`, or `reply`
- `cap_kind: Text`
- `descriptor_repr: Text`
- `optional: Bool`
- `policy_admission_required: Bool`

`MessageCapRequirementEntry` fields:

- `message_type_symbol: Text`
- `direction: Text` — `send`, `receive`, `dispatch`, or `reply`
- `cap_kind: Text`
- `descriptor_repr: Text`
- `optional: Bool`
- `policy_admission_required: Bool`

`FamilyEndpointEntry` fields:

- `port_symbol: Text`
- `protocol_id: Text`
- `family_symbol: Text`
- `parameter_bindings_hash: Bytes`
- `endpoint_symbol: Text`
- `endpoint_index_repr: Text?`
- `endpoint_count: U64?`
- `role_symbol: Text?`
- `process_symbol: Text?`
- `locality: Text` — `local`, `remote`, or `mixed`
- `placement_repr: Text?`
- `partition_behavior: Text`
- `delivery_guarantee: Text`
- `ordering_guarantee: Text`
- `stub_profile: Text?`
- `stub_ifacehash: Bytes?`

`FamilyBindingEntry` fields:

- `protocol_id: Text`
- `family_symbol: Text`
- `parameter_bindings_hash: Bytes`
- `parameter_bindings_repr_hash: Bytes`
- `endpoint_count: U64?`
- `ordering_guarantee: Text`
- `delivery_guarantee: Text`
- `partition_behavior: Text`

Invariants:

- `stub_profile` is present iff `stub_ifacehash` is present;
- both are absent for `unchecked` ports;
- toolchains claiming `strata.port.stub.v1` or `strata.port.remote_stub.v1` interoperability MUST emit the same `stub_ifacehash` for the same port contract and stub profile;
- `connection_authority_mode` is absent only when no connection authority requirement is declared; otherwise it is one of `none`, `client_required`, `server_required`, or `mutual_required`;
- every port authority requirement declared in source MUST appear in the corresponding `PortEntry`;
- every cross-node `family` endpoint MUST appear in `family_endpoints`;
- every `FamilyEndpointEntry.parameter_bindings_hash` MUST reference a `FamilyBindingEntry` for the same `(protocol_id, family_symbol, parameter_bindings_hash)` tuple;
- every remote or mixed `FamilyEndpointEntry` MUST have `stub_profile` and `stub_ifacehash` present.

### 20.12 `strata.unsafe_audit`

Payload fields:

- `package_id: Text`
- `unsafe_fns: [UnsafeFnEntry]` — schema order by `symbol`
- `unsafe_externs: [UnsafeExternEntry]` — schema order by `symbol`
- `unsafe_blocks: [UnsafeBlockEntry]` — schema order by `(enclosing_symbol, span)`
- `trusted_claims_active: [TrustedClaimEntry]` — schema order by `(symbol, claim_atom)`
- `trusted_claims_inactive: [TrustedClaimEntry]` — schema order by `(symbol, claim_atom)`
- `raw_pointer_ops: [PointerOpEntry]` — schema order by `(enclosing_symbol, span)`
- `transitive_unsafe_deps: [DepEntry]` — schema order by `(dep_symbol, dep_implhash)`

`UnsafeFnEntry` fields:

- `symbol: Text`
- `span: SpanEntry`
- `obligation_repr: Text?`

`UnsafeExternEntry` fields:

- `symbol: Text`
- `abi: Text`
- `span: SpanEntry`
- `repro_class: Text`

`UnsafeBlockEntry` fields:

- `enclosing_symbol: Text`
- `span: SpanEntry`

`TrustedClaimEntry` fields:

- `symbol: Text`
- `claim_atom: Text`
- `span: SpanEntry`

`PointerOpEntry` fields:

- `enclosing_symbol: Text`
- `operation_kind: Text`
- `span: SpanEntry`

`DepEntry` fields:

- `dep_symbol: Text`
- `dep_implhash: Bytes`

`SpanEntry` fields:

- `file_id: Text`
- `start_line: U32`
- `start_col: U32`
- `end_line: U32`
- `end_col: U32`


### 20.13 `strata.trust_policy`

Payload fields:

- `policy_id: Text`
- `auth_profile_id: Text`
- `scope: Text`
- `issued_at_ms: I64`
- `expires_at_ms: I64?`
- `entries: [TrustEntry]` — schema order by `(target_symbol, target_implhash, approved_claims, reviewer_id)`

`TrustEntry` fields:

- `target_symbol: Text`
- `target_implhash: Bytes`
- `approved_claims: [Text]` — schema order by text ascending
- `reviewer_id: Text`
- `justification_payload_hash: Bytes`
- `justification_signed_hash: Bytes?`
- `entry_expires_at_ms: I64?`

The payload’s `auth_profile_id` MUST match the signed-wrapper profile used for verification.

A **justification artifact** referenced by `justification_payload_hash` is an external document describing the review that authorized the approved claims for the target. Its format is implementation-defined; typical forms include text, Markdown, structured review records, or signed review objects. It is not a Strata artifact schema in this specification.

Rules:

- `justification_payload_hash` is the hash of the canonical unsigned bytes of the referenced justification artifact;
- `justification_signed_hash` is the hash of a signed container wrapping the justification artifact, when one exists;
- verifiers MUST treat justification artifacts as external evidence: a trust policy’s authenticity does not depend on retrieving them, but audit completeness does;
- storage and distribution of justification artifacts are out of scope for this specification.


### 20.14 `strata.build_policy`

Payload fields:

- `policy_id: Text`
- `auth_profile_id: Text`
- `scope: Text`
- `issued_at_ms: I64`
- `expires_at_ms: I64?`
- `required_profiles: [Text]` — schema order by text ascending
- `archive_typehashes: [TypeHashEntry]` — schema order by `(type_symbol, typehash)`
- `remote_spawn_authority_required: [Text]` — schema order by text ascending
- `forbid_unchecked_ports: Bool`
- `allow_active_trusted_claims: Bool`
- `allow_unsafe: Bool`
- `allowed_unsafe_symbol_prefixes: [Text]` — schema order by text ascending
- `constant_time_mode: Text` (`any` or `checked_only`)
- `require_repro_mode: Bool`
- `allow_host_dependent_ffi: Bool`
- `ifc_effect_mode: Text` (`allow_effectful`, `adapters_only`, `pure_only`)
- `publish_build_env: Bool`
- `publish_build_recipe: Bool`
- `publish_sensitive_env_names: [Text]` — schema order by text ascending
- `extensions: Map?`

The payload’s `auth_profile_id` MUST match the signed-wrapper profile used for verification.


### 20.15 `strata.lockfile`

Payload fields:

- `package_id: Text`
- `resolver_version: Text`
- `resolver_input_hash: Bytes`
- `dependencies: [DependencyEntry]` — schema order by `(package_id, symbol_root, ifacehash)`

`DependencyEntry` fields:

- `package_id: Text`
- `symbol_root: Text`
- `ifacehash: Bytes`
- `artifact_hash: Bytes`
- `required_profiles: [Text]` — schema order by text ascending
- `archive_typehashes: [TypeHashEntry]` — schema order by `(type_symbol, typehash)`
- `remote_spawn_authority_required: [Text]` — schema order by text ascending
- `backend_constraints: [Text]` — schema order by text ascending

`resolver_input_hash` is the payload hash of the canonical resolution request, including declared dependency constraints, registry or mirror configuration, and resolution-affecting policy knobs.

### 20.16 `strata.provenance`


Payload fields:

- `source_root_hash: Bytes`
- `package_id: Text`
- `lockfile_hash: Bytes`
- `resolver_input_hash: Bytes`
- `compiler_id: Text`
- `backend_id: Text`
- `target_cfg_hash: Bytes`
- `build_env_hash: Bytes`
- `build_recipe_hash: Bytes`
- `output_artifact_hashes: [Bytes]` — schema order ascending by bytes
- `semantic_manifest_hash: Bytes`
- `assurance_summary_hash: Bytes`
- `assurance_realization_hash: Bytes`
- `trust_policy_payload_hashes: [Bytes]` — schema order ascending by bytes
- `trust_policy_signed_hashes: [Bytes]` — schema order ascending by bytes
- `build_policy_payload_hashes: [Bytes]` — schema order ascending by bytes
- `build_policy_signed_hashes: [Bytes]` — schema order ascending by bytes
- `component_composition_hashes: [Bytes]` — schema order ascending by bytes

This artifact is the full local provenance view.


### 20.17 `strata.attestation_bundle`

Payload fields:

- `verification_mode: Text` (`reference_bundle` in this specification)
- `provenance_payload_hash: Bytes`
- `provenance_signed_hash: Bytes?`
- `semantic_manifest_hash: Bytes`
- `authority_manifest_hash: Bytes`
- `protocol_manifest_hash: Bytes`
- `unsafe_audit_hash: Bytes`
- `assurance_summary_hash: Bytes`
- `assurance_realization_hash: Bytes`
- `required_companion_artifacts: [Text]` — schema order by text ascending
- `signatures: [SignatureEntry]` — schema order by `(profile_id, key_id)`

`SignatureEntry` fields:

- `profile_id: Text`
- `key_id: Text`
- `signed_object_hash: Bytes`

Rules:

- an attestation bundle is a **signed reference bundle**, not a standalone proof artifact, unless a future profile says otherwise;
- the only `verification_mode` value defined in this specification is `reference_bundle`; verifiers MUST reject an attestation bundle whose `verification_mode` value is not recognized by the verifier;
- when attestation mode is enabled, at least one `SignatureEntry` MUST be present;
- `provenance_signed_hash` MAY be absent only when provenance is not separately signed; in that case verification relies on the attestation signature plus `provenance_payload_hash`;
- full verification of build claims requires availability of the referenced provenance payload and all referenced companion artifacts named above;
- payload-hash and signed-hash distinctions are normative and MUST be preserved by verifiers and publishers.

Signing format is implementation-defined unless a named portable profile is selected. The canonical payload structure defined above is normative; only the signed wrapper profile is selectable.


### 20.18 `strata.publication_bundle`

Payload fields:

- `publication_mode: Text` (`hashes_only`, `redacted`, `full`)
- `provenance_payload_hash: Bytes`
- `provenance_signed_hash: Bytes?`
- `attestation_payload_hash: Bytes?`
- `attestation_signed_hash: Bytes?`
- `published_artifacts: [Text]` — schema order by text ascending
- `published_build_env_hash: Bytes?`
- `published_build_recipe_hash: Bytes?`
- `redacted_env_names: [Text]` — schema order by text ascending
- `redaction_classes: [Text]` — schema order by text ascending
- `publication_build_policy_payload_hashes: [Bytes]` — schema order ascending by bytes
- `publication_build_policy_signed_hashes: [Bytes]` — schema order ascending by bytes

Rules:

- `publication_mode` is the canonical structured representation of publication state; the bundle does not carry free-form publication summary text;
- publication bundles are emitted only when publication filtering succeeds;
- if `attestation_payload_hash` is present, `attestation_signed_hash` MUST also be present;
- publication bundles define what was actually published and under which active build-policy hashes publication occurred.

Invariants per `publication_mode`:

- `hashes_only`:
  - `published_build_env_hash` MUST be absent;
  - `published_build_recipe_hash` MUST be absent;
  - `redacted_env_names` MUST be empty;
  - `redaction_classes` MUST be empty;
  - `published_artifacts` MAY list hash-referenced artifact kinds but MUST NOT include raw `build_env` or `build_recipe` contents;
- `redacted`:
  - at least one of `published_build_env_hash` or `published_build_recipe_hash` MUST be present;
  - at least one of `redacted_env_names` or `redaction_classes` MUST be non-empty;
  - any published artifact whose contents were reduced or masked MUST have a corresponding entry in `redaction_classes`;
- `full`:
  - `published_build_env_hash` MUST be present whenever `build_env` contents are published;
  - `published_build_recipe_hash` MUST be present whenever `build_recipe` contents are published;
  - `redacted_env_names` MUST be empty;
  - `redaction_classes` MUST be empty;
  - `full` mode MUST be permitted by active build policy through `publish_build_env` and `publish_build_recipe` as applicable.

A publication bundle that violates any of the invariants above MUST NOT be emitted; instead, publication fails closed per Section 24.6.

### 20.19 `strata.cluster_manifest`

Payload fields:

- `cluster_name: Text`
- `cluster_root_public_key_hash: Bytes`
- `member_issuers: [NodeKeyEntry]` — schema order by `node_id`
- `membership_required: [Text]` — schema order by text ascending
- `partition_policy_id: Text?`
- `crypto_policy_id: Text`
- `extensions: Map?`

### 20.20 `strata.archive_manifest`

Payload fields:

- `archive_format_version: Text`
- `endianness: Text` — MUST be `little`
- `alignment_profile: Text`
- `typehash_alg: Text` — MUST be `sha-384`
- `types: [TypeHashEntry]` — schema order by `(type_symbol, typehash)`
- `extensions: Map?`

`TypeHashEntry` fields:

- `type_symbol: Text`
- `typehash: Bytes`
- `archive_layout_hash: Bytes`
- `version_stamp: Text?`

Split of responsibility:

- Strata owns the canonical archive manifest schema, the meaning of `archive_format_version`, the typehash-to-layout binding, and byte-level portability requirements for values crossing source, package, persistence, or node boundaries.
- Mantle owns runtime validation strategy, node-local archive access mechanics, and any in-memory object-layout ABI used after successful validation.
- A Mantle archive-access ABI MUST NOT change Strata archive bytes, `archive_layout_hash`, or validation acceptance without a new Strata `archive_format_version` or an explicitly declared compatibility profile.

### 20.21 `strata.crypto_manifest`

Payload fields:

- `crypto_policy_id: Text`
- `signature_algorithms: [Text]` — schema order by text ascending
- `kem_algorithms: [Text]` — schema order by text ascending
- `hash_algorithms: [Text]` — schema order by text ascending
- `symmetric_algorithms: [Text]` — schema order by text ascending
- `denied_algorithms: [Text]` — schema order by text ascending
- `extensions: Map?`

The base cryptographic profile requires:

- signatures: `ML-DSA-65` or a stronger policy-admitted ML-DSA parameter set;
- high-latency or long-lived root signatures MAY use a policy-admitted SLH-DSA parameter set when the policy explicitly accepts its size and performance costs;
- key establishment: `ML-KEM-768` or `Hybrid<X25519, ML-KEM-768>` during a policy-declared transition window;
- supplemental or future KEMs, including HQC-family identifiers, MAY appear only when a named cryptographic policy admits them and defines downgrade behavior, transcript binding, artifact naming, and interoperability rules;
- hashes: `SHA-384` or `SHA-512`;
- MACs: `HMAC-SHA-384` or `HMAC-SHA-512`;
- bulk encryption: `AES-256-GCM` or another policy-admitted AES-256 authenticated-encryption mode.

Classical-only cryptographic primitives are not permitted in the core profile. Hybrid key establishment is a transition mechanism, not permission to accept a classical-only fallback.

A crypto manifest MUST distinguish required algorithms, allowed transition algorithms, denied algorithms, and policy-admitted experimental or future algorithms. The compiler and admission tooling MUST reject an artifact whose declared cryptographic requirements are not satisfied by the active policy.

### 20.22 `strata.equiv_witness`

Common envelope values:

- `schema_id: "strata.equiv_witness"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "equivalence_witness"`
- `hash_alg: "sha-384"`

Payload fields:

- `witness_kind: Text` — `test_backed` in this specification
- `equivalence_level: U8` — MUST be `3` for `test_backed`
- `lhs_symbol: Text`
- `lhs_ifacehash: Bytes`
- `lhs_implhash: Bytes`
- `rhs_symbol: Text`
- `rhs_ifacehash: Bytes`
- `rhs_implhash: Bytes`
- `test_suite_kind: Text`
- `test_suite_payload_hash: Bytes`
- `test_suite_signed_hash: Bytes?`
- `generator_hashes: [Bytes]` — schema order ascending by bytes
- `oracle_result_hashes: [Bytes]` — schema order ascending by bytes
- `runner_id: Text`
- `runner_version: Text`
- `target_cfg_hash: Bytes`
- `build_env_hash: Bytes`
- `effect_trace_mode: Text`
- `coverage_mode: Text`
- `sample_count: U64?`
- `campaign_seed_hash: Bytes?`
- `nondeterminism_controls: [Text]` — schema order by canonical determinism source order
- `result_payload_hash: Bytes`
- `coverage_summary_hash: Bytes?`
- `extensions: Map?`

`test_suite_kind` values are:

- `explicit_io_table`
- `property_based`
- `fuzz_campaign`
- `metamorphic`
- `mixed`

`effect_trace_mode` values are:

- `return_value_only`
- `projected_effect_trace`
- `exact_effect_trace`

`coverage_mode` values are:

- `none`
- `statement`
- `branch`
- `path_bounded`
- `mutation`
- `implementation_defined`

`generator_hashes` records property generators, fuzz generators, mutators, metamorphic relation generators, input-table generators, or workload generators that materially affect the tested input set. `oracle_result_hashes` records canonical oracle results used to decide equivalence. `sample_count` records the number of generated, fuzzed, sampled, or table entries actually evaluated when such a count is meaningful. `campaign_seed_hash` records the seed material for stochastic test generation when a seed exists.

`nondeterminism_controls` MUST name every determinism source whose value was fixed, simulated, seeded, mocked, recorded, or otherwise controlled by the test runner. A witness that controls filesystem observations MUST include `fs_observation`. A witness that controls mailbox, remote, port, driver, or external event message payloads MUST include `external_message`.

The referenced test-suite payload is an external or companion artifact whose canonical schema is implementation-defined unless separately standardized. A verifier of Level 3 equivalence need not execute the suite, but it MUST verify that the witness hashes, target configuration hash, build environment hash, runner identity, result payload hash, oracle result hashes, generator hashes, sample count where present, and compared implementation hashes match the claim being admitted.

A `strata.equiv_witness` artifact does not prove semantic equivalence. It records test-backed equivalence evidence at Level 3 only.

### 20.23 `strata.semantic_edit_plan`

Common envelope values:

- `schema_id: "strata.semantic_edit_plan"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "semantic_edit_plan"`
- `hash_alg: "sha-384"`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `plan_id: Text`
- `operation: Text`
- `base_source_root_hash: Bytes`
- `base_semantic_manifest_hash: Bytes`
- `base_authority_manifest_hash: Bytes?`
- `base_protocol_manifest_hash: Bytes?`
- `targets: [PlanTargetEntry]` — schema order by `(symbol, kind, before_ifacehash, before_implhash)`
- `preconditions: [PlanPreconditionEntry]` — schema order by `(kind, symbol, hash)`
- `read_set: [PlanAccessEntry]` — schema order by `(kind, symbol, artifact_kind, artifact_hash)`
- `write_set: [PlanAccessEntry]` — schema order by `(kind, symbol, artifact_kind, artifact_hash)`
- `conflict_policy: Text`
- `rebase_policy: Text`
- `stale_snapshot_behavior: Text`
- `transformations: [PlanTransformationEntry]` — source order
- `expected_delta: SemanticDeltaEntry`
- `required_equivalence_level: U8`
- `witnesses: [EquivalenceWitnessRefEntry]` — schema order by `witness_hash`
- `proposed_text_edits: [TextEditEntry]` — source order
- `applicability: Text`
- `atomicity: Text`
- `estimated_scope: PlanEstimatedScopeEntry`
- `review_summary: PlanReviewSummaryEntry`
- `rationale_hash: Bytes?`
- `extensions: Map?`

`required_equivalence_level` MUST be one of `0`, `1`, `2`, or `3`.

`operation` MUST be one of the operation classes defined in Section 19.6 or an implementation-defined extension value namespaced outside `strata.`. A plan whose operation is unknown to the applying tool MUST NOT be treated as machine-applicable.

`applicability` values are:

- `machine_applicable`
- `review_required`
- `has_placeholders`
- `manual_only`

`atomicity` values are:

- `all_or_nothing`

`conflict_policy` values are:

- `reject_on_overlap`
- `reject_on_read_invalidation`
- `manual_review`

`rebase_policy` values are:

- `no_rebase`
- `tool_rebase_allowed`
- `manual_rebase_required`

`stale_snapshot_behavior` values are:

- `reject`
- `rebase_and_rehash`
- `manual_review`

`PlanTargetEntry` fields:

- `symbol: Text`
- `kind: Text`
- `before_ifacehash: Bytes?`
- `before_implhash: Bytes?`
- `before_typehash: Bytes?`
- `span: SpanEntry?`

`PlanPreconditionEntry` fields:

- `kind: Text`
- `symbol: Text?`
- `hash: Bytes?`
- `predicate_repr: Text?`

`PlanAccessEntry` fields:

- `kind: Text`
- `symbol: Text?`
- `artifact_kind: Text?`
- `artifact_hash: Bytes?`
- `span: SpanEntry?`
- `scope_repr: Text?`

`kind` SHOULD name the semantic fact category, such as `symbol`, `ifacehash`, `implhash`, `typehash`, `effect_summary`, `may_behavior_summary`, `determinism_summary`, `authority_edge`, `spawn_site`, `mailbox_policy`, `port_authority_requirement`, `component_binding`, `protocol_boundary`, `archive_boundary`, `profile_requirement`, `diagnostic`, or `source_span`.

`PlanTransformationEntry` fields:

- `kind: Text`
- `source_symbol: Text?`
- `target_symbol: Text?`
- `detail_repr: Text`

`PlanEstimatedScopeEntry` fields:

- `estimated_symbols_affected: U64`
- `estimated_components_affected: U64`
- `estimated_source_files_affected: U64`
- `authority_edges_affected: U64`
- `protocol_boundaries_affected: U64`
- `port_boundaries_affected: U64`
- `runtime_features_affected: [Text]` — schema order by text ascending
- `profile_requirements_affected: [Text]` — schema order by text ascending

`PlanReviewSummaryEntry` fields:

- `requires_human_approval: Bool`
- `risk_tags: [Text]` — schema order by text ascending
- `security_sensitive: Bool`
- `authority_widening_possible: Bool`
- `protocol_compatibility_risk: Bool`
- `runtime_behavior_risk: Bool`
- `review_notes_hash: Bytes?`

`risk_tags` SHOULD use stable, machine-readable labels such as `authority`, `protocol`, `determinism`, `external_message`, `runtime_feature`, `archive`, `profile`, `unsafe`, `trust_policy`, `component_boundary`, and `distributed_operation`.

`SemanticDeltaEntry` fields:

- `symbols_added: [Text]` — schema order by text ascending
- `symbols_removed: [Text]` — schema order by text ascending
- `ifacehash_changes: [HashChangeEntry]` — schema order by `(symbol, before_hash, after_hash)`
- `implhash_changes: [HashChangeEntry]` — schema order by `(symbol, before_hash, after_hash)`
- `typehash_changes: [HashChangeEntry]` — schema order by `(symbol, before_hash, after_hash)`
- `exact_effect_delta: [EffectDeltaEntry]` — schema order by `(symbol, effect, direction)`
- `may_behavior_delta: [BehaviorDeltaEntry]` — schema order by `(symbol, behavior, direction)`
- `determinism_delta: [DeterminismDeltaEntry]` — schema order by `(symbol, source_label, direction)`
- `capability_delta: [CapabilityDeltaEntry]` — schema order by `(symbol, cap_kind, descriptor_repr, direction)`
- `mailbox_policy_delta: [MailboxPolicyDeltaEntry]` — schema order by `(process_symbol, before_policy_repr, after_policy_repr)`
- `profile_requirement_delta: [ProfileRequirementDeltaEntry]` — schema order by `(symbol, profile_name, direction)`
- `authority_flow_delta_hash: Bytes?`
- `port_authority_delta_hash: Bytes?`
- `component_binding_delta_hash: Bytes?`
- `protocol_delta_hash: Bytes?`
- `archive_delta_hash: Bytes?`
- `unsafe_audit_delta_hash: Bytes?`
- `assurance_summary_delta_hash: Bytes?`

`HashChangeEntry` fields:

- `symbol: Text`
- `before_hash: Bytes?`
- `after_hash: Bytes?`

`EffectDeltaEntry` fields:

- `symbol: Text`
- `effect: Text`
- `direction: Text` — `added`, `removed`, or `unchanged_verified`

`BehaviorDeltaEntry` fields:

- `symbol: Text`
- `behavior: Text`
- `direction: Text` — `added`, `removed`, or `unchanged_verified`

`DeterminismDeltaEntry` fields:

- `symbol: Text`
- `before_class: Text?`
- `after_class: Text?`
- `source_label: Text?`
- `direction: Text` — `added`, `removed`, or `unchanged_verified`

`CapabilityDeltaEntry` fields:

- `symbol: Text`
- `cap_kind: Text`
- `descriptor_repr: Text`
- `direction: Text` — `added`, `removed`, `narrowed`, `widened`, or `unchanged_verified`

`MailboxPolicyDeltaEntry` fields:

- `process_symbol: Text`
- `before_policy_repr: Text?`
- `after_policy_repr: Text?`
- `direction: Text` — `added`, `removed`, `changed`, or `unchanged_verified`

`ProfileRequirementDeltaEntry` fields:

- `symbol: Text`
- `profile_name: Text`
- `direction: Text` — `added`, `removed`, or `unchanged_verified`

`EquivalenceWitnessRefEntry` fields:

- `witness_hash: Bytes`
- `witness_schema_id: Text`
- `equivalence_level: U8`

`TextEditEntry` fields:

- `file_id: Text`
- `span: SpanEntry`
- `replacement_text_hash: Bytes`
- `replacement_text: Text?`

`replacement_text_hash` is the hash of the exact replacement bytes under UTF-8 encoding. If `replacement_text` is absent, the plan is not machine-applicable unless the applying tool has an authenticated side channel for the replacement bytes and verifies that hash before application.

A tool applying a `strata.semantic_edit_plan` MUST rebuild from source and compare the observed semantic delta with `expected_delta` before admitting the result. The application attempt MUST be representable as a `strata.semantic_edit_application` artifact when the plan is used by a diagnostic, harness, agent tooling profile, or publication workflow.

### 20.24 `strata.diagnostic_set`

Common envelope values:

- `schema_id: "strata.diagnostic_set"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "diagnostic_set"`
- `hash_alg: "sha-384"`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `compiler_id: Text`
- `toolchain_version: Text`
- `build_recipe_hash: Bytes`
- `target_cfg_hash: Bytes`
- `build_env_hash: Bytes`
- `runtime_feature_declaration_hash: Bytes?`
- `policy_input_set_hash: Bytes?`
- `diagnostic_catalog_hash: Bytes`
- `diagnostics: [DiagnosticEntry]` — schema order by `(diagnostic_occurrence_hash, stable_code, severity, primary_span, summary_hash)`
- `extensions: Map?`

`DiagnosticEntry` fields:

- `stable_code: Text`
- `diagnostic_occurrence_hash: Bytes`
- `severity: Text`
- `primary_span: SpanEntry?`
- `secondary_spans: [SpanEntry]` — source order
- `summary_hash: Bytes`
- `text_fix_hash: Bytes?`
- `semantic_fix_plan_hash: Bytes?`
- `semantic_fix_expected_delta_hash: Bytes?`
- `related_symbols: [Text]` — schema order by text ascending
- `related_hashes: [Bytes]` — schema order ascending by bytes
- `applicability: Text`
- `failed_obligation: ObligationEntry?`

`ObligationEntry` fields:

- `obligation_kind: Text`
- `subject_symbol: Text?`
- `subject_hash: Bytes?`
- `expected_condition_repr: Text`
- `observed_condition_repr: Text`

If `applicability` is `machine_applicable`, `semantic_fix_plan_hash` and `semantic_fix_expected_delta_hash` MUST both be present and MUST satisfy the diagnostic rules in Section 19.3.

`diagnostic_occurrence_hash` MUST be computed according to Section 19.3 and MUST be stable across repeated builds with the same diagnostic occurrence context.

### 20.25 `strata.semantic_query_response`

Common envelope values:

- `schema_id: "strata.semantic_query_response"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "semantic_query_response"`
- `hash_alg: "sha-384"`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `build_recipe_hash: Bytes`
- `target_cfg_hash: Bytes`
- `query_request_hash: Bytes`
- `query_kind: Text`
- `query_parameters_hash: Bytes`
- `active_policy_input_set_hash: Bytes?`
- `composition_hashes: [Bytes]` — schema order ascending by bytes
- `result_ordering_version: Text`
- `results: [SemanticQueryResultEntry]` — query-defined order from Section 19.1.1
- `truncated: Bool`
- `extensions: Map?`

`SemanticQueryResultEntry` fields:

- `symbol: Text?`
- `kind: Text?`
- `ifacehash: Bytes?`
- `implhash: Bytes?`
- `typehash: Bytes?`
- `descriptor_repr: Text?`
- `edge_kind: Text?`
- `diagnostic_code: Text?`
- `artifact_hash: Bytes?`
- `undecidable: Bool`
- `detail_hash: Bytes?`

A query response with `truncated = true` MUST NOT be used as evidence of absence. Implementations MUST provide a way to request an untruncated response for conformance fixtures and local audit tooling, subject to resource limits that are surfaced as diagnostics rather than silent truncation.

`query_request_hash` MUST identify the canonical `strata.semantic_query_request` artifact whose package, component, build recipe, target configuration, runtime feature declaration, active policy input set, composition set, query kind, and query parameters produced the response. If a response is retained without the corresponding request artifact, it is incomplete as audit evidence.

### 20.26 `strata.component_composition`

Common envelope values:

- `schema_id: "strata.component_composition"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "component_composition"`
- `hash_alg: "sha-384"`

Payload fields:

- `composition_id: Text`
- `deployment_id: Text?`
- `package_id: Text?`
- `components: [ComponentInstanceEntry]` — schema order by `(component_instance_id, component_symbol, component_ifacehash)`
- `capability_bindings: [CapabilityBindingEntry]` — schema order by `(consumer_component_id, import_symbol, provider_component_id, export_symbol)`
- `interface_bindings: [InterfaceBindingEntry]` — schema order by `(consumer_component_id, import_symbol, provider_component_id, export_symbol)`
- `port_bindings: [PortBindingEntry]` — schema order by `(consumer_component_id, consumer_port_symbol, provider_component_id, provider_port_symbol)`
- `runtime_feature_bindings: [RuntimeFeatureBindingEntry]` — schema order by `(component_instance_id, feature_name)`
- `archive_format_bindings: [ArchiveFormatBindingEntry]` — schema order by `(component_instance_id, type_symbol, typehash)`
- `crypto_policy_bindings: [CryptoPolicyBindingEntry]` — schema order by `(component_instance_id, policy_id)`
- `cross_component_authority_edges: [AuthorityEdgeEntry]` — schema order by `(source_component_id, sink_component_id, cap_kind, descriptor_repr)`
- `unsatisfied_imports: [ImportEntry]` — schema order by `(component_instance_id, import_kind, import_symbol)`
- `admission_policy_hash: Bytes?`
- `admission_result: Text` — `admitted`, `rejected`, or `advisory`
- `diagnostic_set_hash: Bytes?`
- `extensions: Map?`

`ComponentInstanceEntry` fields:

- `component_instance_id: Text`
- `component_symbol: Text`
- `component_ifacehash: Bytes`
- `component_implhash: Bytes?`
- `package_id: Text`
- `required_runtime_features_hash: Bytes?`

`CapabilityBindingEntry` fields:

- `consumer_component_id: Text`
- `import_symbol: Text`
- `required_cap_kind: Text`
- `required_descriptor_repr: Text`
- `provider_component_id: Text`
- `export_symbol: Text?`
- `provided_cap_kind: Text`
- `provided_descriptor_repr: Text`
- `binding_relation: Text` — `equal`, `narrowed`, `policy_admitted`, or `rejected`
- `proof_or_policy_hash: Bytes?`

`InterfaceBindingEntry` fields:

- `consumer_component_id: Text`
- `import_symbol: Text`
- `required_ifacehash: Bytes`
- `provider_component_id: Text`
- `export_symbol: Text`
- `provided_ifacehash: Bytes`
- `compatibility_relation: Text` — `equal`, `declared_compatible`, or `rejected`

`PortBindingEntry` fields:

- `consumer_component_id: Text`
- `consumer_port_symbol: Text`
- `provider_component_id: Text`
- `provider_port_symbol: Text`
- `protocol_id: Text?`
- `regime: Text`
- `stub_profile: Text?`
- `stub_ifacehash: Bytes?`
- `partition_behavior: Text?`
- `delivery_guarantee: Text?`
- `ordering_guarantee: Text?`
- `port_authority_requirements_hash: Bytes?`
- `family_binding_hash: Bytes?`
- `binding_result: Text` — `admitted`, `rejected`, or `policy_admitted`

`RuntimeFeatureBindingEntry` fields:

- `component_instance_id: Text`
- `feature_name: Text`
- `required_value_repr: Text?`
- `provided_value_repr: Text?`
- `satisfied: Bool`

`ArchiveFormatBindingEntry` fields:

- `component_instance_id: Text`
- `type_symbol: Text`
- `typehash: Bytes`
- `archive_format: Text`
- `satisfied: Bool`

`CryptoPolicyBindingEntry` fields:

- `component_instance_id: Text`
- `policy_id: Text`
- `required_algorithm: Text?`
- `admitted: Bool`
- `policy_hash: Bytes?`

`AuthorityEdgeEntry` fields:

- `source_component_id: Text`
- `source_symbol: Text?`
- `sink_component_id: Text`
- `sink_symbol: Text?`
- `edge_kind: Text`
- `cap_kind: Text`
- `descriptor_repr: Text`
- `narrowing_relation: Text?`

`ImportEntry` fields:

- `component_instance_id: Text`
- `import_kind: Text` — `capability`, `interface`, `port`, `runtime_feature`, `archive_format`, `crypto_policy`, `cluster_membership`, or `cross_cluster`
- `import_symbol: Text`
- `required_repr_hash: Bytes?`
- `reason_code: Text`

A composition with `admission_result = "admitted"` MUST have all binding result fields admitted or policy-admitted, no `rejected` binding entries, and an empty `unsatisfied_imports` array. A composition with rejected bindings MUST have `admission_result = "rejected"` unless policy explicitly requests an advisory artifact.

### 20.27 `strata.diagnostic_catalog`

Common envelope values:

- `schema_id: "strata.diagnostic_catalog"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "diagnostic_catalog"`
- `hash_alg: "sha-384"`

Payload fields:

- `catalog_version: Text`
- `toolchain_id: Text`
- `toolchain_version: Text`
- `codes: [DiagnosticCodeEntry]` — schema order by `code`
- `extensions: Map?`

`DiagnosticCodeEntry` fields:

- `code: Text`
- `severity_default: Text`
- `category: Text`
- `schema_version_introduced: Text`
- `message_template_hash: Bytes`
- `applicability_modes: [Text]` — schema order by text ascending
- `related_obligation_kinds: [Text]` — schema order by text ascending
- `deprecated: Bool`
- `replacement_code: Text?`

The `message_template_hash` is the hash of the canonical diagnostic template bytes, not a localized rendering. A diagnostic code whose `deprecated` field is `true` MAY still appear in old diagnostic-set artifacts but SHOULD NOT be emitted for new diagnostics unless a compatibility mode requires it.


### 20.28 `strata.semantic_query_request`

Common envelope values:

- `schema_id: "strata.semantic_query_request"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "semantic_query_request"`
- `hash_alg: "sha-384"`

Payload fields:

- `package_id: Text`
- `component_id: Text?`
- `build_recipe_hash: Bytes`
- `target_cfg_hash: Bytes`
- `runtime_feature_declaration_hash: Bytes?`
- `active_policy_input_set_hash: Bytes?`
- `composition_hashes: [Bytes]` — schema order ascending by bytes
- `query_kind: Text`
- `query_parameters: Map`
- `query_parameters_hash: Bytes`
- `requested_untruncated: Bool`
- `resource_limit_policy_hash: Bytes?`
- `result_ordering_version: Text`
- `requester_id_hash: Bytes?`
- `extensions: Map?`

`query_parameters_hash` is the SHA-384 hash of the canonical `scbor-v1` encoding of `query_parameters`. A request with `requested_untruncated = true` MAY still receive a truncated response only when the toolchain emits a diagnostic explaining the resource limit that prevented completion.

### 20.29 `strata.semantic_diff`

Common envelope values:

- `schema_id: "strata.semantic_diff"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "semantic_diff"`
- `hash_alg: "sha-384"`

Payload fields:

- `diff_id: Text`
- `package_id: Text`
- `component_id: Text?`
- `before_source_root_hash: Bytes?`
- `after_source_root_hash: Bytes?`
- `before_semantic_manifest_hash: Bytes?`
- `after_semantic_manifest_hash: Bytes?`
- `before_authority_manifest_hash: Bytes?`
- `after_authority_manifest_hash: Bytes?`
- `before_protocol_manifest_hash: Bytes?`
- `after_protocol_manifest_hash: Bytes?`
- `delta: SemanticDeltaEntry`
- `equivalence_claims: [EquivalenceWitnessRefEntry]` — schema order by `witness_hash`
- `diagnostic_set_hash: Bytes?`
- `rendering_profile: Text?`
- `extensions: Map?`

A semantic diff is valid as evidence only for the artifact roots it names. If either side of the comparison is omitted, the omission MUST be intentional and explained by policy or diagnostic evidence outside the diff payload.

### 20.30 `strata.semantic_edit_application`

Common envelope values:

- `schema_id: "strata.semantic_edit_application"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "semantic_edit_application"`
- `hash_alg: "sha-384"`

Payload fields:

- `application_id: Text`
- `package_id: Text`
- `component_id: Text?`
- `plan_hash: Bytes`
- `applicator_id_hash: Bytes?`
- `application_mode: Text`
- `before_source_root_hash: Bytes`
- `after_source_root_hash: Bytes?`
- `before_semantic_manifest_hash: Bytes`
- `after_semantic_manifest_hash: Bytes?`
- `observed_delta_hash: Bytes?`
- `expected_delta_hash: Bytes`
- `result: Text`
- `failure_class: Text?`
- `diagnostic_set_hash: Bytes?`
- `human_review_hash: Bytes?`
- `superseded_plan_hashes: [Bytes]` — schema order ascending by bytes
- `timestamp_ms: U64?`
- `extensions: Map?`

`application_mode` values are:

- `machine_applicable`
- `reviewed_machine_application`
- `manual_application_recorded`
- `dry_run`

`result` values are:

- `applied`
- `rejected_precondition`
- `rejected_delta_mismatch`
- `rejected_equivalence`
- `rejected_policy`
- `rejected_conflict`
- `rejected_stale_snapshot`
- `aborted`

An application with `result = "applied"` MUST include `after_source_root_hash`, `after_semantic_manifest_hash`, and `observed_delta_hash`. A rejected application MUST include either `failure_class`, `diagnostic_set_hash`, or both.

### 20.31 `strata.schema_catalog`

Common envelope values:

- `schema_id: "strata.schema_catalog"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "schema_catalog"`
- `hash_alg: "sha-384"`

Payload fields:

- `catalog_id: Text`
- `catalog_version: Text`
- `toolchain_id: Text?`
- `toolchain_version: Text?`
- `schema_entries: [SchemaEntry]` — schema order by `(schema_id, schema_version_major, schema_version_minor)`
- `conformance_vector_hashes: [Bytes]` — schema order ascending by bytes
- `schema_generation_procedure_hash: Bytes`
- `extensions: Map?`

`SchemaEntry` fields:

- `schema_id: Text`
- `schema_version_major: U16`
- `schema_version_minor: U16`
- `schema_fingerprint: Bytes`
- `artifact_kind: Text`
- `canonical_schema_payload_hash: Bytes`

A schema catalog is an artifact of the schema-generation procedure. It is not a substitute for the normative prose, but it is the canonical way to bind emitted artifacts to generated machine schemas and conformance vectors.

### 20.32 `strata.tooling_event`

Common envelope values:

- `schema_id: "strata.tooling_event"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "tooling_event"`
- `hash_alg: "sha-384"`

Payload fields:

- `event_id: Text`
- `stream_id: Text`
- `sequence: U64`
- `event_kind: Text`
- `producer_id_hash: Bytes?`
- `subject_artifact_hashes: [Bytes]` — schema order ascending by bytes
- `related_artifact_hashes: [Bytes]` — schema order ascending by bytes
- `source_root_hash: Bytes?`
- `semantic_manifest_hash: Bytes?`
- `timestamp_ms: U64?`
- `payload_hash: Bytes?`
- `extensions: Map?`

`event_kind` MUST be one of the event kinds admitted by `strata.tooling.agent_api.v1` or an implementation-defined extension value namespaced outside `strata.`. The admitted event kinds are `candidate_submitted`, `diagnostic_set_emitted`, `semantic_query_request_emitted`, `semantic_query_response_emitted`, `semantic_diff_emitted`, `semantic_edit_plan_emitted`, `semantic_edit_plan_rebased`, `semantic_edit_plan_rejected_conflict`, `semantic_edit_plan_rejected_stale`, `semantic_edit_plan_regenerated`, `semantic_edit_application_emitted`, `equivalence_witness_invalidated`, `artifact_emitted`, `runtime_observation_imported`, and `harness_iteration_recorded`. Event order is the stream sequence order; artifact meaning is determined by the referenced artifacts, not by event order alone.

### 20.33 `strata.schema_transition`

Common envelope values:

- `schema_id: "strata.schema_transition"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "schema_transition"`
- `hash_alg: "sha-384"`

Payload fields:

- `transition_id: Text`
- `from_schema_id: Text`
- `from_schema_version_major: U16`
- `from_schema_version_minor: U16`
- `from_schema_fingerprint: Bytes`
- `to_schema_id: Text`
- `to_schema_version_major: U16`
- `to_schema_version_minor: U16`
- `to_schema_fingerprint: Bytes`
- `compatibility_class: Text`
- `migration_kind: Text`
- `migration_artifact_hash: Bytes?`
- `rejection_rule_hash: Bytes?`
- `conformance_vector_hashes: [Bytes]` — schema order ascending by bytes
- `schema_catalog_hashes: [Bytes]` — schema order ascending by bytes
- `policy_hash: Bytes?`
- `audit_notes_hash: Bytes?`
- `extensions: Map?`

`compatibility_class` values are:

- `identical`
- `backward_compatible`
- `forward_compatible`
- `bidirectionally_compatible`
- `breaking`
- `rejected`

`migration_kind` values are:

- `identity`
- `lossless`
- `lossy`
- `manual`
- `unsupported`

A schema transition artifact records how one emitted artifact schema relates to another. It is required whenever a toolchain, publisher, harness, or admission controller claims compatibility, migration support, or intentional rejection between two schema fingerprints. Schema transition artifacts do not change source semantics or semantic hashes. They bind schema evolution to explicit migration or rejection evidence.

When `compatibility_class = "rejected"` or `migration_kind = "unsupported"`, `rejection_rule_hash` MUST be present. When `migration_kind` is `identity`, `lossless`, `lossy`, or `manual`, `migration_artifact_hash` MUST be present unless the migration behavior is fully specified by the schema-generation procedure and conformance vectors.

---

<a name="strata-v0-16-0-21-policy-artifacts-and-enforcement"></a>
## 21. Policy artifacts and enforcement

Strata uses two policy artifact families:

- trust policies;
- build/admission policies.

### 21.1 Whole-build artifact semantics

Canonical build artifacts are defined over the **final accepted build graph**.

For a successful build:

- semantic manifest,
- assurance summary,
- assurance realization,
- authority manifest,
- protocol manifest,
- cluster manifest,
- archive manifest,
- crypto manifest,
- unsafe audit,
- provenance,
- attestation,
- publication bundle,
- component-composition artifacts when composition admission is performed,
- diagnostic catalogs when diagnostics are emitted or published, and
- schema transition artifacts when schema migration, compatibility, or rejection claims are emitted

are all computed from the final accepted source/typed-IR graph plus the active build inputs and policy set.

Incremental compilers MAY cache internal work. They MUST emit artifacts byte-identical to a clean rebuild under the same inputs.

### 21.2 Trust policies

Trust policies activate trust claims according to Section 14.

Portable trust-policy authentication uses the mandatory post-quantum signing profile unless a stricter policy forbids that profile and replaces it with another post-quantum profile.

### 21.3 Build/admission policies

Build/admission policies govern deployment or build-time acceptance constraints such as:

- required security profiles;
- whether `unchecked` ports are forbidden;
- whether active trust claims are allowed;
- whether unsafe usage is allowed;
- whether `checked_only` constant-time is required;
- whether reproducible mode is mandatory;
- whether host-dependent FFI is allowed;
- whether effectful IFC-sensitive code is restricted to adapters or forbidden;
- required cluster membership for deployment;
- allowed cross-cluster federations;
- required `strata.upgrade.v1` for plugin-hosting applications;
- allowed cryptographic primitive versions;
- denied cryptographic primitive versions;
- partition-stance admission rules;
- allowed archive format versions;
- remote spawn placement constraints;
- component-composition admission constraints;
- port authority requirement admission constraints;
- family protocol endpoint compatibility constraints.

Multiple build policies MAY be combined only if their conjunction is well-defined and non-contradictory. Otherwise the build MUST fail.

### 21.4 Policy evaluation order

Policy evaluation occurs in this order:

1. trust-policy activation and authentication-profile verification;
2. exact language/profile checking;
3. archive derivation and type-hash compatibility checking;
4. cross-node authority-flow analysis;
5. cryptographic obligation checking;
6. build/admission policy enforcement;
7. assurance realization derivation;
8. reproducibility enforcement;
9. publication filtering and redaction, if publication mode is requested;
10. attestation and publication artifact emission.

This ordering is normative.

If publication filtering or redaction cannot satisfy all active build policies, publication fails closed.

When publication mode is requested as part of the current build invocation, such failure causes the invocation to fail after local build artifacts MAY have been produced but before any publication bundle or externally published artifact is emitted.

### 21.5 Policy and semantic identity boundary

Trust policies, build/admission policies, their activation state, their signatures, and their reviewers MUST NOT change `ifacehash`, `implhash`, or `normhash`.

Policies affect:

- whether a build is admitted;
- which assurance claims are active;
- assurance realizations;
- provenance, publication, and attestation contents;
- deployment eligibility under a given policy set;
- cluster admission;
- federation admission;
- cryptographic primitive admission;
- upgrade admission.

They do not change the language semantics of already accepted source.

<a name="strata-v0-16-0-22-foreign-interfaces"></a>
## 22. Foreign interfaces

FFI exists, but it is explicit and deliberately unpleasant. FFI across node boundaries is not supported in core Strata.

### 22.1 Forms

All foreign declarations are `unsafe extern`.

Example:

```strata
unsafe extern "c" fn c_read(
    fd: I32,
    buf: RawPtr<U8>,
    len: USize
) -> ISize
    ! [ffi] ~ [block] @nondet;
```

### 22.2 Required declaration metadata

Every foreign declaration MUST specify:

- ABI;
- exact parameter and return types;
- ownership contract;
- exact effect set;
- may-behavior set;
- required capabilities;
- explicit determinism assertion or default `@nondet`;
- reproducibility class.

### 22.3 Reproducibility classes for foreign/intrinsic code

Each foreign or intrinsic declaration MUST declare one of:

- `repro stable`
- `repro pinned(<target_cfg_hash>)`
- `repro host_dependent`

Meaning:

- `stable` — reproducible for the same source, toolchain, Mantle backend, target configuration, build environment, and build recipe;
- `pinned` — reproducible only when the referenced build target configuration hash matches, and when build environment and build recipe inputs are equal to those captured for the build;
- `host_dependent` — not reproducible across arbitrary hosts.

The surface syntax `repro pinned(<target_cfg_hash>)` carries only the target-configuration hash by design. The `build_env_hash` and `build_recipe_hash` equality requirements are imposed externally by the `repro`-mode check rather than by the declaration syntax. This asymmetry is intentional: `target_cfg` is the primary pin because it is the smallest input that must match exactly across deployments, while `build_env` and `build_recipe` are captured per build and enforced through the reproducibility check in Section 24.3 rather than through per-declaration pinning. Declarations that need finer-grained pinning MUST be rebuilt under matching `build_env` and `build_recipe` inputs, not through expanded surface syntax.


### 22.4 Additional rules

- borrowed references do not cross FFI;
- FFI calls cannot cross node boundaries in core Strata;
- raw pointer use requires unsafe context;
- capabilities cross FFI only through explicit host-handle ABIs;
- foreign calls are lower assurance than pure Strata code;
- any foreign declaration with trust claims MUST appear in the unsafe audit manifest;
- remote FFI requires a future profile and is rejected by default;
- `@constant_time(checked)` callables MUST NOT call FFI;
- `@constant_time(trusted)` callables MAY depend on FFI only through active `constant_time` trust claims, and the effective trusted classification is recorded in the assurance realization rather than inferred from source syntax alone.

---

<a name="strata-v0-16-0-23-compilation-model-and-runtime-contract"></a>
## 23. Compilation model and runtime contract

Strata is ahead-of-time compiled only. Mantle is the normative runtime target.

### 23.1 Pipeline

1. parse source
2. format-normalize
3. type check
4. ownership and borrow check
5. refinement and descriptor check
6. exact effect check
7. may-behavior check
8. determinism analysis
9. authority-flow summary
10. cross-node authority-flow analysis
11. placement-policy validation
12. archival derivation and type-hash computation
13. cryptographic obligation checks
14. protocol check
15. optional security-profile check
16. unsafe and policy check
17. compute hashes and semantic summaries
18. lower to typed IR
19. lower to Mantle target form
20. emit artifacts

### 23.2 Runtime contract

Mantle provides:

- cooperative process scheduling with watchdog safety net;
- mailbox management for local and remote processes;
- local and distributed supervision machinery;
- monotonic timers;
- capability dispatch;
- local and propagating revocation services;
- cluster membership subsystem;
- node-to-node transport;
- partition detection;
- code distribution;
- placement-policy evaluator;
- causality machinery;
- archival serialization runtime;
- optional debug protocol monitors.

Mantle MUST NOT alter source-visible semantics.

### 23.3 Scheduling and progress

The scheduling contract is architecture-neutral. A paired Mantle runtime MAY use cooperative, preemptive, or hybrid scheduling, but it MUST preserve Strata's scheduler-visible semantics, single-message process stepping, and the core Mantle weak-fairness and non-starvation obligations.

Interruption boundaries sufficient for fairness and observability MUST exist. They MAY be realized through compiler-inserted safepoints, runtime preemption, reduction budgets, or an equivalent mechanism, but the paired runtime feature declaration MUST identify the mechanism used for conformance and diagnosis.

Scheduler work windows are measured in reductions. The baseline window for generated safe Strata code is 2000 reductions unless the paired Mantle feature declaration reports another conforming value admitted by the companion runtime specification.

If a program or deployment policy requires bounded progress beyond core fairness, the paired runtime MUST claim `mantle.progress.v1`; otherwise compilation, binding, or admission MUST fail.

Long-running native operations, blocking effects, and FFI calls MUST NOT monopolize ordinary scheduler workers. If they cannot be made preemptible, they MUST execute on a dedicated blocking executor or an equivalent isolated helper substrate.

If the paired runtime provides non-progress containment through watchdogs, execution budgets, cooperative-progress enforcement, or equivalent means, termination on that path is an abnormal failure and MUST surface through diagnostics and observability. It MUST NOT imply message replay.

Operational obligations:

- scheduler workers MUST NOT perform unbounded blocking operations;
- allocation in hot paths SHOULD be bounded or amortized;
- timers are monotonic when exposed;
- the declared interruption-boundary or preemption model MUST satisfy the conformance corpus;
- operational percentile latency claims are implementation measurements, not hard language guarantees.

### 23.3.1 Erasable abstractions and explicit costs

Strata uses **erasable abstraction** as the precise form of the informal phrase "zero-cost abstraction". An abstraction is erasable only when the compiler can prove that removing the abstraction layer preserves the same source-visible behavior, artifact identity requirements, authority behavior, effect behavior, and failure behavior.

Runtime checks required for assurance are explicit costs, not failed optimizations. Capability validation, archive validation, policy admission, typehash checking, transport authentication, signature verification, partition observation, repository admission, upgrade migration, and observability emission MAY be optimized, cached, batched, or specialized only when the resulting behavior is equivalent to performing the required check at the specified boundary.

Any implementation that publishes performance claims MUST retain or publish a measured performance envelope that identifies the runtime feature declaration, target configuration, workload class, scheduler parameters, mailbox policy, transport profile, archive-validation mode, cryptographic profile, and measurement method used to produce the claim.

### 23.4 Memory management

There is no garbage collector in the core memory model.

Memory is managed through:

- ownership;
- borrowing;
- deterministic destruction;
- stack allocation;
- region allocation;
- arena allocation;
- move-only buffers;
- explicit shared immutable `Arc<T>`.

Dynamic allocation is not ambient from the effect system's perspective. Operations that request runtime-managed storage are tracked by the `alloc` exact effect unless the compiler proves that the storage is fixed-frame, stack-local, static, or entirely caller-provided.

Observable semantics MUST preserve:

- drop order;
- resource release points;
- type-visible behavior;
- capability lifetime semantics;
- lease validity semantics.

### 23.5 Output forms

Mantle toolchains MAY produce:

- native executables;
- static libraries;
- dynamic libraries;
- sandboxed component artifacts;
- deployment bundles;
- other ahead-of-time outputs that preserve Strata and Mantle semantics.

Output form variety is not runtime-behavior variability.

### 23.6 Archival serialization

Strata messages and persisted values use an archival binary format derived from the type system.

Properties:

- archives are position-independent;
- archives use relative pointers, not absolute addresses;
- archives are portable little-endian;
- alignment is specified by the archive-format version;
- each archived value carries or is associated with a `typehash` prefix;
- archives are validated once on receipt;
- validated archives may be accessed directly without copying when alignment and lifetime permit;
- serialization is derived by the compiler from type declarations;
- author-provided encoding code is not part of the default archive path.

Operations:

```strata
fn archive<T: Archive>(value: T) -> Archive<T>
    ! [] ~ [] @det;

fn validate_archive<T: Archive>(bytes: &[U8])
    -> Result<&Archive<T>, ArchiveValidationError>
    ! [] ~ [] @det;

fn to_owned<T: Archive>(archived: &Archive<T>) -> T
    ! [] ~ [] @det;
```

Validation is a trust boundary. A malformed archive MUST be rejected before typed access.

Strata specifies the portable archive bytes and their semantic validation requirements. Mantle specifies how a validated archive is mapped into runtime memory and when direct access, copying, pinning, or rejection occurs. The two specifications meet at the validated `Archive<T>` boundary; neither side may silently redefine that boundary.


### 23.7 Transport

Base node-to-node transport requirements:

- node-to-node transport MUST be `mantle.transport.strict.v1` or a Mantle transport profile with equivalent mutually authenticated channel semantics admitted by policy;
- authenticated and encrypted transport is mandatory;
- mutual node authentication is mandatory;
- key establishment uses `ML-KEM-768` or `Hybrid<X25519, ML-KEM-768>` during a policy-declared transition window;
- node identity verification uses ML-DSA public keys bound to `NodeId`;
- signatures use ML-DSA where a signature is required by the transport, repository, node-identity, membership, or artifact path;
- content hashes use SHA-384 or SHA-512;
- bulk encryption uses AES-256 authenticated encryption under the active crypto policy;
- plaintext transport is not permitted;
- server-authenticated-only TLS is not permitted for node-to-node transport;
- transport transcript binding is mandatory;
- downgrade prevention is mandatory;
- node identity, cluster membership, and capability-bearing operation metadata MUST be bound to the authenticated session;
- session resumption MUST NOT skip identity, membership, cryptographic-policy, or revocation validation;
- 0-RTT data is forbidden unless a named future transport profile and active policy admit it for a closed set of idempotent operation classes; and
- transport possession is never authority by itself.

The default transport is QUIC with the required post-quantum or hybrid key establishment and mutual node authentication. TCP with TLS 1.3 fallback is permitted only when it is configured as mutual node authentication and satisfies the same authentication, encryption, transcript-binding, downgrade-prevention, and cryptographic-policy requirements.

Connection lifecycle, session resumption, congestion control, fallback timing, key update, and failure-surface mapping are Mantle engineering details constrained by the observable semantics above. Mantle MUST expose typed failure behavior rather than hiding transport failure behind unbounded retries.

### 23.8 Code distribution

The default code-distribution model is pre-shared code artifacts. A remote spawn succeeds only when the target node already has the required content-addressed module artifact or can obtain it through an admitted code-distribution path.

Signed-on-demand code distribution is opt-in and requires:

- content-addressed modules;
- ML-DSA module signatures;
- artifact provenance verification;
- archive and protocol manifest compatibility;
- policy admission.

On-demand code repository protocol details are resolved by Mantle. The Strata-level rule is that remote code execution requires a verified artifact identity and an admitted authority path.

### 23.9 Cluster membership subsystem

The cluster membership subsystem validates:

- `Cap<ClusterMember<C>>`;
- `Cap<ClusterAdmin<C>>`;
- `Cap<MemberIssuance<C>>`;
- member validity windows;
- member scope;
- revocation state;
- node public key binding;
- cluster root trust.

Membership changes are tracked with version vectors. Distributed supervision events use interval tree clocks. Cluster-propagating revocation uses vector-clock-derived propagation tracking.

Heartbeat and liveness details are Mantle runtime details constrained by lease metadata, partition detection, and observability requirements.

### 23.10 Partition detection

A partition is a network condition in which some cluster members cannot reach some other cluster members.

Mantle MUST surface partition events to:

- remote send and spawn operations;
- distributed supervisors;
- revocation propagation;
- cluster membership observability;
- policy enforcement where partition stance matters.

Partition detection is inherently nondeterministic. The runtime contract specifies observable outcomes and typed failure modes, not a single failure-detector algorithm.

<a name="strata-v0-16-0-24-build-outputs-publication-provenance-attestation-and-reproducibility"></a>
## 24. Build outputs, publication, provenance, attestation, and reproducibility

Every successful build emits local artifacts:

- compiled artifact;
- semantic manifest;
- assurance summary;
- assurance realization;
- authority manifest;
- protocol manifest;
- unsafe audit manifest;
- dependency lockfile;
- machine-readable diagnostics;
- local semantic store;
- `target_cfg`;
- `build_env`;
- `build_recipe`;
- full provenance statement;
- cluster manifest when cluster participation is declared;
- archive manifest;
- crypto manifest.

If attestation mode is enabled, the build also emits an attestation bundle.

If publication mode is enabled, the build emits a publication bundle.

### 24.1 Artifact visibility model

The default visibility classes are:

| Artifact | Default visibility | Publication rule |
|---|---|---|
| `target_cfg` | local only | publishable by policy |
| `build_env` | local only | publishable only by policy and often in redacted form |
| `build_recipe` | local only | publishable only by policy and often in redacted form |
| semantic, authority, protocol, unsafe, assurance manifests | local by default | publishable by policy |
| provenance | local by default | publishable by policy |
| cluster manifest | local by default | publishable by policy with membership redaction |
| archive manifest | publishable | required for cross-node compatibility review |
| crypto manifest | publishable | required for cryptographic policy review |
| attestation bundle | publishable when enabled and valid | publishable by policy |
| publication bundle | publishable when emitted | defines what was actually published |

### 24.2 Local capture versus publication

The following are local build-capture artifacts by default:

- `target_cfg`
- `build_env`
- `build_recipe`
- full provenance

Public publication MUST be policy-governed.

By default:

- `build_env` contents are local-only;
- `build_recipe` contents are local-only;
- publication bundles MAY expose only hashes unless build policy explicitly allows publication of contents.

Toolchains MUST NOT publish raw `build_env` or `build_recipe` contents unless allowed by active build policy.

### 24.3 `repro` mode

Strata defines a `repro` build mode.

In `repro` mode:

- semantic artifacts MUST be deterministic;
- binary artifacts MUST be byte-identical for the same source, lockfile, compiler identity, Mantle runtime identity, target configuration, build environment, build recipe, trust-policy set, and build-policy set;
- archive derivation MUST produce byte-identical archives for the same value of the same type under the same archive-format version;
- all reachable foreign or intrinsic declarations MUST be `repro stable` or matching `repro pinned`;
- `repro host_dependent` declarations are forbidden;
- if the toolchain cannot guarantee these conditions, the build fails.

### 24.4 Environment capture and leakage

Every environment variable, locale, timezone, or auxiliary tool input visible to the compiler or Mantle backend that can affect output bytes MUST either be captured in `build_env` or be ignored.

### 24.5 Attestation verification semantics

An attestation bundle in this specification is a **post-quantum signed reference bundle**.

It is not self-contained by default.

Verification therefore proceeds in two layers:

1. verify the attestation bundle’s own signatures and canonical payload bytes;
2. retrieve and verify the referenced provenance payload and all required companion artifacts named by the bundle.

If `provenance_signed_hash` is absent, the attestation still binds the provenance payload by `provenance_payload_hash`, but standalone provenance-signature verification is unavailable.

### 24.6 Publication filtering and failure semantics

Publication filtering and redaction are controlled by active build policy.

If publication filtering cannot satisfy policy, publication fails closed.

A failed publication step MUST NOT emit a publication bundle and MUST NOT externally publish any artifact claimed by that bundle.

Local build artifacts MAY remain available according to toolchain policy.

### 24.7 Assurance and reproducibility

Assurance status, policy activation, cluster admission, federation admission, and cryptographic policy admission are recorded in assurance realizations, provenance, publication bundles, and attestation, but they MUST NOT change semantic hashes.

### 24.8 Provenance, attestation, and publication hardening

A provenance payload records build facts. A signed provenance wrapper authenticates those facts. An attestation bundle binds selected provenance and companion-artifact hashes into an externally verifiable claim. A publication bundle records what was actually released and what was redacted.

These layers MUST NOT be collapsed by tooling:

- a payload hash is not a signed-object hash;
- a signed wrapper is not proof that every referenced artifact is available;
- a publication bundle is not valid if the publication step failed closed;
- redaction MUST be policy-governed and recorded;
- reproducible-build claims require enough captured build inputs for an independent rebuild attempt;
- incremental builds MUST produce byte-identical canonical artifacts to clean builds under the same accepted inputs; and
- build scripts, code generators, foreign tools, and procedural helpers, when admitted, MUST be captured, pinned, sandboxed, or rejected according to the active build policy.

Toolchains SHOULD emit provenance and attestation in forms that can be mapped to widely used supply-chain evidence frameworks, but the Strata artifact semantics defined here remain normative for Strata verification.

<a name="strata-v0-16-0-25-example-sketches"></a>
## 25. Example sketches

### 25.1 Core authority, process, protocol, and remote spawn example

```strata
module demo.worker;

type LogDir = Cap<FsRead<{"/var/log/myapp/"}>>;
type Stdout = Cap<StdioWrite<{stdout}>>;
type SpawnWorkers = Cap<Spawn<{Worker}>>;
type RemoteWorkers = Cap<NodeSpawn<GpuPlacement>>;
type ProdMember = Cap<ClusterMember<"production">>;

record Request {
    id: U64,
}

record Response {
    body: Bytes,
}

enum WorkerMsg {
    Handle(Request),
    Stop,
}

record WorkerState {
    logs: LogDir,
    out: Stdout,
    handled: U64,
}

protocol strict RequestReply {
    partition_behavior: reject;
    delivery_guarantee: at_most_once;
    ordering_guarantee: fifo_per_sender;

    state Idle {
        recv Request -> Waiting;
    }

    state Waiting {
        send Response -> Idle;
        send Error -> Idle;
    }
}

proc Worker mailbox bounded(1024_u32) {
    type State = WorkerState;
    type Msg = WorkerMsg;

    fn init(logs: LogDir, out: Stdout)
        -> WorkerState
        ! [] ~ [] @det {
        WorkerState {
            logs: logs,
            out: out,
            handled: 0_u64,
        }
    }

    fn step(state: WorkerState, msg: WorkerMsg)
        -> ProcResult<WorkerState>
        ! [fs, stdio_write] ~ [panic] @nondet {
        match msg {
            WorkerMsg::Handle(req) => {
                let body: Bytes = load_entry(state.logs, req.id);
                write_line(state.out, body);
                ProcResult::Continue(
                    WorkerState {
                        logs: state.logs,
                        out: state.out,
                        handled: state.handled + 1_u64,
                    }
                )
            }
            WorkerMsg::Stop => ProcResult::Stop(ExitReason::Normal)
        }
    }
}

fn start_remote_worker(
    remote: RemoteWorkers,
    member: ProdMember,
    logs: LogDir,
    out: Stdout,
) -> Result<RemotePid<Worker>, RemoteSpawnError<InitArgs<Worker>>>
    ! [spawn, net, dist]
    ~ [block]
    @nondet {
    let placement: Placement = Placement {
        region: Region::Exact("us-east"),
        colocation: Colocation::Any,
        load: LoadConstraint::BelowThreshold(0.7_f64),
        capabilities: CapabilityConstraint::None,
    };

    spawn_with_policy::<Worker>(placement, InitArgs::<Worker>(logs, out))
}

component worker_service {
    import cap logs: LogDir;
    import cap out: Stdout;
    import cap spawn_worker: SpawnWorkers;
    import cap remote_worker: RemoteWorkers;
    import cap member: ProdMember;

    require archive_format "strata.archive.v1";
    require crypto_policy "strata.crypto.pq_default.v1";

    export proc worker: Worker;
    export port api: strict RequestReply;
    export fn health() -> Bool ! [] ~ [] @pure;
}
```

### 25.2 Full callable modifier example

```strata
fn verify_block(data: Bytes, key: SecretKey)
    -> Bool
    ! [crypto]
    ~ []
    @det
    @constant_time(checked)
    ifc pc <= (secret, trusted)
    trust [side_effect_free] {
    true
}
```

### 25.3 Trust policy example

```json
{
  "schema_id": "strata.trust_policy",
  "schema_version_major": 1,
  "schema_version_minor": 0,
  "artifact_kind": "trust_policy",
  "hash_alg": "sha-384",
  "payload": {
    "policy_id": "corp.trust.prod.v1",
    "auth_profile_id": "strata.trust.ml_dsa_scbor.v1",
    "scope": "production",
    "issued_at_ms": 1735689600000,
    "entries": [
      {
        "target_symbol": "crypto::memcmp",
        "target_implhash": "<bytes>",
        "approved_claims": ["constant_time"],
        "reviewer_id": "reviewer/alice",
        "justification_payload_hash": "<bytes>"
      }
    ]
  }
}
```

### 25.4 Build policy example

```json
{
  "schema_id": "strata.build_policy",
  "schema_version_major": 1,
  "schema_version_minor": 0,
  "artifact_kind": "build_policy",
  "hash_alg": "sha-384",
  "payload": {
    "policy_id": "corp.build.prod.v1",
    "auth_profile_id": "strata.build_policy.ml_dsa_scbor.v1",
    "scope": "production",
    "issued_at_ms": 1735689600000,
    "required_profiles": ["ifc", "ct"],
    "forbid_unchecked_ports": true,
    "allow_active_trusted_claims": false,
    "allow_unsafe": false,
    "allowed_unsafe_symbol_prefixes": [],
    "constant_time_mode": "checked_only",
    "require_repro_mode": true,
    "allow_host_dependent_ffi": false,
    "ifc_effect_mode": "adapters_only",
    "required_cluster_membership": ["production"],
    "allowed_crypto_primitives": ["ML-DSA-65", "ML-KEM-768", "SHA-384", "AES-256-GCM"],
    "denied_crypto_primitives": ["RSA-PKCS1v15", "SHA-1", "MD5"],
    "publish_build_env": false,
    "publish_build_recipe": false,
    "publish_sensitive_env_names": []
  }
}
```

### 25.5 Publication bundle example

```json
{
  "schema_id": "strata.publication_bundle",
  "schema_version_major": 1,
  "schema_version_minor": 0,
  "artifact_kind": "publication_bundle",
  "hash_alg": "sha-384",
  "payload": {
    "publication_mode": "redacted",
    "provenance_payload_hash": "<bytes>",
    "provenance_signed_hash": "<bytes>",
    "attestation_payload_hash": "<bytes>",
    "attestation_signed_hash": "<bytes>",
    "published_artifacts": ["semantic_manifest", "authority_manifest", "protocol_manifest", "archive_manifest", "crypto_manifest", "attestation_bundle", "publication_bundle"],
    "published_build_env_hash": "<bytes>",
    "redacted_env_names": ["AWS_SECRET_ACCESS_KEY", "HOME"],
    "redaction_classes": ["env_secret", "host_path", "membership_certificate"],
    "publication_build_policy_payload_hashes": ["<bytes>"],
    "publication_build_policy_signed_hashes": ["<bytes>"]
  }
}
```

<a name="strata-v0-16-0-26-worked-end-to-end-artifact-pipeline"></a>
## 26. Worked end-to-end artifact pipeline

This section is non-normative but concrete.

A typical build proceeds as follows:

1. author edits source modules and component manifests;
2. resolver processes dependency constraints, producing a lockfile and `resolver_input_hash`;
3. toolchain captures `target_cfg`, `build_env`, and `build_recipe`;
4. source is parsed, type-checked, lowered to typed IR, and semantically hashed;
5. ownership, borrowing, effects, may-behaviors, determinism, capabilities, protocols, placement policies, and archival obligations are checked;
6. cluster membership and cryptographic obligations are checked against policy;
7. trust-policy and build-policy activation occurs, including authentication-profile verification;
8. assurance summary is derived from code only;
9. assurance realization is derived from the active policy set;
10. canonical machine artifacts are encoded with `scbor-v1` using schema-defined ordering;
11. archive manifests and crypto manifests are emitted;
12. full local provenance is emitted;
13. optional post-quantum signed attestation is emitted as a reference bundle over provenance and companion artifacts;
14. optional publication filtering runs; if it fails, publication fails closed; if it succeeds, a publication bundle is emitted with policy-governed redaction.

The same source and the same build inputs MUST yield byte-identical semantic artifacts and, in `repro` mode, byte-identical binary artifacts. The same value of the same type under the same archive-format version MUST yield byte-identical archives.

<a name="strata-v0-16-0-27-glossary"></a>
## 27. Glossary

**Assurance summary**  
Code-derived artifact describing declared claims, possible claim dependencies, and adapter roles.

**Assurance realization**  
Build-scoped artifact describing which claims are active in a specific build, the activation edges that justify them, and what effective assurance classes result.

**Attestation bundle**  
Signed reference bundle that binds provenance and companion-artifact hashes for verification; not self-contained by default.

**Attenuation**  
Consumption of a capability to produce a narrower one.

**Auth profile**  
The named authentication profile used to sign and verify a policy or attestation wrapper.

**Build environment**  
Host-side inputs visible to the compiler or Mantle backend that can perturb output bytes.

**Build policy**  
A signed artifact that constrains build admission, profile requirements, publication, and other deployment-facing conditions.

**Build recipe**  
The requested build instructions and active policy inputs.

**Capability descriptor**  
The type-level description of the authority embodied by a capability handle.

**Commit-or-return**  
Ownership-transfer rule requiring failed fallible transfers to return the moved value.

**IFC entry-pc bound**  
The maximum program-counter label under which a callable may be invoked.

**Normhash**  
Normalization hash used for tooling-level semantic comparison after fixed normalization passes.

**Payload hash**  
Hash of the unsigned Strata artifact envelope bytes.

**ProcessId**  
Opaque scalar-like identity atom for one process instance within a runtime execution epoch.

**Publication mode**  
Structured publication setting describing whether a publication bundle exposes hashes only, redacted artifacts, or full published artifacts.

**Reference bundle**  
A signed artifact whose verification requires retrieval of referenced companion artifacts.

**Resolver input hash**  
Hash of the canonical dependency-resolution request.

**Signed-object hash**  
Hash of the canonical signed-container bytes.

**Target configuration**  
Target/backend/codegen/linker configuration that affects generated artifacts.

**Trusted adapter**  
A boundary wrapper that converts between labeled and unlabeled domains through explicit downgrade/upgrade operations or active reviewed claims.

**Trust policy**  
A signed artifact authorizing specific trust-claim activations for specific symbols and implhashes.


**Archive**  
The validated archival representation of a value. Archives are derived from type declarations, include or bind to `typehash`, and may be accessed without copying after validation.

**Archive format version**  
Named version of the Strata archival binary format, including endianness, alignment, relative-pointer, validation, and type-hash rules.

**Causality context**  
Opaque handle passed to reconciliation handlers for asking happened-before and concurrency questions without directly manipulating clock structures.

**Cluster**  
A bounded set of Mantle nodes under a shared cluster root authority.

**Cross-cluster**  
Between distinct clusters. Cross-cluster authority requires `Cap<CrossCluster<From, To>>`.

**Distributed supervisor**  
Supervisor that may manage both local and remote children and whose remote children carry partition stances.

**Dilithium**  
Compatibility name for the CRYSTALS-Dilithium submission. Strata uses the standard name ML-DSA in normative artifacts and exposes `Dilithium*` only as source-level compatibility aliases.

**Federation**  
A relationship between distinct clusters connected by cross-cluster delegations and admitted by policy.

**Interval tree clock**  
Causality primitive used by distributed supervision events.

**Issuance authority**  
A process or component holding `Cap<MemberIssuance<C>>` and therefore authorized to issue, renew, attenuate, or revoke cluster member capabilities within its delegated scope.

**Kyber**  
Compatibility name for the CRYSTALS-Kyber submission. Strata uses the standard name ML-KEM in normative artifacts and exposes `Kyber*` only as source-level compatibility aliases.

**Local pid**  
`LocalPid<P>`, a process handle for a process on the current node.

**Liveness policy**  
Lease metadata describing whether validity is unchecked after issue, heartbeat-mediated, or actively renewed.

**Membership**  
The state of holding a valid `Cap<ClusterMember<C>>` for cluster `C`.

**Node**  
One Mantle runtime instance.

**Node identity**  
The ML-DSA-public-key-derived identity of a node, represented by `NodeId`.

**mTLS**  
Mutually authenticated TLS or a Mantle transport profile with equivalent mutual node-authentication semantics. Server-authenticated-only TLS is not sufficient for node-to-node transport.

**Partition**  
A network condition in which some cluster members cannot reach some other cluster members.

**Partition stance**  
A distributed-supervision declaration describing what to do when a remote child becomes unreachable.

**Placement policy**  
A `Placement` struct value constraining where remote spawn may occur.

**Post-quantum**  
Cryptographic mode using the mandatory post-quantum primitives named by this specification for signatures, key establishment, and signed artifacts.

**Reconciliation**  
Runtime-mediated handling of conflicting distributed-supervision outcomes after partition or duplicate process survival.

**Remote pid**  
`RemotePid<P>`, a process handle for a process on another node. It carries node identity, process identity, and archived type identity.

**Revocation mode**  
The mode controlling whether revocation is local-only or cluster-propagating.

**Typehash**  
SHA-384 hash over the fully qualified type declaration tree used for archival and remote wire compatibility.

**Vector clock**  
Causality primitive used by revocation propagation.

**Version vector**  
Causality primitive used by cluster membership changes.

<a name="strata-v0-16-0-28-security-considerations-and-high-assurance-guidance"></a>
## 28. Security considerations and high-assurance guidance

This section is non-normative but security-relevant.

### 28.1 Cluster root key management

Cluster root keys are high-value authority. Operational deployments SHOULD keep `Cap<ClusterAdmin<C>>` offline and delegate bounded `Cap<MemberIssuance<C>>` capabilities for day-to-day membership issuance.

Root-key compromise compromises cluster identity. Member-issuance compromise compromises membership within its delegated scope and validity window.

### 28.2 Membership capability lifecycle security

Membership capabilities SHOULD have short validity windows, explicit scope, and revocation paths. Long-lived all-scope member capabilities are operationally convenient and security-hostile; the compiler will not save an operator from turning one key into the keys to the kingdom.

### 28.3 Cross-cluster trust establishment

Cross-cluster delegation should be treated as a trust boundary between separate administrative domains. Federation policies SHOULD constrain operation set, protocol families, validity, IFC label flow, and remote spawn authority.

### 28.4 Partition-driven attack surface

Partitions can create split-brain, delayed revocation, duplicate process survival, stale membership views, and inconsistent supervision decisions.

Distributed supervisors MUST declare partition stances for remote children. Reconciliation handlers SHOULD be small, deterministic where possible, and free of arbitrary authority-bearing side effects.

### 28.5 Post-quantum migration considerations

Core Strata forbids classical-only cryptography. Hybrid key establishment is permitted during a transition window when policy admits it; it is not a fallback to classical-only security.

Policies SHOULD record primitive names, parameter sets, transition windows, downgrade behavior, and deprecation dates explicitly. ML-KEM, ML-DSA, SLH-DSA, hybrid transition suites, and any future or supplemental KEMs such as HQC-family identifiers MUST be admitted or denied through `strata.crypto_manifest` and build/admission policy rather than accepted implicitly.

### 28.6 Archive validation as a trust boundary

Archive validation is equivalent to parsing untrusted input. Any unsafe code reachable before validation is a critical vulnerability candidate.

Validation failures SHOULD be observable through metrics and diagnostics but MUST NOT leak secret state.

### 28.7 Reconciliation handler sandboxing

Reconciliation handlers return a closed `ReconcileDecision` enum. They do not directly perform arbitrary runtime actions. This keeps split-brain recovery policy testable and prevents reconciliation logic from becoming a second runtime hidden inside user code.

### 28.8 High-assurance profile composition guidance

When using `ifc`, `ct`, revocation, distributed supervision, and capability narrowing together, the intended composition strategy is:

1. minimize operational sinks using capability narrowing;
2. route boundary conversions through trusted adapters;
3. use explicit `declassify` and `endorse` only at narrow, reviewable boundaries;
4. for high-assurance deployments, use a build policy with `ifc_effect_mode = adapters_only` or `pure_only`;
5. require `@constant_time(checked)` for cryptographic kernels whenever possible;
6. treat `@constant_time(trusted)` as an explicit assurance downgrade and review it accordingly;
7. require archive validation before typed access to remote data;
8. prefer short-lived member capabilities and delegated issuance;
9. treat partition stances as security policy, not just availability policy;
10. remember that the IFC non-claims in Section 17.1.10 remain true even in these profiles.

Core IFC in this specification does not label every operational sink. High-assurance use therefore depends on combining the profiles and policies above rather than expecting the core IFC checker to solve operational-effect channels by itself.


<a name="strata-v0-16-0-29-deferred-scope"></a>
## 29. Deferred scope

Deferred on purpose:

- user-defined effect handlers, including runtime-installed handlers and multi-shot resumptions;
- full dependent types;
- proof-backed semantic equivalence as a core obligation;
- graph-native authorship as the source of truth;
- bidirectional graph renderers as canonical authoring surfaces;
- full multiparty session typing;
- automatic global protocol projection;
- linear handle-level dynamic protocol session-state tracking;
- distributed-transparent runtimes;
- user-defined trait systems;
- global IFC proofs across components and clusters;
- runtime dynamic labels and principals;
- remote FFI;
- optional WebAssembly Component Model backend and host profiles;
- quantitative dynamic-spawn capability accounting such as first-class `max_children` counters in core capability semantics;
- semantic edit atomicity modes other than `all_or_nothing`, including per-component or best-effort application;
- handler-specific semantic edit operation classes such as `introduce_handler` and `eliminate_handler`;
- content-addressed hot component swap outside the explicit upgrade profile;
- hard real-time scheduling;
- automatic conflict-free replicated state semantics for arbitrary process state;
- effect-driven benchmark families involving user-defined effects and handlers;
- classical-only cryptographic operation in core;
- arbitrary live stack mutation during upgrade.

Deferred items MAY become optional profiles only when they preserve the source-first language boundary, explicit authority model, deterministic artifact model, and Mantle runtime split defined by this specification.

Mantle owns the following runtime-specific refinements and profile parameters:

- code repository protocol specifics;
- interval-tree-clock payload size optimization;
- heartbeat protocol specifics;
- partition detection thresholds and cluster-wide partition consensus;
- default validity-window durations for membership capabilities;
- reduction-count and safepoint-density numeric tuning beyond the default window;
- byte-level archive layout refinements consistent with the Strata archive contract;
- repository signing authority key management operations;
- QUIC and TLS configuration specifics.

<a name="strata-v0-16-0-30-references-and-non-normative-influences"></a>
## 30. References and non-normative influences

Strata draws non-normative influence from:

- Jif-style IFC begin-label and `pc` checking;
- deterministic CBOR in RFC 8949;
- SLSA-style provenance structure;
- in-toto-style attestation thinking;
- reproducible-builds practice;
- Rust's unsafe discipline and machine-readable diagnostics;
- Erlang/OTP supervision and process isolation;
- rkyv-style archival serialization;
- SPIFFE/SPIRE-style workload identity and attestation;
- Waldo, Wyant, Wollrath, and Kendall, "A Note on Distributed Computing";
- Lamport clocks and vector-clock lineage;
- Mattern virtual time and global-state lineage;
- Almeida, Baquero, and Fonte interval tree clocks.

Normative cryptographic references for the base cryptographic profile:

- NIST FIPS 203, ML-KEM;
- NIST FIPS 204, ML-DSA;
- NIST FIPS 205, SLH-DSA, as a context and optional policy-admitted signature family;
- NIST post-quantum standardization materials for future or supplemental policy-admitted KEMs such as HQC-family identifiers;
- SHA-384 and SHA-512 from the SHA-2 family;
- AES-256 under policy-admitted authenticated encryption modes;
- SLSA, in-toto, Sigstore-style signing and transparency-log practice, and Reproducible Builds practice as non-normative supply-chain influences.
