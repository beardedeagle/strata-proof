# Post-MVP to Full-Target Plan

> Repository boundary: this document is retained by `strata-proof` as a
> historical proof and claim-boundary roadmap. It is not the active delivery
> plan for a new `strata` product implementation repository. The future
> `strata` repository must establish its own acceptance path around real
> source-to-runtime execution before any proof artifacts from this repository
> can support product claims.

**Version:** v0.2.0
**Status:** planning draft
**Scope:** internal post-MVP delivery milestones after the closed `prototype-*` and `mvp-*` bands.
**Baseline:** `mvp` is currently unlocked only for the single-cluster admitted subset.

This document is a companion roadmap. It does not weaken the Strata language specification, the Mantle runtime specification, the evaluation harness specification, or the existing prototype/MVP staging documents.

The purpose is to define the missing execution plan between the completed MVP single-cluster baseline and the broader full-target direction. It introduces internal `full-target-*` milestones so post-MVP work can proceed without turning deferred surfaces into accidental claims.

---

## 0. Framing

The completed MVP proves a narrow single-cluster implementation band. It does not prove full Strata conformance, full Mantle conformance, federation, upgrade, production repository distribution, broad profile coverage, or production hardening.

The next phase should therefore distinguish:

- **current public claim:** `mvp`, limited to the single-cluster admitted subset;
- **future public claim:** `full target`, only after all required post-MVP milestones close;
- **internal delivery milestones:** `full-target-0` through `full-target-7`.

Naming is intentionally split. `full target` is the public claim label used by the staging and milestone documents. `full-target-*` is the internal milestone and artifact-prefix convention used by this roadmap. Adjectival text such as "full-target direction" refers to this internal roadmap band and must not replace the public claim label.

The core rule remains unchanged:

- unsupported features must reject or fail closed;
- claim labels must be tied to a concrete feature declaration and evidence set;
- every broadening step must add positive and negative evidence before the claim expands;
- later milestones must reopen earlier milestones if they discover an earlier claim was too broad.

---

## 1. Relationship To Existing Documents

This plan sits below the canonical documents:

- `docs/spec/strata_v0.16.0_spec.md`
- `docs/spec/mantle_v0.12.0_spec.md`
- `docs/spec/strata_evaluation_harness_v0.3.0_spec.md`
- `docs/spec/strata_mantle_prototype_mvp_staging_v0.2.0.md`
- `docs/spec/strata_mantle_milestone_matrix_v0.2.0.md`

This plan sits beside the existing evidence directories:

- `milestones/conformance-matrix/`
- `milestones/corpus/`
- `milestones/artifacts/`
- `milestones/reports/`

The existing milestone artifact convention remains in force. Each execution-bearing `full-target-*` milestone should produce:

- `milestones/conformance-matrix/<milestone>.md`
- `milestones/corpus/<milestone>/positive/`
- `milestones/corpus/<milestone>/negative/`
- `milestones/artifacts/<milestone>/feature-declaration.json`
- `milestones/artifacts/<milestone>/run-result.json`
- `milestones/artifacts/<milestone>/observability.jsonl`
- `milestones/reports/<milestone>/evidence-summary.md`
- `milestones/reports/<milestone>/reproducibility-report.md`

Specialized event streams such as `supervision-events.jsonl`, `upgrade-observability.jsonl`, or `cross-cluster-observability.jsonl` may be added when they make a profile easier to audit, but they do not replace the required `observability.jsonl` runtime evidence stream.

Execution-bearing milestones that emit, admit, or publish claim-bearing artifacts should also produce the applicable provenance, attestation, policy, publication, schema, or semantic artifacts required by the canonical specs. Scoping-only milestones may use `subset-manifest.json`, `scope-lock.json`, `claim-ledger.json`, or `gap-map.json` before an executable path exists, but they must not imply runtime completion.

---

## 2. Global Acceptance Criteria

The post-MVP phase is acceptable only when these conditions hold throughout:

1. Every new feature declaration names the exact claim families it supports.
2. Every claim family has positive evidence and rejection evidence.
3. Every `.str` corpus file remains parseable Strata source unless the file intentionally uses a different extension and content type.
4. Scenario comments may describe future behavior only until the corresponding source syntax is admitted; they must not be treated as implementation evidence.
5. Runtime evidence must exercise the runtime path that owns the claim. Inert helpers or precomputed booleans are not sufficient.
6. Source-to-runtime execution is a blocking full-target gate. The band is not complete unless a checked `.str` actor program follows `parse -> check -> typed IR -> interpreter/codegen/lowering -> Mantle runtime execution -> observable success/failure evidence`.
7. Artifact, provenance, attestation, and publication evidence must remain reproducible from the repository state.
8. Deferred surfaces must stay explicit in conformance matrices and reports.
9. The full-target publication boundary remains unavailable until `full-target-7` closes.

---

## 3. Claim Ledger

| Surface | Current status after MVP | First post-MVP owner | Full-target direction |
|---|---|---|---|
| Real distributed Strata source syntax | partial, mostly scenario-stubbed in MVP corpus | `full-target-1` | source-visible remote operations, references, capabilities, failures, placement, and supervision declarations |
| Source-to-runtime executable actor path | absent as an end-to-end `.str` execution path after MVP | `full-target-3` owns implementation; `full-target-7` owns closure | checked `.str` actor program executing through Mantle with observable success and typed failure evidence |
| Source-level protocol, port, and component boundaries | mostly reserved beyond MVP | `full-target-1` | parseable declarations with authority, exported-boundary, interoperability, and admission evidence |
| Semantic store, diagnostics, equivalence, and edit-plan tooling | deferred beyond prototype/MVP local evidence | `full-target-2` | semantic manifests, diagnostic sets/catalogs, semantic query/diff/edit artifacts, equivalence witnesses, and tooling events |
| Artifact schemas, policies, provenance, attestation, and repository admission | deferred beyond narrow admitted path | `full-target-2` | verified repository fetch, schema validation, typehash validation, trust/build policy admission, provenance, attestation, and authority checks |
| Mantle runtime profile breadth | minimal single-cluster evidence | `full-target-3` | process, mailbox, scheduler, progress, transport, membership, heartbeat, partition, causality, resource, and performance evidence |
| Rich distributed supervision and partition behavior | minimal single-cluster evidence | `full-target-3` | declared distributed supervision, reconciliation, causality evidence, and partition outcomes |
| Broader IFC profile coverage | admitted local and MVP boundary subsets only | `full-target-4` | broader lattice, policy, archive, component, and cluster boundary evidence |
| Broader constant-time coverage | checked subset and declared MVP backend only | `full-target-4` | stronger backend model and explicit non-claims for network timing |
| Broader revocation modes | local and cluster-observed future-use denial only | `full-target-4` | richer lease modes, propagation evidence, and causal observability |
| Upgrade and migration | rejected in MVP | `full-target-5` | explicit `strata.upgrade.v1` support with migration, admission, and typed failure evidence |
| Federation and cross-cluster boundaries | rejected in MVP | `full-target-6` | explicit `strata.dist.federation.v1` support with policy, capability, IFC, revocation, and transport boundaries |
| Harness metrics, oracles, nondeterminism controls, and publication rules | prototype/MVP closure only | `full-target-7` | final evidence index with metrics, oracle results, redaction, reproducibility, and publication filtering |
| Full-target publication | not in claim | `full-target-7` | closure bundle with feature declaration, conformance evidence, provenance, attestation, redaction, and publication boundary |

Coverage checklist:

| Canonical spec area | Required roadmap owner |
|---|---|
| Strata source language, identity, type, ownership, authority descriptor, capability, effect, and determinism surfaces | `full-target-0` inventories obligations; `full-target-1` admits the first real distributed source surface |
| Strata processes, remote references, remote send/spawn, port stubs, protocol contracts, modules, packages, and components | `full-target-1` owns source admission; `full-target-3` owns source-to-Mantle execution, runtime behavior, and observability |
| Strata semantic store, typed IR refinement facts, diagnostics, equivalence, semantic query, semantic diff, edit plans, and tooling event streams | `full-target-2` |
| Strata artifact schemas, canonical encoding, trust policies, build policies, provenance, attestation, publication, schema transition, and policy enforcement | `full-target-2` owns substrate broadening; `full-target-7` owns final publication closure |
| Strata foreign interfaces, trusted adapters, unsafe audit, and reproducibility classes | `full-target-2` for artifact/policy ownership; `full-target-3` for runtime driver boundaries |
| Mantle process, mailbox, scheduler, spawn, progress, failure, effect-driver, FFI, memory, resource-limit, and performance-envelope obligations | `full-target-3` |
| Mantle transport, repository role, membership, heartbeat, partition detection, causality primitives, distributed supervision, wire format, and repository signing authority | `full-target-3` for single-cluster profiles; `full-target-6` for cross-cluster/federated profiles |
| IFC, constant-time, revocation, lease, and security-profile runtime obligations | `full-target-4` |
| Upgrade and migration profile obligations | `full-target-5` |
| Federation and administrative-domain boundary obligations | `full-target-6` |
| Harness benchmark families, static security metrics, component/port metrics, runtime metrics, semantic-edit metrics, oracles, nondeterminism controls, redaction, and publication rules | `full-target-7`, with earlier milestones emitting the evidence it aggregates |

---

## 4. Milestones

### `full-target-0`: Claim Ledger And Gap Map

**Allowed internal claim delta**

- The project has a complete, machine-trackable map from MVP evidence to full-target obligations.
- No implementation or runtime broadening is claimed.

**Required capabilities**

- Extract full-target obligations from Strata, Mantle, and harness specs into a repo-owned gap map.
- Record spec-section ownership for source language, semantic tooling, artifact schemas, policy enforcement, FFI, runtime profiles, security profiles, distributed profiles, harness metrics, oracles, nondeterminism controls, redaction, and publication.
- Classify each obligation as `implemented`, `rejected`, `deferred`, `reserved`, or `not_in_claim`.
- Map each deferred MVP surface to the first responsible `full-target-*` milestone.
- Define reopening rules for prototype/MVP milestones if a post-MVP gap invalidates an earlier claim.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-0.md`
- `milestones/artifacts/full-target-0/gap-map.json`
- `milestones/artifacts/full-target-0/claim-ledger.json`
- `milestones/artifacts/full-target-0/scope-lock.json`
- `milestones/artifacts/full-target-0/feature-declaration.json`
- `milestones/artifacts/full-target-0/run-result.json`
- `milestones/artifacts/full-target-0/observability.jsonl`
- `milestones/reports/full-target-0/evidence-summary.md`
- `milestones/reports/full-target-0/reproducibility-report.md`

**Required rejection corpus**

- Not applicable for executable rejection yet.
- The scoping artifacts must list every feature still rejected by the current implementation.

**Exit criteria**

- Every post-MVP work item has a milestone owner.
- Every current MVP exclusion remains visible.
- No public claim broadens beyond MVP.

**Invalidating failures**

- A deferred feature is omitted from the ledger.
- A full-target obligation is marked implemented without evidence.
- The document weakens a canonical spec obligation to match current code.

---

### `full-target-1`: Real Distributed Strata Source, Ports, Protocols, And Components

**Allowed internal claim delta**

- The implementation admits real Strata syntax for the first post-MVP distributed source surface.
- MVP scenario-comment stubs begin converting into executable or checkable Strata programs.

**Required capabilities**

- Define and parse source-visible remote references and remote process identity surfaces.
- Admit syntax for remote send/spawn only where the type checker can enforce authority and placement requirements.
- Admit protocol, port, and component declarations only where exported boundaries, authority requirements, and interoperability regimes are explicit.
- Represent distributed failure classes as typed outcomes rather than comments.
- Add source-visible capability requirements for remote operation sites.
- Preserve executable intent: admitted actor syntax must lower into typed IR that can be consumed by the `full-target-3` source-to-runtime execution gate.
- Preserve unsupported protocol regimes, port families, component composition, and foreign interfaces as explicit rejections until later artifact and runtime evidence exists.
- Preserve canonical formatting and source identity for the admitted distributed syntax.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-1.md`
- `milestones/corpus/full-target-1/positive/`
- `milestones/corpus/full-target-1/negative/`
- `milestones/artifacts/full-target-1/feature-declaration.json`
- `milestones/artifacts/full-target-1/run-result.json`
- `milestones/artifacts/full-target-1/observability.jsonl`
- `milestones/artifacts/full-target-1/diagnostics.remote.missing-remote-send-authority.json`
- `milestones/artifacts/full-target-1/diagnostics.remote.missing-artifact-identity.json`
- `milestones/artifacts/full-target-1/diagnostics.remote.forged-local-only-identity.json`
- `milestones/artifacts/full-target-1/diagnostics.remote.failure-path-represented-as-success.json`
- `milestones/artifacts/full-target-1/diagnostics.protocol.missing-boundary-authority.json`
- `milestones/artifacts/full-target-1/diagnostics.component.missing-component-composition.json`
- `milestones/artifacts/full-target-1/diagnostics.syntax.pseudo-statement-masquerading-as-source.json`
- `milestones/reports/full-target-1/evidence-summary.md`
- `milestones/reports/full-target-1/reproducibility-report.md`

**Required rejection corpus**

- Remote send without remote-send authority.
- Remote spawn without admitted artifact identity.
- Remote reference forged from local-only identity.
- Distributed failure path represented as success.
- Port or protocol boundary accepted without declared authority.
- Component export accepted without an admitted component-composition path.
- Any remaining pseudo-statement `.str` file masquerading as real source.

**Exit criteria**

- MVP distributed corpus entries that are in scope for this milestone use real parseable Strata syntax, not scenario-only comments.
- Parser, formatter, typed IR, checker, and harness agree on the admitted source, port, protocol, and component declaration surface.
- Unsupported distributed syntax rejects with stable diagnostics.

**Invalidating failures**

- The parser accepts remote syntax the checker cannot type or authorize.
- The checker accepts a remote operation without explicit authority.
- A source file claims distributed behavior only through comments.

---

### `full-target-2`: Artifact, Policy, Repository, And Semantic Evidence Substrate

**Allowed internal claim delta**

- The implementation moves beyond pre-shared artifacts and local-only semantic evidence into a narrow verified artifact, policy, repository, and semantic-evidence path.

**Required capabilities**

- Model repository fetch and admission as explicit runtime and artifact boundaries.
- Verify artifact identity, schema, typehash, signature or integrity binding, freshness, and policy admission before execution.
- Emit and validate semantic manifests, authority manifests, protocol manifests, component-composition records, diagnostic catalogs, diagnostic sets, schema catalogs, semantic query request/response pairs, and tooling events for the admitted subset.
- Treat semantic query, semantic diff, equivalence, edit-plan, and edit-application artifacts as evidence bound to typed-IR semantic-store rebuilds, not as authority to mutate or execute by themselves.
- Evaluate trust policies and build/admission policies before any artifact is treated as executable, publishable, or authority-bearing.
- Preserve provenance and attestation linkage for fetched artifacts.
- Emit observability for repository fetch, admission, rejection, and archive validation.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-2.md`
- `milestones/corpus/full-target-2/positive/`
- `milestones/corpus/full-target-2/negative/`
- `milestones/artifacts/full-target-2/feature-declaration.json`
- `milestones/artifacts/full-target-2/run-result.json`
- `milestones/artifacts/full-target-2/observability.jsonl`
- `milestones/artifacts/full-target-2/repository-admission.json`
- `milestones/artifacts/full-target-2/semantic-manifest.json`
- `milestones/artifacts/full-target-2/authority-manifest.json`
- `milestones/artifacts/full-target-2/protocol-manifest.json`
- `milestones/artifacts/full-target-2/component-composition.json`
- `milestones/artifacts/full-target-2/diagnostic-catalog.json`
- `milestones/artifacts/full-target-2/diagnostic-set.json`
- `milestones/artifacts/full-target-2/schema-catalog.json`
- `milestones/artifacts/full-target-2/semantic-query-request.json`
- `milestones/artifacts/full-target-2/semantic-query-response.json`
- `milestones/artifacts/full-target-2/semantic-diff.json`
- `milestones/artifacts/full-target-2/semantic-edit-plan.json`
- `milestones/artifacts/full-target-2/semantic-edit-application.json`
- `milestones/artifacts/full-target-2/equiv-witness.json`
- `milestones/artifacts/full-target-2/tooling-events.jsonl`
- `milestones/artifacts/full-target-2/trust-policy-summary.json`
- `milestones/artifacts/full-target-2/build-policy-summary.json`
- `milestones/artifacts/full-target-2/provenance.json`
- `milestones/artifacts/full-target-2/attestation.bundle.json`
- `milestones/reports/full-target-2/evidence-summary.md`
- `milestones/reports/full-target-2/reproducibility-report.md`

**Required rejection corpus**

- Unsigned or unverifiable repository artifact.
- Stale or revoked artifact metadata.
- Typehash mismatch after fetch.
- Repository possession treated as execution authority.
- Admission policy denial disguised as runtime success.
- Semantic edit plan applied against a stale semantic manifest.
- Authority manifest mismatch accepted as equivalent.
- Protocol manifest mismatch accepted across an exported boundary.
- Diagnostic set emitted without a stable diagnostic catalog entry.

**Exit criteria**

- Remote execution that depends on fetched code cannot proceed until repository admission succeeds.
- Repository, archive, policy, semantic-identity, and diagnostic-catalog failures are distinguishable in diagnostics and observability.
- Artifact provenance remains reproducible and bound to the executing feature declaration.
- Semantic query, diff, equivalence, edit-plan, and edit-application artifacts are reproducible from the same canonical source and typed IR identity.

**Invalidating failures**

- Fetch success bypasses admission.
- Typehash validation happens after typed access.
- Possession of an artifact implies authority to execute it.
- A semantic artifact can mutate, publish, or authorize execution without policy admission.
- A protocol, component, or authority manifest can drift from the source it claims to summarize.

---

### `full-target-3`: Mantle Runtime Profiles, Distributed Supervision, Partition, And Reconciliation

**Allowed internal claim delta**

- The implementation broadens from MVP observation fixtures to declared Mantle runtime profile behavior for one admitted single-cluster profile set.

**Required capabilities**

- Exercise process, mailbox, spawn, scheduler, progress, failure, effect-driver, FFI, memory, resource-limit, and performance-envelope obligations through the same runtime path used by success and failure evidence.
- Implement the source-to-runtime execution gate: a checked `.str` actor program must lower or interpret into executable Mantle process behavior and produce observable success/failure evidence from that execution.
- Admit transport, membership, heartbeat, partition, causality, repository-role, wire-format, and repository-signing profiles only when their feature declaration fields and observability are present.
- Represent distributed supervisor declarations in Strata source and Mantle runtime plans.
- Track remote child lifecycle events with causality evidence.
- Surface partition, duplicate survival, unreachable child, and reconciliation outcomes as typed failures or typed recovery events.
- Preserve fail-closed behavior when reconciliation is unsupported or unsafe.
- Extend observability schemas for process lifecycle, mailbox pressure, send/spawn outcomes, progress, resource exhaustion, distributed supervision, transport, membership, heartbeat, partition, causality, and reconciliation events.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-3.md`
- `milestones/corpus/full-target-3/positive/`
- `milestones/corpus/full-target-3/negative/`
- `milestones/artifacts/full-target-3/feature-declaration.json`
- `milestones/artifacts/full-target-3/runtime-feature-declaration.json`
- `milestones/artifacts/full-target-3/run-result.json`
- `milestones/artifacts/full-target-3/observability.jsonl`
- `milestones/artifacts/full-target-3/observability.schema.json`
- `milestones/artifacts/full-target-3/supervision-events.jsonl`
- `milestones/artifacts/full-target-3/transport-profile.json`
- `milestones/artifacts/full-target-3/membership-profile.json`
- `milestones/artifacts/full-target-3/heartbeat-profile.json`
- `milestones/artifacts/full-target-3/partition-profile.json`
- `milestones/artifacts/full-target-3/performance-envelope.json`
- `milestones/artifacts/full-target-3/resource-limit-observability.json`
- `milestones/artifacts/full-target-3/source-runtime-execution.json`
- `milestones/artifacts/full-target-3/source-runtime-profile-rejections.json`
- `milestones/reports/full-target-3/evidence-summary.md`
- `milestones/reports/full-target-3/reproducibility-report.md`

**Required rejection corpus**

- Mailbox overflow presented as delivery success.
- Scheduler non-progress hidden from `mantle.progress.v1` evidence.
- Resource exhaustion reported as ordinary process success.
- Effect-driver denial or FFI boundary failure hidden from diagnostics.
- Silent timeout presented as success.
- Partitioned operation accepted without declared partition semantics.
- Heartbeat suppression accepted without an admitted profile outcome.
- Transport downgrade or wire-format mismatch accepted as compatible.
- Membership validity-window violation accepted as current authority.
- Reconciliation handler widening authority.
- Duplicate survival hidden from supervision evidence.
- Cross-cluster supervision attempted without federation support.
- Source accepted by the checker but not lowerable or interpretable into executable Mantle actor behavior.

**Exit criteria**

- Distributed supervision outcomes are observable, typed, and reproducible.
- At least one checked `.str` actor program executes through Mantle from source-derived typed IR and produces observable success/failure evidence.
- The runtime can distinguish process, mailbox, progress, transport, membership, heartbeat, partition, supervision, resource, effect-driver, and reconciliation failures.
- Unsupported distributed supervision surfaces remain rejected.
- Performance-envelope evidence is present only for the runtime characteristics actually exercised.

**Invalidating failures**

- A timeout can be mistaken for successful delivery.
- Reconciliation changes authority without policy admission.
- Runtime observability cannot explain the accepted or rejected runtime outcome.
- Feature declarations omit a runtime profile that the evidence depends on.
- The milestone uses hand-built runtime fixtures where source-derived executable actor behavior is required.

---

### `full-target-4`: Broader IFC, Constant-Time, And Revocation Profiles

**Allowed internal claim delta**

- The implementation broadens security profiles only where checker, runtime, and harness evidence all agree.

**Required capabilities**

- Broaden IFC lattice and policy surfaces beyond the admitted MVP subset.
- Preserve IFC labels across admitted component, archive, node, and cluster boundaries.
- Extend constant-time evidence for declared backend models without claiming network constant-time behavior.
- Keep attested constant-time placeholder surfaces explicit as non-claims until a separate attestation-backed profile is admitted.
- Add richer revocation lease and propagation modes with causal observability.
- Keep operational sink non-claims explicit unless a separate policy layer proves them.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-4.md`
- `milestones/corpus/full-target-4/positive/`
- `milestones/corpus/full-target-4/negative/`
- `milestones/artifacts/full-target-4/feature-declaration.json`
- `milestones/artifacts/full-target-4/run-result.json`
- `milestones/artifacts/full-target-4/observability.jsonl`
- `milestones/artifacts/full-target-4/backend-model.json`
- `milestones/artifacts/full-target-4/revocation-propagation.json`
- `milestones/artifacts/full-target-4/ifc-policy-summary.json`
- `milestones/artifacts/full-target-4/diagnostic-set.json`
- `milestones/reports/full-target-4/evidence-summary.md`
- `milestones/reports/full-target-4/reproducibility-report.md`

**Required rejection corpus**

- Illegal label transfer across a widened boundary.
- IFC policy surface accepted without declaration.
- Constant-time claim that crosses a network boundary.
- Attested constant-time profile claimed without attestation-backed evidence.
- Secret-dependent branch or index under a checked CT claim.
- Revoked capability accepted after the relevant boundary observed revocation.
- Revocation mode claimed as propagating without propagation evidence.

**Exit criteria**

- Each broadened profile is tied to a declared backend or policy model.
- Positive evidence and rejection evidence exist for each broadened claim.
- Non-claims remain explicit in reports and publication artifacts.

**Invalidating failures**

- CT evidence implies network timing guarantees.
- IFC evidence omits archive or remote-boundary preservation.
- Revocation propagation is advisory after observation.

---

### `full-target-5`: Upgrade And Migration

**Allowed internal claim delta**

- The implementation admits `strata.upgrade.v1` for one narrow, type-checked upgrade path.

**Required capabilities**

- Parse and check upgrade declarations for admitted source patterns.
- Verify artifact identity, repository admission, migration compatibility, and authority preservation or narrowing before upgrade.
- Coordinate supervisor-driven upgrade orchestration.
- Emit typed upgrade diagnostics and Mantle observability.
- Preserve message and authority semantics without replaying already accepted messages as recovery.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-5.md`
- `milestones/corpus/full-target-5/positive/`
- `milestones/corpus/full-target-5/negative/`
- `milestones/artifacts/full-target-5/feature-declaration.json`
- `milestones/artifacts/full-target-5/run-result.json`
- `milestones/artifacts/full-target-5/observability.jsonl`
- `milestones/artifacts/full-target-5/schema-transition.json`
- `milestones/artifacts/full-target-5/upgrade-observability.jsonl`
- `milestones/reports/full-target-5/evidence-summary.md`
- `milestones/reports/full-target-5/reproducibility-report.md`

**Required rejection corpus**

- Upgrade without profile declaration.
- Migration that widens authority.
- Migration that breaks archive compatibility.
- Repository possession treated as upgrade authority.
- Protocol-boundary upgrade without admission.
- Replay of accepted messages as upgrade recovery.

**Exit criteria**

- Upgrade is explicit, type-checked, policy-admitted, and observable.
- Failed upgrades produce typed failure evidence.
- Upgrade does not weaken repository, authority, revocation, or supervision guarantees.

**Invalidating failures**

- Upgrade can occur outside `strata.upgrade.v1`.
- Migration silently widens authority.
- Upgrade recovery replays already accepted messages.

---

### `full-target-6`: Federation And Cross-Cluster Boundaries

**Allowed internal claim delta**

- The implementation admits `strata.dist.federation.v1` for one narrow cross-cluster path.

**Required capabilities**

- Represent cross-cluster capabilities, policy admission, and attenuation terms.
- Admit federation-aware protocol negotiation for the supported path.
- Validate cross-cluster transport, membership, artifact, repository, IFC, revocation, and observability boundaries.
- Preserve explicit failure classes for federation denial.
- Keep single-cluster and cross-cluster claims separate in feature declarations.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-6.md`
- `milestones/corpus/full-target-6/positive/`
- `milestones/corpus/full-target-6/negative/`
- `milestones/artifacts/full-target-6/feature-declaration.json`
- `milestones/artifacts/full-target-6/run-result.json`
- `milestones/artifacts/full-target-6/observability.jsonl`
- `milestones/artifacts/full-target-6/federation-policy.json`
- `milestones/artifacts/full-target-6/cross-cluster-observability.jsonl`
- `milestones/reports/full-target-6/evidence-summary.md`
- `milestones/reports/full-target-6/reproducibility-report.md`

**Required rejection corpus**

- Cross-cluster spawn without federation profile.
- Federation without policy admission.
- Cross-cluster delegation that widens authority.
- IFC label flow not permitted by cross-cluster policy.
- Revocation not visible at the admitted cross-cluster boundary.
- Membership validity-window violation accepted as current authority.
- Protocol negotiation mismatch accepted as compatible.

**Exit criteria**

- Federation is explicit, policy-admitted, and bounded to declared operation sets.
- Cross-cluster failures are typed and observable.
- Federation evidence does not imply full distributed transparency.

**Invalidating failures**

- Cross-cluster operation works without `strata.dist.federation.v1`.
- Delegation widens authority across administrative domains.
- Federation observability cannot explain admission or denial.

---

### `full-target-7`: Full-Target Closure

**Allowed internal claim delta**

- The implementation may publish a full-target claim only for the exact feature declaration evidenced by `full-target-0` through `full-target-6`.

**Required capabilities**

- Aggregate all post-MVP milestone evidence.
- Bind run results to the full-target feature declaration.
- Refuse closure unless the evidence bundle includes provenance-bound source-to-runtime execution evidence for a checked `.str` actor program.
- Derive harness metrics, oracle results, nondeterminism controls, redaction decisions, and aggregate reports from the same evidence bundle.
- Emit provenance, attestation, publication, redaction, evidence-index, recursive byte-binding,
  and signed closure-root artifacts.
- Re-run prototype, MVP, and post-MVP closure checks.
- Document remaining non-claims explicitly.

**Proof artifacts**

- `milestones/conformance-matrix/full-target-7.md`
- `milestones/corpus/full-target-7/positive/`
- `milestones/corpus/full-target-7/negative/`
- `milestones/artifacts/full-target-7/feature-declaration.json`
- `milestones/artifacts/full-target-7/run-result.json`
- `milestones/artifacts/full-target-7/provenance.json`
- `milestones/artifacts/full-target-7/attestation.bundle.json`
- `milestones/artifacts/full-target-7/attestation.verify.success.json`
- `milestones/artifacts/full-target-7/publication.json`
- `milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json`
- `milestones/artifacts/full-target-7/closure-root.json`
- `milestones/artifacts/full-target-7/observability.jsonl`
- `milestones/artifacts/full-target-7/eval-run-result.json`
- `milestones/artifacts/full-target-7/metric-payload.json`
- `milestones/artifacts/full-target-7/oracle-results.json`
- `milestones/artifacts/full-target-7/aggregate-report.json`
- `milestones/artifacts/full-target-7/redaction-policy.json`
- `milestones/artifacts/full-target-7/non-claims.json`
- `milestones/artifacts/full-target-7/source-runtime-execution-closure.json`
- `milestones/reports/full-target-7/evidence-summary.md`
- `milestones/reports/full-target-7/reproducibility-report.md`
- `milestones/reports/full-target-7/conformance-closure.md`
- `milestones/reports/full-target-7/evidence-index.md`
- `milestones/reports/full-target-7/redaction-notes.md`

**Required rejection corpus**

- Publication package missing milestone evidence.
- Feature declaration claiming a surface without corresponding run-result evidence.
- Attestation mismatch or unverifiable provenance.
- Harness metric or oracle result that cannot be reproduced from committed evidence.
- Publication artifact that includes redacted material or omits a required redaction decision.
- Publication boundary omitting known non-claims.
- Publication package missing source-to-runtime execution evidence.

**Exit criteria**

- All earlier full-target milestones are closed and mechanically checked.
- The source-to-runtime execution gate is present, passing, and bound into provenance, attestation, metrics, and publication evidence.
- The full-target feature declaration matches the evidence set.
- Publication artifacts state exactly what is and is not claimed.
- Harness metrics, oracle results, and redaction outputs reproduce from the closure bundle.
- Reproducibility commands regenerate the closure artifacts.

**Invalidating failures**

- Any required milestone evidence is missing.
- Publication language exceeds the feature declaration.
- Attestation cannot be verified against the emitted artifacts.
- Closure omits checked `.str` actor source execution through Mantle.

---

## 5. Execution Order

The milestones are ordered. Do not begin implementation-bearing work for `full-target-1` until `full-target-0` exists and is reviewed.

`full-target-0` is complete when its conformance matrix, gap map, claim ledger, scope lock, scoping feature declaration, run result, observability stream, reports, and harness checks exist. Once that gate is present and reviewed, the first implementation-bearing branch starts at `full-target-1`.

The current implementation branch carries the milestone-evidence sequence through `full-target-7`. The sequence remains valid only because `full-target-0` has reviewed, harness-checked scoping evidence for the gap map, claim ledger, scope lock, and closure inputs.

The implementation-bearing `full-target-1` through `full-target-7` milestones have evaluator-backed run results, generated scenario-backed corpus, and generated artifacts derived from that evaluator path.

This roadmap is subordinate to the Strata, Mantle, and harness specs. It may add
ordering, evidence, and reproducibility gates, but it must not narrow the final
spec obligations or convert implementation work into wording-only completion.
If a milestone requirement, evaluator, corpus case, or artifact conflicts with
the final spec shape, fix the implementation or proof path. Do not weaken this
roadmap, the specs, or the emitted evidence to match an incomplete
implementation.

Required branch sequence after `full-target-0`:

1. Add `full-target-1` corpus entries and harness checks for real distributed source syntax and required rejections.
2. Complete `full-target-2` with repository admission, artifact policy, semantic-evidence, diagnostic, provenance, and attestation checks.
3. Complete `full-target-3` with source-to-runtime Strata actor execution, Mantle runtime profile, observability, distributed supervision, partition, and reconciliation checks.
4. Complete `full-target-4` with broader IFC, declared constant-time backend, and causal revocation checks.
5. Complete `full-target-5` with explicit upgrade admission and typed upgrade rejection checks.
6. Complete `full-target-6` with explicit federation admission and typed cross-cluster rejection checks.
7. Complete `full-target-7` only by aggregating the prior evaluator-backed run results, source-to-runtime execution evidence, metrics, oracle results, redaction policy, non-claims, provenance, attestation, and publication boundary.

After `full-target-0`, proceed one milestone at a time. Each milestone may be split into smaller PRs, but the milestone is not closed until all required artifacts, positive corpus, negative corpus, reports, and harness checks exist.

---

## 6. Verification Policy

Every post-MVP implementation PR should run at least:

```sh
cargo fmt --all --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

Milestone-specific emitters should also be run and compared against committed artifacts. If generated artifacts drift, either regenerate them intentionally or fix the evaluator. Do not weaken the checker, runtime, or docs to make stale artifacts pass.

For source-surface work, also verify:

- no stale source extension or content-type drift;
- every `.str` corpus file parses as Strata source;
- unsupported features reject with the intended diagnostic family;
- formatting round-trips for newly admitted syntax.

For runtime-surface work, also verify:

- success evidence goes through the same runtime API as failure evidence where applicable;
- typed failure classes are distinguishable;
- observability explains every accepted and rejected outcome;
- feature declarations match the runtime profile actually exercised.

---

## 7. Current Completion State

The current branch completes the post-MVP milestone-evidence sequence through `full-target-7` only when `full-target-0` scoping evidence is reviewed and harness-checked.

The implementation-bearing generated corpus must be source-visible and scenario-backed, the evaluator must exercise the relevant parser/checker/runtime/artifact path, and the emitted records must be shaped like the Strata, Mantle, and harness artifacts they claim to evidence. This is a full-target evidence boundary, not a production hardening or operational SLA claim, and it still requires checked `.str` actor source to execute through Mantle before closure.

The completion language in this section is a non-weakening invariant. It cannot
be used to lower the implementation standard, recast missing language or runtime
behavior as a documentation issue, or mark a `full-target-*` milestone complete
because the artifacts are well worded. The only acceptable direction for
roadmap edits is to preserve or tighten the path from MVP completion to the
fully specified Strata language, Mantle runtime, and evaluation harness.

The required current invariant is that every generated implementation-bearing `full-target-1` through `full-target-7` run result, corpus file, conformance matrix, report, and publication artifact is generated from `strata_harness::full_target_expected_outputs()` and compared by the harness. The required execution invariant is that `full-target-3` owns the first source-derived Mantle execution path and `full-target-7` refuses publication without that evidence.

`full-target-0` remains the separate scoping baseline covered by dedicated harness checks and emitted scoping records. A stale artifact, hand-edited artifact, label-only corpus case, generic proof wrapper, or unchecked publication bundle is a verification failure.

`full-target-7` should be considered complete only when `cargo run -p strata-harness --bin fulltarget_emit`, `cargo fmt --all --check`, `cargo test --workspace --all-targets`, and `cargo clippy --workspace --all-targets -- -D warnings` all succeed, the generated artifacts match the committed artifact set, and source-to-runtime execution evidence proves a checked `.str` actor program executed through Mantle.
