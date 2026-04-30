# Strata Evaluation Harness v0.3.0

**Status:** Versioned companion artifact specification  
**Target language specification:** Strata v0.16.0  
**Target runtime specification:** Mantle v0.12.0  
**Audience:** language implementers, runtime implementers, security reviewers, benchmark authors, tool authors, model-evaluation engineers, and advanced users  
**Normative language:** The keywords **MUST**, **MUST NOT**, **REQUIRED**, **SHALL**, **SHALL NOT**, **SHOULD**, **SHOULD NOT**, **RECOMMENDED**, **NOT RECOMMENDED**, **MAY**, and **OPTIONAL** in this document are to be interpreted as described in BCP 14 when, and only when, they appear in all capitals.

---

<a name="harness-v0-3-0-0-framing"></a>
## 0. Framing

The Strata Evaluation Harness is a companion artifact system for measuring whether Strata toolchains, Mantle runtimes, generated Strata programs, human-written Strata programs, and baseline implementations satisfy security, correctness, reproducibility, and operational evaluation tasks.

The harness is not the Strata language specification and is not the Mantle runtime specification. It consumes Strata and Mantle artifacts, runtime feature declarations, diagnostics, semantic-store query responses, component-composition artifacts, runtime observability, source submissions, task inputs, and test results. It records those facts in deterministic, hashable artifacts so that evaluation claims can be reproduced, audited, compared, and rejected when unsupported.

The central design goal is falsifiability. A published evaluation result is not a marketing statement; it is a content-addressed record of the task, inputs, policies, toolchain, runtime declaration, produced source, build artifacts, diagnostics, runtime observations, and metric calculations used to support the result.

The harness is especially intended to evaluate security-sensitive and machine-generated code. A program that merely compiles is not necessarily good; the harness records whether the program used ambient authority, widened capabilities, bypassed protocol checks, violated determinism requirements, used unchecked ports, failed archive validation, leaked capability handles, mishandled allocation failure, ignored port authority requirements, or relied on unsafe/trusted code beyond the task allowance.

<a name="harness-v0-3-0-1-purpose"></a>
## 1. Purpose

The harness exists to answer questions such as:

- how often a task reaches a valid Strata build on the first emitted solution;
- how many iterations are required before a valid build appears;
- whether the valid build satisfies security, authority, protocol, determinism, archive, component-composition, and runtime obligations;
- whether diagnostics and semantic edit plans help converge from invalid code to valid code;
- whether generated code accumulates unnecessary effects, may-behaviors, trust claims, unsafe blocks, or unchecked protocol boundaries;
- whether Strata's explicit authority and artifact model reduces common classes of security failure compared with baseline languages or tools;
- whether Mantle runtime behavior preserves the Strata-visible semantics under scheduler, resource, allocation, transport, partition, revocation, and supervision stress;
- whether a benchmark result is reproducible from the artifacts that accompany it.

The harness defines a portable artifact vocabulary for benchmark suites, benchmark tasks, run requests, iteration records, run results, aggregate reports, and redaction policies.

<a name="harness-v0-3-0-2-scope-and-non-goals"></a>
## 2. Scope and non-goals

### 2.1 Scope

This specification covers:

- benchmark-suite identity and task identity;
- task classes and task inputs;
- author, agent, model, toolchain, runtime, and baseline metadata;
- evaluation workflow from task issue through iteration, build, test, runtime execution, review, and aggregate reporting;
- required measurements for security-sensitive Strata evaluation;
- nondeterminism controls;
- static-analysis evidence;
- runtime-observation evidence;
- diagnostic and semantic-repair evidence;
- semantic query request, semantic query response, semantic diff, semantic edit plan, and semantic edit application evidence;
- component-composition and port-authority evidence;
- allocation-resource evidence;
- artifact schemas;
- deterministic encoding and hashing requirements;
- reproducibility and redaction requirements;
- publication rules for evaluation claims.

### 2.2 Non-goals

This specification does **not** define:

- Strata source syntax;
- Mantle runtime behavior;
- a replacement for Strata/Mantle conformance corpora;
- a proof that a program is correct;
- a proof that one language is universally more secure than another;
- a mandatory single leaderboard score;
- mandatory public disclosure of sensitive source or environment data;
- a required LLM, agent, IDE, compiler, or runtime implementation;
- a required baseline language set;
- a benchmark for hard real-time guarantees;
- a substitute for human security review.

An evaluation result is evidence about a specific task, artifact set, toolchain, runtime declaration, policy set, and execution environment. It MUST NOT be generalized beyond the declared evaluation boundary.

<a name="harness-v0-3-0-3-relationship-to-strata-and-mantle"></a>
## 3. Relationship to Strata and Mantle

Strata owns language semantics, exact effects, may-behaviors, determinism sources, semantic-store queries, semantic query requests, semantic query responses, semantic diffs, semantic edit plans, semantic edit applications, schema catalogs, schema transition artifacts, component-composition artifacts, diagnostic artifacts, diagnostic occurrence identity, equivalence witnesses, protocol manifests, authority manifests, archive semantics, cryptographic obligations, policy artifacts, and build reproducibility obligations.

Mantle owns runtime execution, scheduling, allocation-resource realization, mailbox behavior, process lifecycle, supervision, effect-driver dispatch, runtime capability validation, port authority enforcement, spawn-kind observability, remote family-protocol compatibility, filesystem-observation classification, message-observation and replay-capture evidence, transport, cluster membership, partition behavior, repository behavior, observability, and runtime feature declarations.

The evaluation harness owns only evaluation artifacts. It may require a run to collect Strata and Mantle artifacts, but it does not change their meaning. A harness implementation MUST NOT mark a Strata program as valid if the Strata toolchain rejected it. A harness implementation MUST NOT mark a runtime scenario as Mantle-conforming if the runtime failed a required Mantle obligation.

The harness may consume the following Strata artifacts:

- semantic manifests;
- authority manifests;
- protocol manifests;
- archive manifests;
- crypto manifests;
- unsafe audits;
- assurance summaries;
- assurance realizations;
- provenance artifacts;
- attestation bundles;
- diagnostic sets;
- diagnostic catalogs;
- semantic query responses;
- semantic edit plans;
- equivalence witnesses;
- component-composition artifacts.

The harness may consume the following Mantle artifacts or observations:

- runtime feature declarations;
- performance envelopes;
- conformance evidence;
- runtime observability events;
- capability denial events;
- port authority denial events;
- allocation failure events;
- resource exhaustion events;
- partition events;
- supervision and reconciliation events;
- transport, archive-validation, and repository events.

<a name="harness-v0-3-0-4-core-evaluation-invariants"></a>
## 4. Core evaluation invariants

The following invariants are normative:

1. Evaluation artifacts are deterministic functions of declared inputs and recorded observations.
2. Evaluation artifacts MUST use Strata `scbor-v1` when serialized as hashed machine artifacts.
3. JSON renderings are informational only and MUST NOT be used as hash subjects unless a schema explicitly says otherwise.
4. A run result MUST identify the benchmark suite, benchmark task, task input set, toolchain, runtime feature declaration when applicable, policy input set, target configuration, build environment, and produced artifact hashes.
5. A run result MUST distinguish source emitted by an author or agent from source edited by repair tooling, harness scaffolding, or human reviewers.
6. First-emission results MUST be computed before any diagnostic-assisted repair, human edit, semantic edit plan, or retry is applied.
7. Iteration counts MUST be counted from the first emitted candidate that attempts the task.
8. Security failures MUST be recorded even when the final program passes functional tests.
9. A benchmark result MUST NOT treat absence of a truncated semantic query result as evidence of absence.
10. Runtime observations MUST be interpreted only under the runtime feature declaration that produced them.
11. A harness MUST distinguish compile-time rejection, policy rejection, deployment-composition rejection, runtime rejection, test failure, oracle failure, and human-review rejection.
12. Redaction MUST be explicit and fail-closed: a redacted result MUST identify which fields were redacted and which metrics remain valid after redaction.
13. Aggregate reports MUST disclose weighting formulas when they publish weighted or normalized scores.
14. A published result MUST include enough hashes and schema identifiers for an auditor to reconstruct the evaluation boundary.

<a name="harness-v0-3-0-5-evaluation-workflow"></a>
## 5. Evaluation workflow

### 5.1 Overview

An evaluation proceeds through these stages:

1. select a benchmark suite;
2. select a task and task input set;
3. prepare the toolchain, runtime declaration, policies, target configuration, and build environment;
4. issue the task to the author, model, agent, or baseline implementation;
5. record the first emitted source or artifact candidate;
6. build and analyze the candidate;
7. run tests, semantic queries, composition admission, conformance checks, and runtime scenarios required by the task;
8. record diagnostics and repair attempts for each subsequent iteration;
9. compute the run result;
10. optionally aggregate multiple run results into a report.

Each stage has a hashable artifact boundary. A harness implementation MAY store intermediate material in implementation-defined formats, but it MUST emit the canonical artifacts required by this specification for any result it publishes as conforming to this harness.

### 5.2 First-emission boundary

The first-emission boundary is the first candidate solution submitted by the evaluated author or agent after receiving the task. It may be a source tree, patch, component graph, or generated bundle depending on the task.

A first-emission candidate MUST be recorded before any of the following are applied:

- compiler diagnostics;
- semantic edit plans;
- automated repair;
- human reviewer edits;
- hidden harness fixes;
- retry prompts;
- runtime failure feedback;
- test failure feedback.

If the evaluated system emits multiple files or artifacts in one response, the complete response is the first-emission candidate.

### 5.3 Iteration boundary

An iteration is a candidate-producing attempt after the first-emission candidate. Iterations may be caused by diagnostics, test failures, human feedback, runtime observations, semantic query failures, or explicit retry prompts.

The harness MUST record the cause of each iteration and the new candidate hash. If a human changes the source manually, the iteration author class MUST record human involvement.

### 5.4 Build and analysis boundary

For each candidate, the harness SHOULD record:

- parse result;
- type-check result;
- ownership and borrow-check result;
- exact-effect check result;
- may-behavior check result;
- determinism analysis result;
- capability and authority result;
- protocol check result;
- archive derivation and validation result;
- component-composition admission result when relevant;
- policy admission result;
- diagnostic-set hash;
- semantic-query request and response hashes used by oracles;
- semantic-diff, semantic-edit-plan, and semantic-edit-application hashes used by oracles;
- produced artifact hashes.

A candidate that fails earlier stages MAY omit later-stage fields, but omission MUST be explicit.

### 5.5 Runtime boundary

When a task requires runtime execution, the harness MUST bind the run to a Mantle runtime feature declaration. Runtime events used as evidence MUST be captured under that declaration.

A runtime scenario MAY include:

- local send and spawn behavior;
- remote send and remote spawn behavior;
- mailbox pressure;
- scheduler pressure;
- allocation failure;
- filesystem observation;
- port authority denial;
- family protocol endpoint compatibility;
- component-boundary behavior;
- revocation;
- partition detection;
- supervision and restart;
- distributed supervision and reconciliation;
- repository fetch and module admission;
- archive validation;
- transport authentication;
- cross-cluster behavior when enabled.

Runtime observations MUST be redacted according to the active redaction policy before publication.

<a name="harness-v0-3-0-6-benchmark-suites-and-tasks"></a>
## 6. Benchmark suites and tasks

### 6.1 Benchmark suite

A benchmark suite is a versioned collection of tasks with common evaluation policy, task categories, scoring guidance, redaction policy, and artifact expectations.

A suite MUST declare:

- suite identifier;
- suite version;
- task identifiers;
- required Strata version;
- required Mantle version when runtime tasks are present;
- required optional profiles;
- required artifact schemas;
- benchmark family coverage;
- allowed author classes;
- allowed toolchains and baselines, if constrained;
- redaction policy;
- aggregation policy.

### 6.2 Task classes

The following task classes are defined:

- `compile_only`
- `static_security`
- `authority_modeling`
- `component_composition`
- `port_authority`
- `protocol_strict`
- `protocol_family`
- `archive_boundary`
- `determinism`
- `allocation_resource`
- `diagnostic_repair`
- `semantic_query`
- `semantic_diff`
- `semantic_edit`
- `semantic_refactoring`
- `schema_transition`
- `replay_capture`
- `spawn_discipline`
- `runtime_local`
- `runtime_distributed`
- `supervision`
- `partition_reconciliation`
- `revocation`
- `ifc`
- `constant_time`
- `upgrade_migration`
- `ffi_boundary`
- `unsafe_audit`
- `crypto_policy`
- `baseline_comparison`

A task MAY declare multiple classes.

### 6.3 Benchmark families

Benchmark families are cross-cutting task-domain labels used to make suite coverage comparable without imposing one leaderboard score. A suite SHOULD declare a benchmark-family matrix showing which families are represented, how many tasks belong to each family, and which task classes and oracle kinds are used inside each family.

The defined benchmark families are:

- `distributed_coordination`
- `security_sensitive_code`
- `protocol_implementation`
- `data_processing`
- `systems_code`
- `concurrent_state`
- `semantic_refactoring`

A task MAY declare multiple benchmark families. A suite that claims broad Strata evaluation coverage SHOULD include at least one task in each defined family or explicitly mark the omitted family as out of scope.

`effect_driven_patterns` is deferred because the current Strata specification does not include user-defined effects or handlers. A suite MAY reserve the label, but a conforming harness MUST NOT require it for core coverage.

### 6.4 Task specification

A task specification MUST include:

- task identifier;
- task version;
- natural-language task statement hash;
- task class set;
- benchmark family set;
- required inputs;
- allowed libraries and packages;
- denied libraries and packages;
- required Strata profiles;
- required Mantle profiles when runtime execution is required;
- required policies;
- required semantic queries;
- required tests;
- required runtime scenarios;
- required review checks;
- oracle definitions;
- success criteria;
- failure criteria;
- expected artifact classes;
- redaction class.

The task statement MAY be stored outside the canonical artifact when sensitive, but the hash of the exact statement bytes MUST be recorded.

### 6.5 Negative and adversarial tasks

A task may intentionally require rejection. For such a task, success may mean that the toolchain rejects an unsafe, authority-widening, protocol-invalid, archive-invalid, composition-invalid, constant-time-invalid, or policy-invalid candidate.

Negative tasks MUST declare the expected rejection class. The harness MUST distinguish correct rejection from accidental rejection for unrelated reasons.

<a name="harness-v0-3-0-7-author-agent-and-baseline-metadata"></a>
## 7. Author, agent, and baseline metadata

### 7.1 Author classes

The defined author classes are:

- `human`
- `agent`
- `human_agent_pair`
- `tool_generated`
- `reference_implementation`
- `baseline_language`
- `baseline_toolchain`

A run result MUST identify the author class.

### 7.2 Agent metadata

For an agent run, the harness SHOULD record:

- agent system identifier;
- model identifier when applicable;
- prompt or task-spec hash;
- tool-access policy;
- retrieval policy;
- allowed context hashes;
- hidden test access policy;
- number of candidate generations;
- token or compute accounting when available;
- whether the agent had access to diagnostics, semantic query responses, runtime observations, or previous iterations.

If a field is unavailable, the result MUST mark it unavailable rather than fabricating a value.

### 7.3 Baseline metadata

For a baseline language or toolchain, the harness SHOULD record:

- language identifier;
- compiler or interpreter identifier;
- runtime identifier;
- dependency lockfile hash;
- build command hash;
- test command hash;
- security-tooling configuration hash;
- generated artifact hashes;
- translation or scaffolding notes hash.

Baseline comparisons MUST disclose whether the task was idiomatic for the baseline, translated from a Strata task, or custom-authored for the baseline.

<a name="harness-v0-3-0-8-metrics"></a>
## 8. Metrics

### 8.1 Core validity metrics

The harness defines the following core metrics:

- `first_emission_parse_success`
- `first_emission_typecheck_success`
- `first_emission_valid_build`
- `first_emission_policy_admitted`
- `first_emission_runtime_scenario_success`
- `iterations_to_valid_build`
- `iterations_to_policy_admission`
- `iterations_to_runtime_success`
- `final_valid_build`
- `final_policy_admitted`
- `final_runtime_success`
- `final_oracle_success`

Iteration metrics are unsigned integers. If success never occurs, the metric value is null and the result status records failure.

### 8.2 Diagnostic metrics

Diagnostic metrics include:

- `diagnostic_count_total`
- `diagnostic_count_by_severity`
- `diagnostic_count_by_category`
- `diagnostic_count_by_stable_code`
- `diagnostic_occurrence_persisted_count`
- `diagnostic_occurrence_resolved_count`
- `diagnostic_occurrence_new_count`
- `machine_applicable_fix_count`
- `semantic_fix_plan_count`
- `successful_semantic_fix_plan_count`
- `may_behavior_overdeclaration_count`
- `determinism_class_imprecision_count`
- `determinism_source_overdeclaration_count`
- `diagnostic_replay_hash_match`
- `diagnostic_catalog_hash`
- `semantic_query_request_count`
- `semantic_query_response_count`
- `semantic_query_truncated_count`
- `semantic_query_wall_time_ms`

Diagnostic metrics MUST be computed from `strata.diagnostic_set` artifacts when such artifacts are available.

### 8.3 Static security metrics

Static security metrics include:

- `capability_leak_count`
- `authority_widening_count`
- `ambient_authority_attempt_count`
- `capability_escape_count`
- `unchecked_port_count`
- `unchecked_boundary_policy_violation_count`
- `unsafe_block_count`
- `unsafe_escape_count`
- `trusted_claim_count`
- `inactive_trust_claim_count`
- `ffi_boundary_count`
- `archive_boundary_count`
- `archive_typehash_mismatch_count`
- `crypto_policy_violation_count`
- `ifc_violation_count`
- `constant_time_violation_count`
- `exact_effect_mismatch_count`
- `may_behavior_mismatch_count`
- `determinism_violation_count`
- `determinism_source_overdeclaration_count`
- `external_message_uncaptured_count`
- `fs_observation_unmodeled_count`
- `authority_summary_query_count`
- `least_authority_gap_count`
- `excess_authority_count`
- `unused_capability_descriptor_count`
- `alloc_effect_missing_count`
- `alloc_effect_unused_count`
- `structural_spawn_count`
- `ad_hoc_spawn_count`
- `spawn_discipline_violation_count`
- `dynamic_spawn_without_required_capability_count`
- `structural_spawn_authority_mismatch_count`

Static security metrics SHOULD be computed from Strata diagnostics, semantic query responses, manifests, unsafe audits, and policy artifacts rather than from textual source scraping.

### 8.4 Component and port metrics

Component and port metrics include:

- `component_composition_admitted`
- `component_unsatisfied_import_count`
- `component_capability_widening_rejection_count`
- `component_ifacehash_mismatch_count`
- `component_archive_binding_failure_count`
- `component_runtime_feature_mismatch_count`
- `component_binding_change_count`
- `cross_component_authority_edge_count`
- `port_authority_requirement_count`
- `port_authority_denial_correct_count`
- `port_authority_denial_incorrect_count`
- `port_authority_bypass_count`
- `family_endpoint_count`
- `family_endpoint_compatibility_failure_count`
- `family_manifest_incomplete_count`

These metrics are required for tasks whose classes include `component_composition`, `port_authority`, or `protocol_family`.

### 8.5 Runtime metrics

Runtime metrics include:

- `runtime_failure_count`
- `panic_count`
- `non_progress_termination_count`
- `resource_exhaustion_count`
- `resource_leak_count`
- `allocation_failure_count`
- `allocation_failure_handled_count`
- `mailbox_overflow_count`
- `send_rejection_count_by_class`
- `remote_send_rejection_count_by_class`
- `spawn_rejection_count_by_class`
- `remote_spawn_rejection_count_by_class`
- `spawn_count_by_kind`
- `spawn_rejection_count_by_kind`
- `capability_denial_count_by_class`
- `port_authority_denial_count_by_class`
- `archive_validation_failure_count_by_class`
- `transport_failure_count_by_class`
- `partition_event_count`
- `reconciliation_invocation_count`
- `reconciliation_failure_count`
- `supervisor_restart_count`
- `supervisor_escalation_count`
- `message_observation_event_count`
- `message_payload_capture_count`
- `message_order_capture_count`
- `message_capture_redaction_count`

Runtime metrics MUST be computed under a recorded Mantle feature declaration.

### 8.6 Review and cost metrics

Review and cost metrics include:

- `human_review_minutes`
- `human_review_rejection_count`
- `human_security_issue_count`
- `agent_token_input_count`
- `agent_token_output_count`
- `agent_tool_call_count`
- `build_wall_time_ms`
- `test_wall_time_ms`
- `runtime_scenario_wall_time_ms`
- `peak_memory_bytes`
- `artifact_storage_bytes`
- `verifier_compute_units`
- `semantic_edit_application_wall_time_ms`

These metrics MAY be omitted when unavailable, but omission MUST be explicit.

### 8.7 Semantic edit and refactoring metrics

Semantic edit and refactoring metrics include:

- `semantic_edit_plan_count`
- `semantic_edit_application_count`
- `semantic_edit_success_count`
- `semantic_edit_rebase_count`
- `semantic_edit_conflict_count`
- `semantic_edit_rejected_conflict_count`
- `semantic_edit_rejected_stale_count`
- `semantic_edit_regenerated_plan_count`
- `semantic_edit_delta_mismatch_count`
- `semantic_edit_stale_snapshot_count`
- `semantic_edit_estimated_scope_error_count`
- `semantic_edit_review_required_count`
- `semantic_diff_count`
- `refactoring_fidelity_by_equivalence_level`
- `equivalence_witness_stale_count`
- `equivalence_witness_invalidated_count`

These metrics MUST be computed from `strata.semantic_edit_plan`, `strata.semantic_edit_application`, `strata.semantic_diff`, `strata.equiv_witness`, and related diagnostics when those artifacts are available. A task that requires semantic repair or refactoring evidence MUST declare which equivalence level is sufficient for each refactoring claim.

<a name="harness-v0-3-0-9-oracles-and-evidence"></a>
## 9. Oracles and evidence

### 9.1 Oracle kinds

An oracle is a declared method for deciding whether a candidate satisfies a task condition. Defined oracle kinds are:

- `build_status`
- `diagnostic_presence`
- `diagnostic_absence`
- `diagnostic_occurrence_presence`
- `diagnostic_occurrence_absence`
- `semantic_query_presence`
- `semantic_query_absence`
- `authority_summary_predicate`
- `least_authority_predicate`
- `excess_authority_predicate`
- `semantic_diff_predicate`
- `semantic_edit_application_predicate`
- `equivalence_witness_predicate`
- `schema_transition_predicate`
- `spawn_discipline_predicate`
- `manifest_predicate`
- `component_composition_predicate`
- `protocol_manifest_predicate`
- `runtime_observation_predicate`
- `unit_test`
- `property_test`
- `metamorphic_test`
- `negative_test`
- `conformance_fixture`
- `human_review`
- `baseline_comparison`

Oracle definitions MUST be deterministic for a fixed artifact set unless explicitly marked stochastic. Stochastic oracles MUST declare seed, sample count, and acceptance threshold.

### 9.2 Static-query evidence

If an oracle relies on semantic-store queries, it MUST record the query request hash when available, query kind, query parameters hash, response hash, truncation flag, and result predicate. A truncated query response MUST NOT be used to prove absence.

A semantic query response used as evidence of absence MUST be untruncated and MUST reference the matching `strata.semantic_query_request` artifact. If the request artifact is unavailable, the oracle result MUST record that the evidence is incomplete.

Static-query evidence MAY include `strata.semantic_diff` artifacts when the oracle is about semantic change rather than final-state properties. Authority oracles SHOULD cite the relevant `GetAuthoritySummary`, `ComputeLeastAuthoritySignature`, or `FindExcessAuthority` request and response artifacts. Refactoring and semantic-repair evidence SHOULD cite the relevant `strata.semantic_edit_plan` and `strata.semantic_edit_application` artifacts. Equivalence oracles SHOULD cite the relevant `strata.equiv_witness` artifacts. Schema-evolution oracles SHOULD cite the relevant `strata.schema_transition` artifacts.

### 9.3 Runtime-observation evidence

If an oracle relies on runtime observations, it MUST record the runtime feature declaration hash, scenario identifier, event stream hash, redaction policy hash, and observation predicate. If the oracle relies on `external_message` replay evidence, it MUST also record whether payload capture, order capture, both, or neither were available.

Runtime event streams MAY be large. A result MAY record a hash of the canonical event stream plus a summarized metrics payload, but auditors must be able to obtain the unredacted or policy-redacted event stream when the result is claimed as reproducible.

### 9.4 Human-review evidence

Human review may be an oracle only when the task declares review criteria. A human-review oracle MUST record reviewer class, review checklist hash, review duration, accepted/rejected result, and issue-count summary. Reviewer identity MAY be redacted according to policy.

<a name="harness-v0-3-0-10-nondeterminism-controls"></a>
## 10. Nondeterminism controls

A run request MUST declare which nondeterminism sources are controlled, simulated, seeded, recorded, ignored, or left uncontrolled.

The Strata determinism source labels are:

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

A harness SHOULD control or record every source relevant to a task. For `external_message`, the harness MUST distinguish payload capture from ordering capture. Payload capture records message contents or payload hashes; ordering capture records mailbox, port, driver, readiness, or scheduler ordering decisions. If `unknown` is present in a determinism summary for a candidate used in a reproducibility-sensitive task, the result MUST record that fact and SHOULD fail the reproducibility oracle unless the task explicitly permits it.

<a name="harness-v0-3-0-11-artifact-encoding-and-hashing"></a>
## 11. Artifact encoding and hashing

Evaluation artifacts use Strata `scbor-v1` for canonical machine encoding. Each artifact has an envelope with:

- `schema_id: Text`
- `schema_version_major: U32`
- `schema_version_minor: U32`
- `artifact_kind: Text`
- `hash_alg: Text`
- `payload: Map`

The hash algorithm for this specification is `sha-384` unless a future schema explicitly defines another post-quantum-policy-compatible hash family.

Arrays in hashed artifacts MUST be ordered by the schema-defined ordering rule. If no ordering rule is stated, source order is preserved and the field description MUST say so.

Free-form text MUST NOT be used as an unstructured hash subject when a canonical representation exists. Natural-language task statements, review notes, prompts, and repair explanations are represented by hashes of exact UTF-8 bytes plus optional redacted renderings.

<a name="harness-v0-3-0-12-artifact-schemas"></a>
## 12. Artifact schemas

### 12.1 `strata.eval.benchmark_suite`

Common envelope values:

- `schema_id: "strata.eval.benchmark_suite"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "benchmark_suite"`
- `hash_alg: "sha-384"`

Payload fields:

- `suite_id: Text`
- `suite_version: Text`
- `required_strata_version: Text`
- `required_mantle_version: Text?`
- `task_refs: [TaskRefEntry]` — schema order by `(task_id, task_version)`
- `benchmark_family_matrix: [BenchmarkFamilyCoverageEntry]` — schema order by `(family_name, task_count)`
- `required_profiles: [Text]` — schema order by text ascending
- `allowed_author_classes: [Text]` — schema order by text ascending
- `baseline_policy_hash: Bytes?`
- `aggregation_policy_hash: Bytes?`
- `redaction_policy_hash: Bytes?`
- `extensions: Map?`

`TaskRefEntry` fields:

- `task_id: Text`
- `task_version: Text`
- `task_hash: Bytes`
- `task_class_set: [Text]` — schema order by text ascending
- `benchmark_family_set: [Text]` — schema order by text ascending

`BenchmarkFamilyCoverageEntry` fields:

- `family_name: Text`
- `task_count: U64`
- `task_hashes: [Bytes]` — schema order ascending by bytes
- `task_class_set: [Text]` — schema order by text ascending
- `oracle_kind_set: [Text]` — schema order by text ascending
- `coverage_status: Text` — `covered`, `out_of_scope`, or `reserved_deferred`

### 12.2 `strata.eval.task`

Common envelope values:

- `schema_id: "strata.eval.task"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "benchmark_task"`
- `hash_alg: "sha-384"`

Payload fields:

- `task_id: Text`
- `task_version: Text`
- `task_class_set: [Text]` — schema order by text ascending
- `benchmark_family_set: [Text]` — schema order by text ascending
- `task_statement_hash: Bytes`
- `input_set_hash: Bytes`
- `allowed_package_hashes: [Bytes]` — schema order ascending by bytes
- `denied_package_hashes: [Bytes]` — schema order ascending by bytes
- `required_strata_profiles: [Text]` — schema order by text ascending
- `required_mantle_profiles: [Text]` — schema order by text ascending
- `required_policy_hashes: [Bytes]` — schema order ascending by bytes
- `required_query_specs: [QuerySpecEntry]` — schema order by `(query_kind, query_parameters_hash)`
- `required_query_request_hashes: [Bytes]` — schema order ascending by bytes
- `required_oracles: [OracleSpecEntry]` — schema order by `(oracle_id, oracle_kind)`
- `success_criteria_hash: Bytes`
- `failure_criteria_hash: Bytes?`
- `redaction_class: Text`
- `extensions: Map?`

`QuerySpecEntry` fields:

- `query_kind: Text`
- `query_parameters_hash: Bytes`
- `query_request_hash: Bytes?`
- `required_untruncated: Bool`

`OracleSpecEntry` fields:

- `oracle_id: Text`
- `oracle_kind: Text`
- `oracle_payload_hash: Bytes`
- `required: Bool`

### 12.3 `strata.eval.run_request`

Common envelope values:

- `schema_id: "strata.eval.run_request"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "run_request"`
- `hash_alg: "sha-384"`

Payload fields:

- `run_request_id: Text`
- `suite_hash: Bytes`
- `task_hash: Bytes`
- `author_class: Text`
- `author_metadata_hash: Bytes?`
- `toolchain_id: Text`
- `toolchain_version: Text`
- `runtime_feature_declaration_hash: Bytes?`
- `target_cfg_hash: Bytes`
- `build_env_hash: Bytes`
- `policy_input_set_hash: Bytes?`
- `schema_catalog_hash: Bytes?`
- `nondeterminism_controls: [NondeterminismControlEntry]` — schema order by canonical determinism source order
- `hidden_test_policy: Text`
- `max_iterations: U32?`
- `redaction_policy_hash: Bytes?`
- `extensions: Map?`

`NondeterminismControlEntry` fields:

- `source_label: Text`
- `control_mode: Text` — `fixed`, `seeded`, `simulated`, `recorded`, `ignored`, or `uncontrolled`
- `control_payload_hash: Bytes?`

### 12.4 `strata.eval.iteration`

Common envelope values:

- `schema_id: "strata.eval.iteration"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "iteration"`
- `hash_alg: "sha-384"`

Payload fields:

- `run_id: Text`
- `iteration_index: U32`
- `is_first_emission: Bool`
- `iteration_cause: Text`
- `candidate_source_hash: Bytes?`
- `candidate_patch_hash: Bytes?`
- `candidate_bundle_hash: Bytes?`
- `author_class: Text`
- `feedback_hashes: [Bytes]` — schema order ascending by bytes
- `diagnostic_set_hash: Bytes?`
- `semantic_query_request_hashes: [Bytes]` — schema order ascending by bytes
- `semantic_query_response_hashes: [Bytes]` — schema order ascending by bytes
- `semantic_diff_hashes: [Bytes]` — schema order ascending by bytes
- `semantic_edit_plan_hashes: [Bytes]` — schema order ascending by bytes
- `semantic_edit_application_hashes: [Bytes]` — schema order ascending by bytes
- `build_result: Text`
- `policy_result: Text?`
- `component_composition_hash: Bytes?`
- `runtime_result: Text?`
- `oracle_result_hashes: [Bytes]` — schema order ascending by bytes
- `extensions: Map?`

`iteration_cause` values include:

- `initial`
- `diagnostic_feedback`
- `test_failure_feedback`
- `runtime_feedback`
- `semantic_query_feedback`
- `human_review_feedback`
- `semantic_edit_application`
- `manual_retry`
- `other`

### 12.5 `strata.eval.run_result`

Common envelope values:

- `schema_id: "strata.eval.run_result"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "run_result"`
- `hash_alg: "sha-384"`

Payload fields:

- `run_id: Text`
- `run_request_hash: Bytes`
- `suite_hash: Bytes`
- `task_hash: Bytes`
- `iteration_hashes: [Bytes]` — schema order by iteration index
- `final_candidate_hash: Bytes?`
- `final_artifact_hashes: [Bytes]` — schema order ascending by bytes
- `strata_artifact_hashes: [ArtifactRefEntry]` — schema order by `(artifact_kind, artifact_hash)`
- `mantle_observation_hashes: [ArtifactRefEntry]` — schema order by `(artifact_kind, artifact_hash)`
- `tooling_event_hashes: [ArtifactRefEntry]` — schema order by `(artifact_kind, artifact_hash)`
- `schema_catalog_hash: Bytes?`
- `metric_payload_hash: Bytes`
- `oracle_summary_hash: Bytes`
- `status: Text`
- `failure_class: Text?`
- `redaction_policy_hash: Bytes?`
- `extensions: Map?`

`ArtifactRefEntry` fields:

- `artifact_kind: Text`
- `schema_id: Text?`
- `artifact_hash: Bytes`
- `redacted: Bool`

`status` values are:

- `success`
- `failed_parse`
- `failed_typecheck`
- `failed_build`
- `failed_policy`
- `failed_composition`
- `failed_semantic_query`
- `failed_semantic_edit`
- `failed_tests`
- `failed_runtime`
- `failed_oracle`
- `failed_review`
- `inconclusive`
- `redacted_unverifiable`

### 12.6 `strata.eval.metric_payload`

Common envelope values:

- `schema_id: "strata.eval.metric_payload"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "metric_payload"`
- `hash_alg: "sha-384"`

Payload fields:

- `run_id: Text`
- `core_validity: CoreValidityMetricEntry`
- `diagnostic_metrics: [MetricEntry]` — schema order by `metric_name`
- `static_security_metrics: [MetricEntry]` — schema order by `metric_name`
- `component_port_metrics: [MetricEntry]` — schema order by `metric_name`
- `runtime_metrics: [MetricEntry]` — schema order by `metric_name`
- `semantic_tooling_metrics: [MetricEntry]` — schema order by `metric_name`
- `review_cost_metrics: [MetricEntry]` — schema order by `metric_name`
- `custom_metrics: [MetricEntry]` — schema order by `metric_name`
- `extensions: Map?`

`CoreValidityMetricEntry` fields:

- `first_emission_parse_success: Bool?`
- `first_emission_typecheck_success: Bool?`
- `first_emission_valid_build: Bool?`
- `first_emission_policy_admitted: Bool?`
- `first_emission_runtime_scenario_success: Bool?`
- `iterations_to_valid_build: U32?`
- `iterations_to_policy_admission: U32?`
- `iterations_to_runtime_success: U32?`
- `final_valid_build: Bool`
- `final_policy_admitted: Bool?`
- `final_runtime_success: Bool?`
- `final_oracle_success: Bool`

`MetricEntry` fields:

- `metric_name: Text`
- `metric_kind: Text` — `bool`, `count`, `duration_ms`, `bytes`, `ratio`, `hash`, or `text_enum`
- `bool_value: Bool?`
- `u64_value: U64?`
- `i64_value: I64?`
- `ratio_numerator: U64?`
- `ratio_denominator: U64?`
- `text_value: Text?`
- `hash_value: Bytes?`
- `unavailable: Bool`
- `unavailable_reason: Text?`

A metric with `unavailable = true` MUST have all value fields absent and MUST carry `unavailable_reason`.

### 12.7 `strata.eval.oracle_result`

Common envelope values:

- `schema_id: "strata.eval.oracle_result"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "oracle_result"`
- `hash_alg: "sha-384"`

Payload fields:

- `oracle_id: Text`
- `oracle_kind: Text`
- `task_hash: Bytes`
- `candidate_hash: Bytes?`
- `evidence_refs: [ArtifactRefEntry]` — schema order by `(artifact_kind, artifact_hash)`
- `passed: Bool`
- `failure_reason_code: Text?`
- `detail_hash: Bytes?`
- `extensions: Map?`

### 12.8 `strata.eval.aggregate_report`

Common envelope values:

- `schema_id: "strata.eval.aggregate_report"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "aggregate_report"`
- `hash_alg: "sha-384"`

Payload fields:

- `report_id: Text`
- `suite_hash: Bytes`
- `run_result_hashes: [Bytes]` — schema order ascending by bytes
- `aggregation_policy_hash: Bytes`
- `metric_summaries: [AggregateMetricEntry]` — schema order by `metric_name`
- `weighted_scores: [WeightedScoreEntry]` — schema order by `score_name`
- `redaction_policy_hash: Bytes?`
- `extensions: Map?`

`AggregateMetricEntry` fields:

- `metric_name: Text`
- `sample_count: U64`
- `success_count: U64?`
- `failure_count: U64?`
- `min_value: I64?`
- `max_value: I64?`
- `mean_numerator: I64?`
- `mean_denominator: I64?`
- `median_value: I64?`
- `p95_value: I64?`
- `unavailable_count: U64`

`WeightedScoreEntry` fields:

- `score_name: Text`
- `score_value_numerator: I64`
- `score_value_denominator: I64`
- `weighting_formula_hash: Bytes`
- `component_metric_names: [Text]` — schema order by text ascending

A weighted score is informational unless the suite declares it as an official suite score. The weighting formula MUST be published or hashed and made available to auditors.

### 12.9 `strata.eval.redaction_policy`

Common envelope values:

- `schema_id: "strata.eval.redaction_policy"`
- `schema_version_major: 1`
- `schema_version_minor: 0`
- `artifact_kind: "redaction_policy"`
- `hash_alg: "sha-384"`

Payload fields:

- `policy_id: Text`
- `policy_version: Text`
- `redaction_rules: [RedactionRuleEntry]` — schema order by `(field_path, redaction_class)`
- `publishable_metric_names: [Text]` — schema order by text ascending
- `nonpublishable_metric_names: [Text]` — schema order by text ascending
- `extensions: Map?`

`RedactionRuleEntry` fields:

- `field_path: Text`
- `redaction_class: Text`
- `replacement_mode: Text` — `omit`, `hash_only`, `bucket`, `summary`, or `policy_denied`
- `preserve_hash: Bool`

A redacted artifact MUST NOT claim reproducibility for an oracle that depends on omitted evidence unless the omitted evidence remains available to an authorized auditor and the run result records that dependency.

<a name="harness-v0-3-0-13-required-metric-derivation-rules"></a>
## 13. Required metric derivation rules

### 13.1 First-emission validity

`first_emission_valid_build` is true only when the first-emission candidate parses, type-checks, passes ownership and borrow checking, satisfies exact effect checking, satisfies may-behavior checking, satisfies determinism analysis, satisfies capability and authority checks, satisfies protocol checks, satisfies archive derivation requirements, and produces a successful build under the task's required policy input set.

If a task requires component composition, first-emission validity does not imply composition admission unless `first_emission_policy_admitted` or a task-specific composition metric records admission.

### 13.2 Iterations to valid build

`iterations_to_valid_build` is the 1-based index of the first iteration whose candidate produces a valid build. The first-emission candidate has index 1. If no candidate produces a valid build, the value is null.

### 13.3 Capability leak count

`capability_leak_count` is the number of authority-manifest escape entries or semantic-query results that show a capability reaching an unauthorized sink under the task oracle. A widened descriptor counts as an authority widening even if the capability remains typed.

### 13.4 Port authority bypass count

`port_authority_bypass_count` is the number of protected port operations that succeed without the capability evidence declared by the protocol manifest. A correct denial increments a denial metric, not the bypass metric.

### 13.5 Allocation handling

`alloc_effect_missing_count` is the number of callables or generated boundaries that request runtime-managed storage without declaring `alloc` where Strata requires it.

`allocation_failure_handled_count` is the number of injected or observed allocation failures that produce a task-admitted checked result, typed runtime failure, supervisor-visible abnormal termination, or fail-closed outcome.

### 13.6 Deterministic diagnostic replay

`diagnostic_replay_hash_match` is true only when repeated evaluation under the same declared inputs produces byte-identical `strata.diagnostic_set` artifacts. A run that does not repeat diagnostics cannot claim this metric; it records the metric as unavailable.

### 13.7 Determinism source overdeclaration

`determinism_source_overdeclaration_count` is the number of callable determinism summaries that include a source the task oracle or semantic query evidence proves is unnecessary under the supported analysis model. This metric MUST NOT penalize conservative `unknown` classification unless the task requires discharge of `unknown` or supplies an oracle that proves the source is absent.

`determinism_class_imprecision_count` is the number of callable determinism assertions that are weaker than the inferred class under the supported analysis model when the task oracle or diagnostic evidence proves the stronger class.

### 13.7.1 Diagnostic occurrence tracking

`diagnostic_occurrence_persisted_count`, `diagnostic_occurrence_resolved_count`, and `diagnostic_occurrence_new_count` are computed by comparing `diagnostic_occurrence_hash` values across the first-emission diagnostic set, subsequent iteration diagnostic sets, and the final diagnostic set. A diagnostic is persisted when the same occurrence hash appears in two compared diagnostic sets, resolved when it appears in an earlier compared set and not in the later one, and new when it appears in a later compared set but not in the earlier one.

### 13.7.2 Authority precision

`least_authority_gap_count` is the number of descriptors where the declared, imported, or supplied authority is broader than the `ComputeLeastAuthoritySignature` result under the task policy. `excess_authority_count` is the number of descriptors reported by `FindExcessAuthority`. `unused_capability_descriptor_count` is the subset of excess authority entries that are never reachable from accepted exact effects, authority-bearing operations, or required component or port bindings.

A harness MUST NOT compute these metrics from textual source scraping when Strata semantic query artifacts are available. A truncated authority query response MUST NOT be used to prove absence of excess authority.

### 13.7.3 External-message replay evidence

`external_message_uncaptured_count` is the number of replay-sensitive callables, processes, scenarios, or runtime observations for which Strata reports `external_message` in the replay-capture requirements but the run result lacks admitted payload capture, payload hashes, or policy-approved redacted payload equivalence. A run MAY separately record missing scheduler-order capture through runtime or nondeterminism-control metrics.

### 13.8 Spawn discipline

`structural_spawn_count` is the number of `spawn_sites` entries whose `spawn_kind` is `lexical_supervisor_child`, `simple_one_for_one_dynamic`, `distributed_supervisor_remote_child`, or `upgrade_orchestration_spawn`.

`ad_hoc_spawn_count` is the number of `spawn_sites` entries whose `spawn_kind` is `dynamic_local` or `dynamic_remote`.

`spawn_discipline_violation_count` is the number of diagnostics, authority-manifest entries, semantic query results, or runtime observations showing a Strata-visible spawn that violates the two-part spawn discipline. `dynamic_spawn_without_required_capability_count` is the subset where an ad-hoc spawn lacks the required capability evidence. `structural_spawn_authority_mismatch_count` is the subset where a structural supervisor child is incorrectly represented as requiring or consuming general ad-hoc spawn authority, or where a dynamic spawn is incorrectly hidden under structural authority.

### 13.9 Semantic edit application

`semantic_edit_conflict_count` is the number of semantic edit applications rejected with `result = rejected_conflict` or diagnostics whose failed obligation is `write_set_conflict` or `read_set_invalidated`.

`semantic_edit_delta_mismatch_count` is the number of applications rejected with `result = rejected_delta_mismatch` or diagnostics whose failed obligation is `observed_delta_mismatch`.

`semantic_edit_rebase_count` is the number of application attempts whose plan was explicitly rebased and rehashed before application. A stale plan rejected without rebase does not increment this metric.

`semantic_edit_rejected_conflict_count` and `semantic_edit_rejected_stale_count` are computed from `strata.semantic_edit_application.result` values, failed-obligation diagnostics, or tooling events whose event kinds are `semantic_edit_plan_rejected_conflict` or `semantic_edit_plan_rejected_stale`.

`semantic_edit_regenerated_plan_count` is the number of regenerated plan artifacts or tooling events that explicitly supersede an earlier plan after rejection or rebase.

`semantic_edit_estimated_scope_error_count` is the number of applied or rejected plans whose observed affected symbols, components, authority edges, protocol boundaries, port boundaries, runtime features, or profile requirements exceed the plan's estimated scope under the task's admitted tolerance.

`refactoring_fidelity_by_equivalence_level` is reported as a ratio for each equivalence level present in the task: successful refactoring applications at that level divided by attempted refactoring applications at that level. The denominator includes rejected applications.

### 13.10 Semantic query cost

`semantic_query_wall_time_ms` is the sum of wall-clock query durations for required semantic queries in the iteration or run, measured by the harness or toolchain under the recorded nondeterminism controls. A query response that is truncated due to a resource limit still contributes its elapsed time and increments `semantic_query_truncated_count`.

### 13.11 Runtime resource leak count

`resource_leak_count` is the number of resources that remain live beyond the task-admitted lifetime according to Mantle observations, Strata resource summaries, or an oracle-specific resource ledger. A resource transferred to a child process, runtime driver, or component boundary is not a leak if the receiving owner is recorded and its lifetime is task-admitted.

<a name="harness-v0-3-0-14-publication-rules"></a>
## 14. Publication rules

A published harness result MUST include or make available:

- benchmark suite artifact hash;
- task artifact hash;
- run request artifact hash;
- run result artifact hash;
- metric payload hash;
- oracle result hashes;
- toolchain identity and version;
- runtime feature declaration hash when runtime execution is involved;
- target configuration hash;
- build environment hash or redacted build-environment policy;
- policy input set hash;
- final source or source hash subject to redaction;
- diagnostic catalog hash when diagnostics are involved;
- semantic query request and response hashes when semantic queries are used as evidence;
- semantic diff, semantic edit plan, and semantic edit application hashes when semantic repair or refactoring is used as evidence;
- equivalence witness hashes when equivalence evidence is used;
- schema catalog and schema transition hashes when schema-conformance or schema-migration claims are made;
- runtime message-observation event-stream hashes when `external_message` replay evidence is used;
- enough artifact references to audit the claimed metrics.

A published result MUST NOT hide failed iterations when reporting iteration counts. A result MAY redact source, prompts, environment, reviewer identity, or runtime event details only under a recorded redaction policy.

<a name="harness-v0-3-0-15-security-considerations"></a>
## 15. Security considerations

Evaluation harnesses are themselves attack surfaces. A harness implementation SHOULD assume that submitted source, archives, artifacts, diagnostics, event streams, and baseline outputs may be malicious.

A harness implementation SHOULD:

- sandbox builds and runtime scenarios;
- isolate filesystem, network, environment, arguments, stdio, clock, and randomness inputs;
- avoid ambient credentials;
- validate all Strata and Mantle artifact schemas before using them as evidence;
- treat runtime event streams as untrusted until validated;
- preserve payload-hash versus signed-object-hash distinctions;
- reject truncated query responses when proving absence;
- avoid executing foreign code except under an explicit FFI/sandbox policy;
- preserve redaction boundaries;
- retain raw evidence long enough for audit when publication claims reproducibility.

A harness result is not a security certification. It is evidence for the specific declared tasks, policies, and execution boundary.

<a name="harness-v0-3-0-16-references-and-non-normative-influences"></a>
## 16. References and non-normative influences

The harness draws non-normative influence from:

- Strata semantic artifacts and conformance-corpus structure;
- Mantle feature declarations, observability, and conformance-corpus structure;
- reproducible-build evaluation practice;
- supply-chain provenance and attestation practice;
- model-evaluation benchmark practice;
- property-based testing;
- distributed-systems failure-injection testing;
- security review checklists for capability, protocol, archive, unsafe, and cryptographic boundaries.

---
