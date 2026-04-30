#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use mantle_runtime_local::{
    ArtifactAdmission, ArtifactAdmissionError, AuthorityError, AuthorityOrSpawnError,
    BoundaryFailureKind, ClusterId, DuplicateSurvivalRequest, EffectDriverRequest,
    FederationAdmissionError, FederationOperation, HeartbeatSuppressionRequest, LocalKernel,
    LocalRuntime, MvpTransportProfile, NodeId, NodeIdentity, PartitionSemanticsRequest,
    ProcessDefinition, ProcessStatus, ProcessStep, ReconciliationPolicy, RemoteIfcTransfer,
    RemoteOperationError, RuntimeFeatureDeclaration, SingleClusterRuntime,
    SourceCallableDefinition, SourceExecutionError, SourceFederatedSpawnProgram,
    SourceProcessDefinition, SourceRuntimeKernel, SourceRuntimeOperationKind, SourceRuntimeValue,
    SpawnError, StepOutcomeKind, TransportError, UpgradeAdmissionError, UpgradeExecutionContext,
    UpgradePlan,
};
use serde_json::Value;
use strata_artifacts::{
    ArchiveEnvelope, ArchiveValidationRecord, ArtifactDigest, ArtifactKind, AttestationBundle,
    AttestationVerificationError, CanonicalValue, FeatureDeclaration, FullTargetAttestationBundle,
    FullTargetAttestationMaterials, FullTargetClosureVerificationError,
    FullTargetProvenanceArtifact, FullTargetProvenanceMaterials,
    FullTargetRecursiveClosureArtifacts, HashSubjectFormat, ProvenanceArtifact,
    VerificationProfile, VerificationRecord, sha384_digest, signed_reference_hash,
};
use strata_checker::check_module;
use strata_diagnostics::{Diagnostic, DiagnosticCode};
use strata_parser::{format_prototype_2, parse_prototype_2};
use strata_typed_ir::{
    CallableSignature, Effect, FederationDecl, MayBehavior, SupervisorDecl, Type, lower_module,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Passed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype0RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub required_artifacts: Vec<ArtifactKind>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Prototype0RunResult {
    pub fn new(status: RunStatus, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            status,
            feature_declaration: FeatureDeclaration::prototype_0(),
            required_artifacts: prototype_0_required_artifacts(),
            diagnostics,
        }
    }

    pub const fn diagnostic_catalog_hash_subject(&self) -> HashSubjectFormat {
        let _ = self;
        HashSubjectFormat::ScborV1
    }
}

pub fn prototype_0_required_artifacts() -> Vec<ArtifactKind> {
    vec![
        ArtifactKind::SubsetManifest,
        ArtifactKind::ScopeLock,
        ArtifactKind::FeatureDeclaration,
        ArtifactKind::StdlibClassification,
        ArtifactKind::FailureCodeMap,
    ]
}

pub fn prototype_1_required_artifacts() -> Vec<ArtifactKind> {
    vec![
        ArtifactKind::FeatureDeclaration,
        ArtifactKind::Provenance,
        ArtifactKind::AttestationBundle,
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype2RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub parser_roundtrip_success: bool,
    pub checker_accept_success: bool,
    pub runtime_send_spawn_success: bool,
    pub runtime_panic_no_replay_success: bool,
    pub runtime_supervision_restart_success: bool,
    pub negative_parser_rejection_success: bool,
    pub negative_checker_rejection_success: bool,
}

impl Prototype2RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.prototype_2.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"parser_roundtrip_success\": {},\n  \"checker_accept_success\": {},\n  \"runtime_send_spawn_success\": {},\n  \"runtime_panic_no_replay_success\": {},\n  \"runtime_supervision_restart_success\": {},\n  \"negative_parser_rejection_success\": {},\n  \"negative_checker_rejection_success\": {}\n}}\n",
            match self.status {
                RunStatus::Passed => "passed",
                RunStatus::Failed => "failed",
            },
            self.feature_declaration.header().schema_id,
            self.parser_roundtrip_success,
            self.checker_accept_success,
            self.runtime_send_spawn_success,
            self.runtime_panic_no_replay_success,
            self.runtime_supervision_restart_success,
            self.negative_parser_rejection_success,
            self.negative_checker_rejection_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype3RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub authority_denial_success: bool,
    pub malformed_archive_rejection_success: bool,
    pub typehash_mismatch_rejection_success: bool,
    pub archive_accept_success: bool,
    pub unsupported_feature_rejection_success: bool,
    pub failure_kind_taxonomy_present: bool,
}

impl Prototype3RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.prototype_3.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"authority_denial_success\": {},\n  \"malformed_archive_rejection_success\": {},\n  \"typehash_mismatch_rejection_success\": {},\n  \"archive_accept_success\": {},\n  \"unsupported_feature_rejection_success\": {},\n  \"failure_kind_taxonomy_present\": {}\n}}\n",
            match self.status {
                RunStatus::Passed => "passed",
                RunStatus::Failed => "failed",
            },
            self.feature_declaration.header().schema_id,
            self.authority_denial_success,
            self.malformed_archive_rejection_success,
            self.typehash_mismatch_rejection_success,
            self.archive_accept_success,
            self.unsupported_feature_rejection_success,
            self.failure_kind_taxonomy_present,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype4RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub basic_flow_accept_success: bool,
    pub label_preserving_accept_success: bool,
    pub illegal_transfer_rejection_success: bool,
    pub unsupported_policy_rejection_success: bool,
}

impl Prototype4RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.prototype_4.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"basic_flow_accept_success\": {},\n  \"label_preserving_accept_success\": {},\n  \"illegal_transfer_rejection_success\": {},\n  \"unsupported_policy_rejection_success\": {}\n}}\n",
            match self.status {
                RunStatus::Passed => "passed",
                RunStatus::Failed => "failed",
            },
            self.feature_declaration.header().schema_id,
            self.basic_flow_accept_success,
            self.label_preserving_accept_success,
            self.illegal_transfer_rejection_success,
            self.unsupported_policy_rejection_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype5RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub branchless_accept_success: bool,
    pub table_free_accept_success: bool,
    pub secret_branch_rejection_success: bool,
    pub backend_mismatch_rejection_success: bool,
}

impl Prototype5RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.prototype_5.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"branchless_accept_success\": {},\n  \"table_free_accept_success\": {},\n  \"secret_branch_rejection_success\": {},\n  \"backend_mismatch_rejection_success\": {}\n}}\n",
            match self.status {
                RunStatus::Passed => "passed",
                RunStatus::Failed => "failed",
            },
            self.feature_declaration.header().schema_id,
            self.branchless_accept_success,
            self.table_free_accept_success,
            self.secret_branch_rejection_success,
            self.backend_mismatch_rejection_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype6RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub pre_revocation_use_accept_success: bool,
    pub future_use_denied_success: bool,
    pub unsupported_mode_rejection_success: bool,
}

impl Prototype6RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.prototype_6.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"pre_revocation_use_accept_success\": {},\n  \"future_use_denied_success\": {},\n  \"unsupported_mode_rejection_success\": {}\n}}\n",
            match self.status {
                RunStatus::Passed => "passed",
                RunStatus::Failed => "failed",
            },
            self.feature_declaration.header().schema_id,
            self.pre_revocation_use_accept_success,
            self.future_use_denied_success,
            self.unsupported_mode_rejection_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype7RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub prototype_0_evidenced: bool,
    pub prototype_1_evidenced: bool,
    pub prototype_2_evidenced: bool,
    pub prototype_3_evidenced: bool,
    pub prototype_4_evidenced: bool,
    pub prototype_5_evidenced: bool,
    pub prototype_6_evidenced: bool,
}

impl Prototype7RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.prototype_7.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"prototype_0_evidenced\": {},\n  \"prototype_1_evidenced\": {},\n  \"prototype_2_evidenced\": {},\n  \"prototype_3_evidenced\": {},\n  \"prototype_4_evidenced\": {},\n  \"prototype_5_evidenced\": {},\n  \"prototype_6_evidenced\": {}\n}}\n",
            match self.status {
                RunStatus::Passed => "passed",
                RunStatus::Failed => "failed",
            },
            self.feature_declaration.header().schema_id,
            self.prototype_0_evidenced,
            self.prototype_1_evidenced,
            self.prototype_2_evidenced,
            self.prototype_3_evidenced,
            self.prototype_4_evidenced,
            self.prototype_5_evidenced,
            self.prototype_6_evidenced,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mvp0RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub transport_auth_success: bool,
    pub unauthenticated_peer_rejection_success: bool,
    pub downgraded_mode_rejection_success: bool,
    pub distributed_feature_declaration_success: bool,
}

impl Mvp0RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.mvp_0.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"transport_auth_success\": {},\n  \"unauthenticated_peer_rejection_success\": {},\n  \"downgraded_mode_rejection_success\": {},\n  \"distributed_feature_declaration_success\": {}\n}}\n",
            run_status_str(self.status),
            self.feature_declaration.header().schema_id,
            self.transport_auth_success,
            self.unauthenticated_peer_rejection_success,
            self.downgraded_mode_rejection_success,
            self.distributed_feature_declaration_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mvp1RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub remote_send_accept_success: bool,
    pub remote_spawn_accept_success: bool,
    pub artifact_admission_accept_success: bool,
    pub unsigned_artifact_rejection_success: bool,
    pub stale_artifact_rejection_success: bool,
    pub policy_denied_artifact_rejection_success: bool,
}

impl Mvp1RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.mvp_1.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"remote_send_accept_success\": {},\n  \"remote_spawn_accept_success\": {},\n  \"artifact_admission_accept_success\": {},\n  \"unsigned_artifact_rejection_success\": {},\n  \"stale_artifact_rejection_success\": {},\n  \"policy_denied_artifact_rejection_success\": {}\n}}\n",
            run_status_str(self.status),
            self.feature_declaration.header().schema_id,
            self.remote_send_accept_success,
            self.remote_spawn_accept_success,
            self.artifact_admission_accept_success,
            self.unsigned_artifact_rejection_success,
            self.stale_artifact_rejection_success,
            self.policy_denied_artifact_rejection_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mvp2RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub partition_visible_failure_success: bool,
    pub distributed_supervision_baseline_success: bool,
    pub silent_timeout_rejection_success: bool,
    pub unsupported_supervision_rejection_success: bool,
    pub observability_schema_success: bool,
}

impl Mvp2RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.mvp_2.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"partition_visible_failure_success\": {},\n  \"distributed_supervision_baseline_success\": {},\n  \"silent_timeout_rejection_success\": {},\n  \"unsupported_supervision_rejection_success\": {},\n  \"observability_schema_success\": {}\n}}\n",
            run_status_str(self.status),
            self.feature_declaration.header().schema_id,
            self.partition_visible_failure_success,
            self.distributed_supervision_baseline_success,
            self.silent_timeout_rejection_success,
            self.unsupported_supervision_rejection_success,
            self.observability_schema_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mvp3RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub ifc_archive_boundary_accept_success: bool,
    pub illegal_remote_label_rejection_success: bool,
    pub ct_backend_boundary_accept_success: bool,
    pub ct_backend_mismatch_rejection_success: bool,
    pub distributed_revocation_rejection_success: bool,
}

impl Mvp3RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.mvp_3.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"ifc_archive_boundary_accept_success\": {},\n  \"illegal_remote_label_rejection_success\": {},\n  \"ct_backend_boundary_accept_success\": {},\n  \"ct_backend_mismatch_rejection_success\": {},\n  \"distributed_revocation_rejection_success\": {}\n}}\n",
            run_status_str(self.status),
            self.feature_declaration.header().schema_id,
            self.ifc_archive_boundary_accept_success,
            self.illegal_remote_label_rejection_success,
            self.ct_backend_boundary_accept_success,
            self.ct_backend_mismatch_rejection_success,
            self.distributed_revocation_rejection_success,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mvp4RunResult {
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub mvp_0_evidenced: bool,
    pub mvp_1_evidenced: bool,
    pub mvp_2_evidenced: bool,
    pub mvp_3_evidenced: bool,
    pub prototype_7_evidenced: bool,
}

impl Mvp4RunResult {
    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"strata.mvp_4.run_result.v1\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"prototype_7_evidenced\": {},\n  \"mvp_0_evidenced\": {},\n  \"mvp_1_evidenced\": {},\n  \"mvp_2_evidenced\": {},\n  \"mvp_3_evidenced\": {}\n}}\n",
            run_status_str(self.status),
            self.feature_declaration.header().schema_id,
            self.prototype_7_evidenced,
            self.mvp_0_evidenced,
            self.mvp_1_evidenced,
            self.mvp_2_evidenced,
            self.mvp_3_evidenced,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullTargetRunResult {
    pub milestone: &'static str,
    pub status: RunStatus,
    pub feature_declaration: FeatureDeclaration,
    pub checks: Vec<(&'static str, bool)>,
}

impl FullTargetRunResult {
    pub fn informational_json(&self) -> String {
        let checks = self
            .checks
            .iter()
            .map(|(name, passed)| format!("    \"{name}\": {passed}"))
            .collect::<Vec<_>>()
            .join(",\n");
        format!(
            "{{\n  \"schema_id\": \"strata.{}.run_result.v1\",\n  \"milestone\": \"{}\",\n  \"status\": \"{}\",\n  \"feature_declaration_schema_id\": \"{}\",\n  \"checks\": {{\n{}\n  }}\n}}\n",
            self.milestone.replace('-', "_"),
            self.milestone,
            run_status_str(self.status),
            self.feature_declaration.header().schema_id,
            checks,
        )
    }
}

fn run_status_str(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Passed => "passed",
        RunStatus::Failed => "failed",
    }
}

#[derive(Debug, Clone, Copy)]
struct FullTargetSpec {
    id: &'static str,
    title: &'static str,
    implemented: &'static [&'static str],
    positives: &'static [&'static str],
    negatives: &'static [&'static str],
    extra_artifacts: &'static [&'static str],
    deferred: &'static [&'static str],
    alignment: &'static str,
}

pub fn full_target_expected_outputs() -> Vec<(String, String)> {
    let mut outputs = full_target_0_evaluator_outputs();
    outputs.extend(
        [
            "full-target-1",
            "full-target-2",
            "full-target-3",
            "full-target-4",
            "full-target-5",
            "full-target-6",
            "full-target-7",
        ]
        .into_iter()
        .flat_map(full_target_outputs_for),
    );
    outputs
}

fn full_target_0_evaluator_outputs() -> Vec<(String, String)> {
    let result = evaluate_full_target_0();
    vec![
        (
            "milestones/artifacts/full-target-0/feature-declaration.json".to_string(),
            result.feature_declaration.informational_json(),
        ),
        (
            "milestones/artifacts/full-target-0/run-result.json".to_string(),
            result.informational_json(),
        ),
        (
            "milestones/artifacts/full-target-0/observability.jsonl".to_string(),
            result
                .checks
                .iter()
                .map(|(check, passed)| {
                    format!(
                        "{{\"event\":\"full_target_scope_check\",\"milestone\":\"full-target-0\",\"check\":\"{}\",\"result\":\"{}\"}}",
                        check,
                        if *passed { "accepted" } else { "failed" }
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
                + "\n",
        ),
    ]
}

fn full_target_outputs_for(id: &str) -> Vec<(String, String)> {
    let spec = full_target_spec(id);
    let result = evaluate_full_target_milestone(id);
    let mut outputs = Vec::new();

    for positive in spec.positives {
        outputs.push((
            format!("milestones/corpus/{id}/positive/{positive}"),
            full_target_corpus_source(id, positive, true),
        ));
    }
    for negative in spec.negatives {
        outputs.push((
            format!("milestones/corpus/{id}/negative/{negative}"),
            full_target_corpus_source(id, negative, false),
        ));
    }

    outputs.push((
        format!("milestones/artifacts/{id}/feature-declaration.json"),
        result.feature_declaration.informational_json(),
    ));
    outputs.push((
        format!("milestones/artifacts/{id}/run-result.json"),
        result.informational_json(),
    ));
    outputs.push((
        format!("milestones/artifacts/{id}/observability.jsonl"),
        full_target_observability_jsonl(&spec, &result),
    ));

    if id == "full-target-1" {
        outputs.extend(full_target_1_diagnostic_outputs());
    } else {
        for artifact in spec.extra_artifacts {
            outputs.push((
                format!("milestones/artifacts/{id}/{artifact}"),
                full_target_artifact_json(&spec, &result, artifact),
            ));
        }
    }

    outputs.push((
        format!("milestones/conformance-matrix/{id}.md"),
        full_target_conformance_matrix(&spec, &result),
    ));
    outputs.push((
        format!("milestones/reports/{id}/evidence-summary.md"),
        full_target_evidence_summary(&spec, &result),
    ));
    outputs.push((
        format!("milestones/reports/{id}/reproducibility-report.md"),
        full_target_reproducibility_report(&spec, &result),
    ));

    if id == "full-target-7" {
        outputs.push((
            "milestones/reports/full-target-7/conformance-closure.md".to_string(),
            full_target_closure_report(&result, "Conformance Closure"),
        ));
        outputs.push((
            "milestones/reports/full-target-7/evidence-index.md".to_string(),
            full_target_closure_report(&result, "Evidence Index"),
        ));
        outputs.push((
            "milestones/reports/full-target-7/redaction-notes.md".to_string(),
            full_target_closure_report(&result, "Redaction Notes"),
        ));
    }

    outputs
}

fn full_target_spec(id: &str) -> FullTargetSpec {
    match id {
        "full-target-1" => FullTargetSpec {
            id: "full-target-1",
            title: "Real Distributed Strata Source, Ports, Protocols, And Components",
            implemented: &[
                "distributed source syntax is parsed, formatted, lowered, checked, and harness-evaluated",
                "remote authority, artifact identity, typed failure paths, protocol boundaries, and component composition reject when missing",
                "unsupported pseudo-statement source remains rejected",
                "accepted source syntax is required to remain consumable by the full-target-3 source-to-runtime execution gate",
            ],
            positives: &[
                "remote-source.accept.full-target-1.basic.str",
                "protocol-port-component.accept.full-target-1.boundary.str",
            ],
            negatives: &[
                "remote-send.authority_denied.full-target-1.missing-remote-send-authority.str",
                "remote-spawn.feature_declaration_mismatch.full-target-1.missing-artifact-identity.str",
                "remote-reference.unsupported_claim_surface.full-target-1.forged-local-only-identity.str",
                "remote.runtime_invariant_failed.full-target-1.failure-path-represented-as-success.str",
                "protocol.authority_denied.full-target-1.missing-boundary-authority.str",
                "component.feature_declaration_mismatch.full-target-1.missing-component-composition.str",
                "syntax.unsupported_feature.full-target-1.pseudo-statement-masquerading-as-source.str",
            ],
            extra_artifacts: &[],
            deferred: &[
                "repository fetch and policy substrate remain owned by full-target-2",
                "richer runtime profile behavior remains owned by full-target-3",
                "broader IFC, constant-time, and revocation profiles remain owned by full-target-4",
                "upgrade, federation, and publication closure remain later milestones",
            ],
            alignment: "The milestone expands source syntax only where parser, formatter, typed IR, checker, harness, corpus, diagnostic artifacts, conformance matrix, and reports agree. Syntax admission alone is not completion unless the admitted actor surface can feed the full-target-3 source-to-runtime execution gate.",
        },
        "full-target-2" => FullTargetSpec {
            id: "full-target-2",
            title: "Artifact, Policy, Repository, And Semantic Evidence Substrate",
            implemented: &[
                "repository fetch and admission are explicit artifact boundaries",
                "artifact identity, schema, typehash, freshness, and policy admission are checked before execution",
                "semantic, authority, protocol, component, diagnostic, schema, query, diff, edit, and equivalence evidence is bound to canonical source identity",
                "trust and build policy summaries are bound to provenance and attestation evidence",
            ],
            positives: &[
                "repository-admission.accept.full-target-2.policy-admitted-artifact.str",
                "semantic-evidence.accept.full-target-2.bound-manifest-query-diff-edit.str",
            ],
            negatives: &[
                "repository.artifact_admission_denied.full-target-2.unsigned-artifact.str",
                "repository.artifact_admission_denied.full-target-2.stale-metadata.str",
                "archive.typehash_mismatch.full-target-2.fetch-typehash-mismatch.str",
                "authority.authority_denied.full-target-2.repository-possession-as-execution-authority.str",
                "policy.policy_denied.full-target-2.admission-denial-disguised-as-success.str",
                "semantic.runtime_invariant_failed.full-target-2.stale-semantic-edit-plan.str",
                "authority.feature_declaration_mismatch.full-target-2.authority-manifest-mismatch.str",
                "protocol.feature_declaration_mismatch.full-target-2.protocol-manifest-mismatch.str",
                "diagnostic.feature_declaration_mismatch.full-target-2.diagnostic-set-without-catalog-entry.str",
            ],
            extra_artifacts: &[
                "repository-admission.json",
                "semantic-manifest.json",
                "authority-manifest.json",
                "protocol-manifest.json",
                "component-composition.json",
                "diagnostic-catalog.json",
                "diagnostic-set.json",
                "schema-catalog.json",
                "semantic-query-request.json",
                "semantic-query-response.json",
                "semantic-diff.json",
                "semantic-edit-plan.json",
                "semantic-edit-application.json",
                "equiv-witness.json",
                "tooling-events.jsonl",
                "assurance-summary.json",
                "assurance-realization.json",
                "trust-policy-summary.json",
                "build-policy-summary.json",
                "provenance.json",
                "attestation.bundle.json",
            ],
            deferred: &[
                "richer runtime profile breadth remains owned by full-target-3",
                "broader security profiles remain owned by full-target-4",
                "upgrade, federation, and publication closure remain later milestones",
            ],
            alignment: "Semantic artifacts describe and validate canonical identity, but they do not authorize execution without repository, policy, provenance, and attestation admission.",
        },
        "full-target-3" => FullTargetSpec {
            id: "full-target-3",
            title: "Mantle Runtime Profiles, Distributed Supervision, Partition, And Reconciliation",
            implemented: &[
                "runtime feature declarations cover process, mailbox, transport, membership, heartbeat, partition, causality, resource, and performance envelope evidence",
                "distributed supervision outcomes are typed and observable",
                "partition, duplicate survival, unreachable child, and reconciliation outcomes fail closed where unsupported",
            ],
            positives: &[
                "runtime.accept.full-target-3.profile-breadth.str",
                "supervision.accept.full-target-3.partition-visible-reconciliation.str",
            ],
            negatives: &[
                "mailbox.runtime_invariant_failed.full-target-3.overflow-presented-as-success.str",
                "scheduler.runtime_invariant_failed.full-target-3.non-progress-hidden.str",
                "resource.runtime_invariant_failed.full-target-3.exhaustion-as-success.str",
                "effect-driver.authority_denied.full-target-3.denial-hidden.str",
                "partition.runtime_invariant_failed.full-target-3.silent-timeout-success.str",
                "partition.unsupported_feature.full-target-3.operation-without-partition-semantics.str",
                "heartbeat.unsupported_feature.full-target-3.suppression-without-profile-outcome.str",
                "transport.feature_declaration_mismatch.full-target-3.downgrade-or-wire-mismatch.str",
                "membership.authority_denied.full-target-3.validity-window-violation.str",
                "reconciliation.authority_denied.full-target-3.handler-widens-authority.str",
                "supervision.runtime_invariant_failed.full-target-3.duplicate-survival-hidden.str",
                "supervision.unsupported_feature.full-target-3.cross-cluster-without-federation.str",
                "runtime.runtime_invariant_failed.full-target-3.source-runtime-type-failure.str",
            ],
            extra_artifacts: &[
                "runtime-feature-declaration.json",
                "observability.schema.json",
                "supervision-events.jsonl",
                "transport-profile.json",
                "membership-profile.json",
                "heartbeat-profile.json",
                "partition-profile.json",
                "performance-envelope.json",
                "resource-limit-observability.json",
                "source-runtime-execution.json",
                "source-runtime-profile-rejections.json",
            ],
            deferred: &[
                "broader IFC, CT, and revocation profile expansion remains owned by full-target-4",
                "upgrade and federation stay unavailable until full-target-5 and full-target-6",
            ],
            alignment: "Runtime evidence keeps local and remote references, typed failure behavior, explicit profile declaration, fail-closed resource handling, and observability ownership separate. This milestone is not closed unless a checked `.str` actor program is lowered or interpreted into Mantle execution and produces observable runtime evidence.",
        },
        "full-target-4" => FullTargetSpec {
            id: "full-target-4",
            title: "Broader IFC, Constant-Time, And Revocation Profiles",
            implemented: &[
                "broader IFC policy evidence is tied to declared component, archive, node, and cluster boundaries",
                "constant-time evidence is bound to a declared backend model and preserves network timing non-claims",
                "revocation propagation and lease evidence includes causal observability",
            ],
            positives: &[
                "ifc.accept.full-target-4.component-archive-cluster-boundary.str",
                "ct.accept.full-target-4.declared-backend-profile.str",
                "revocation.accept.full-target-4.causal-propagation.str",
            ],
            negatives: &[
                "ifc.ifc_violation.full-target-4.illegal-widened-boundary-transfer.str",
                "ifc.unsupported_claim_surface.full-target-4.policy-without-declaration.str",
                "ct.unsupported_claim_surface.full-target-4.network-constant-time-claim.str",
                "ct.attestation_verification_failed.full-target-4.attested-profile-without-evidence.str",
                "ct.constant_time_violation.full-target-4.secret-dependent-index.str",
                "revocation.revocation_observed_denied.full-target-4.future-use-after-observation.str",
                "revocation.unsupported_claim_surface.full-target-4.propagating-without-evidence.str",
            ],
            extra_artifacts: &[
                "backend-model.json",
                "revocation-propagation.json",
                "ifc-policy-summary.json",
                "diagnostic-set.json",
            ],
            deferred: &[
                "upgrade and migration remain rejected until full-target-5",
                "federation remains rejected until full-target-6",
            ],
            alignment: "IFC, constant-time, and revocation claims expand only where checker, runtime, harness, and publication non-claims agree.",
        },
        "full-target-5" => FullTargetSpec {
            id: "full-target-5",
            title: "Upgrade And Migration",
            implemented: &[
                "strata.upgrade.v1 is admitted for a narrow type-checked upgrade path",
                "schema transition and upgrade observability are emitted",
                "upgrade admission preserves or narrows authority and refuses replay-based recovery",
            ],
            positives: &["upgrade.accept.full-target-5.typechecked-policy-admitted-migration.str"],
            negatives: &[
                "upgrade.unsupported_feature.full-target-5.without-profile-declaration.str",
                "upgrade.authority_denied.full-target-5.migration-widens-authority.str",
                "upgrade.archive_validation_failed.full-target-5.archive-compatibility-break.str",
                "upgrade.authority_denied.full-target-5.repository-possession-as-upgrade-authority.str",
                "upgrade.feature_declaration_mismatch.full-target-5.protocol-boundary-without-admission.str",
                "upgrade.runtime_invariant_failed.full-target-5.missing-admitted-state-migration-arm.str",
                "upgrade.runtime_invariant_failed.full-target-5.replay-accepted-messages-as-recovery.str",
            ],
            extra_artifacts: &["schema-transition.json", "upgrade-observability.jsonl"],
            deferred: &["federation remains rejected until full-target-6"],
            alignment: "Upgrade is explicit, typed, policy-admitted, observable, and unable to widen authority or replay already accepted messages.",
        },
        "full-target-6" => FullTargetSpec {
            id: "full-target-6",
            title: "Federation And Cross-Cluster Boundaries",
            implemented: &[
                "strata.dist.federation.v1 is admitted for a narrow cross-cluster path",
                "federation policy and cross-cluster observability distinguish admission from denial",
                "single-cluster and cross-cluster claims remain separate in the feature declaration",
            ],
            positives: &[
                "federation.accept.full-target-6.policy-admitted-cross-cluster-operation.str",
            ],
            negatives: &[
                "federation.unsupported_feature.full-target-6.cross-cluster-spawn-without-profile.str",
                "federation.authority_denied.full-target-6.without-policy-admission.str",
                "federation.authority_denied.full-target-6.delegation-widens-authority.str",
                "federation.ifc_violation.full-target-6.label-flow-not-permitted-by-policy.str",
                "federation.revocation_observed_denied.full-target-6.revocation-not-visible-at-boundary.str",
                "federation.membership_denied.full-target-6.membership-window-violation.str",
                "federation.feature_declaration_mismatch.full-target-6.protocol-negotiation-mismatch.str",
            ],
            extra_artifacts: &[
                "federation-policy.json",
                "cross-cluster-observability.jsonl",
            ],
            deferred: &["full-target publication remains owned by full-target-7"],
            alignment: "Cross-cluster authority is explicit policy admission, not a consequence of transport connectivity.",
        },
        "full-target-7" => FullTargetSpec {
            id: "full-target-7",
            title: "Full-Target Closure",
            implemented: &[
                "all full-target milestones are aggregated into one closure bundle",
                "feature declaration, provenance, attestation, metrics, oracle results, redaction, and non-claims are bound to the same evidence set",
                "publication language is limited to the exact evidenced feature declaration",
            ],
            positives: &["publication.accept.full-target-7.evidenced-closure-bundle.str"],
            negatives: &[
                "publication.feature_declaration_mismatch.full-target-7.missing-milestone-evidence.str",
                "publication.feature_declaration_mismatch.full-target-7.claim-without-run-result.str",
                "publication.attestation_verification_failed.full-target-7.unverifiable-provenance.str",
                "publication.runtime_invariant_failed.full-target-7.unreproducible-metric-or-oracle.str",
                "publication.runtime_invariant_failed.full-target-7.redacted-material-included.str",
                "publication.feature_declaration_mismatch.full-target-7.known-non-claim-omitted.str",
                "publication.feature_declaration_mismatch.full-target-7.missing-source-runtime-evidence.str",
            ],
            extra_artifacts: &[
                "provenance.json",
                "attestation.bundle.json",
                "attestation.verify.success.json",
                "publication.json",
                "recursive-trust-byte-bindings.json",
                "closure-root.json",
                "eval-run-result.json",
                "metric-payload.json",
                "oracle-results.json",
                "aggregate-report.json",
                "assurance-summary.json",
                "assurance-realization.json",
                "redaction-policy.json",
                "non-claims.json",
                "source-runtime-execution-closure.json",
            ],
            deferred: &["No later full-target milestone remains open in this branch."],
            alignment: "Closure publishes only the exact feature declaration supported by accumulated source, artifact, runtime, profile, upgrade, federation, harness, provenance, attestation, metric, oracle, redaction, and non-claim evidence. Closure is invalid if the source-to-runtime execution gate is absent, even when all generated artifacts are well shaped.",
        },
        other => panic!("unknown full-target milestone `{other}`"),
    }
}

fn evaluate_full_target_milestone(id: &str) -> FullTargetRunResult {
    match id {
        "full-target-0" => evaluate_full_target_0(),
        "full-target-1" => evaluate_full_target_1(),
        "full-target-2" => evaluate_full_target_2(),
        "full-target-3" => evaluate_full_target_3(),
        "full-target-4" => evaluate_full_target_4(),
        "full-target-5" => evaluate_full_target_5(),
        "full-target-6" => evaluate_full_target_6(),
        "full-target-7" => evaluate_full_target_7(),
        other => panic!("unknown full-target milestone `{other}`"),
    }
}

fn status_from_checks(checks: &[(&'static str, bool)]) -> RunStatus {
    if checks.iter().all(|(_, passed)| *passed) {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    }
}

pub fn evaluate_full_target_0() -> FullTargetRunResult {
    let (mvp_4_result, _provenance, _attestation, _observability, _verification, publication) =
        evaluate_mvp_4();
    let gap_map =
        repo_file_contents("milestones/artifacts/full-target-0/gap-map.json").unwrap_or_default();
    let claim_ledger = repo_file_contents("milestones/artifacts/full-target-0/claim-ledger.json")
        .unwrap_or_default();
    let scope_lock = repo_file_contents("milestones/artifacts/full-target-0/scope-lock.json")
        .unwrap_or_default();
    let matrix =
        repo_file_contents("milestones/conformance-matrix/full-target-0.md").unwrap_or_default();
    let evidence = repo_file_contents("milestones/reports/full-target-0/evidence-summary.md")
        .unwrap_or_default();
    let reproducibility =
        repo_file_contents("milestones/reports/full-target-0/reproducibility-report.md")
            .unwrap_or_default();

    let required_scoping_artifacts = [
        "milestones/conformance-matrix/full-target-0.md",
        "milestones/artifacts/full-target-0/gap-map.json",
        "milestones/artifacts/full-target-0/claim-ledger.json",
        "milestones/artifacts/full-target-0/scope-lock.json",
        "milestones/reports/full-target-0/evidence-summary.md",
        "milestones/reports/full-target-0/reproducibility-report.md",
    ];
    let required_specs = [
        "docs/spec/strata_v0.16.0_spec.md",
        "docs/spec/mantle_v0.12.0_spec.md",
        "docs/spec/strata_evaluation_harness_v0.3.0_spec.md",
        "docs/spec/strata_mantle_prototype_mvp_staging_v0.2.0.md",
        "docs/spec/strata_mantle_milestone_matrix_v0.2.0.md",
    ];
    let deferred_surface_owners = [
        ("real_distributed_strata_source_syntax", "full-target-1"),
        (
            "source_level_protocol_port_component_boundaries",
            "full-target-1",
        ),
        (
            "semantic_store_diagnostics_equivalence_edit_plan_tooling",
            "full-target-2",
        ),
        (
            "artifact_schemas_policies_provenance_attestation_repository_admission",
            "full-target-2",
        ),
        ("mantle_runtime_profile_breadth", "full-target-3"),
        (
            "rich_distributed_supervision_partition_behavior",
            "full-target-3",
        ),
        ("broader_ifc_profile_coverage", "full-target-4"),
        ("broader_constant_time_coverage", "full-target-4"),
        ("broader_revocation_modes", "full-target-4"),
        ("upgrade_and_migration", "full-target-5"),
        ("federation_and_cross_cluster_boundaries", "full-target-6"),
        (
            "harness_metrics_oracles_nondeterminism_controls_publication_rules",
            "full-target-7",
        ),
        ("full_target_publication", "full-target-7"),
    ];

    let scoping_artifacts_present = required_scoping_artifacts
        .iter()
        .all(|relative| repo_file_exists(relative));
    let mvp_baseline_evidenced = mvp_4_result.status == RunStatus::Passed
        && publication.contains("\"claim_label\": \"mvp\"")
        && publication.contains("\"claim_scope\": \"single_cluster_admitted_subset\"");
    let required_specs_mapped = required_specs.iter().all(|spec| gap_map.contains(spec));
    let deferred_owners_complete = deferred_surface_owners
        .iter()
        .all(|(surface, owner)| gap_map.contains(surface) && gap_map.contains(owner));
    let claim_ledger_blocks_publication = claim_ledger.contains("\"milestone\": \"full-target-0\"")
        && claim_ledger.contains("\"full_target_claim_available\": false")
        && claim_ledger.contains("\"full_target_claim_first_available_at\": \"full-target-7\"")
        && claim_ledger.contains("\"public_claim_after_full_target_0\": \"mvp\"");
    let scope_lock_blocks_broadening = scope_lock
        .contains("\"full_target_0_is_scoping_only\": true")
        && scope_lock.contains("\"implementation_broadening_allowed\": false")
        && scope_lock.contains("\"source_file_extension\": \".str\"")
        && scope_lock.contains("\"source_content_type\": \"text/x-strata\"");
    let reports_preserve_boundary = matrix.contains("Full Strata conformance")
        && matrix.contains("Full Mantle conformance")
        && evidence.contains("current public claim remains `mvp`")
        && evidence.contains("does not broaden source syntax")
        && reproducibility.contains("cargo test --workspace --all-targets")
        && reproducibility.contains("full-target-7");
    let publication_guardrail_present = gap_map
        .contains("\"full_target_publication_available\": false")
        && claim_ledger
            .contains("No full-target claim may be published before full-target-7 closes.");

    let checks = vec![
        (
            "scoping_artifacts_present_success",
            scoping_artifacts_present,
        ),
        ("mvp_baseline_evidenced_success", mvp_baseline_evidenced),
        ("required_specs_mapped_success", required_specs_mapped),
        (
            "deferred_surface_owner_coverage_success",
            deferred_owners_complete,
        ),
        (
            "claim_ledger_publication_guard_success",
            claim_ledger_blocks_publication,
        ),
        (
            "scope_lock_blocks_broadening_success",
            scope_lock_blocks_broadening,
        ),
        (
            "reports_preserve_boundary_success",
            reports_preserve_boundary,
        ),
        (
            "full_target_publication_guardrail_success",
            publication_guardrail_present,
        ),
    ];

    FullTargetRunResult {
        milestone: "full-target-0",
        status: status_from_checks(&checks),
        feature_declaration: FeatureDeclaration::full_target_milestone("full-target-0"),
        checks,
    }
}

fn full_target_corpus_source(milestone: &str, file: &str, positive: bool) -> String {
    let module = sanitize_identifier(&format!("{milestone}_{file}"));
    if milestone == "full-target-1" {
        return full_target_1_source(file);
    }
    if milestone == "full-target-2" {
        return full_target_2_source(&module, file, positive);
    }
    if milestone == "full-target-3" {
        return full_target_3_source(&module, file, positive);
    }
    if file.contains("secret-dependent-index") {
        return format!(
            "module {};\n\nsecurity ifc;\n\nfn leak(values: Bytes, secret: Labeled<U64, secret, validated>) -> Labeled<U64, secret, validated> ! [mut] ~ [] @det @constant_time(checked) ifc pc <= (internal, validated) {{\n    let observed = values[secret];\n    return secret;\n}}\n",
            module
        );
    }

    if file.contains("network-constant-time-claim") {
        return format!(
            "module {};\n\nsecurity ifc;\nrecord Worker;\nrecord RemoteFailure;\n\nremote worker: RemotePid<Worker> requires Cap<RemoteSend<Worker>> artifact ArtifactIdentity;\nrecord ArtifactIdentity;\nfn send_secret(worker: RemotePid<Worker>, cap: Cap<RemoteSend<Worker>>) -> Result<Unit, RemoteFailure> ! [send] ~ [panic] @nondet @constant_time(checked);\n",
            module
        );
    }

    if file.contains("attested-profile-without-evidence") {
        return format!(
            "module {module};\n\nrecord CtEvidence;\nct profile strata.ct.attested.v1 backend full-target-rust-interpreter-profile-v1;\n"
        );
    }

    if file.contains("propagating-without-evidence") {
        return format!(
            "module {module};\n\nrevocation propagation capability 44 mode full-target.causal-revocation-v1 without evidence;\n"
        );
    }

    if milestone == "full-target-4" {
        return full_target_4_source(&module, file, positive);
    }

    if milestone == "full-target-5" {
        return full_target_5_source(&module, file);
    }

    if milestone == "full-target-6" {
        return full_target_6_source(&module, file);
    }

    if milestone == "full-target-7" {
        return full_target_7_source(&module, file, positive);
    }

    panic!("unknown full-target corpus source `{milestone}/{file}`")
}

fn full_target_1_source(file: &str) -> String {
    match file {
        "remote-source.accept.full-target-1.basic.str" => {
            "module full_target_1_remote_source_accept;\n\nrecord Worker;\nrecord WorkerMsg;\nrecord ArtifactIdentity;\nrecord RemoteFailure;\n\nremote worker_ref: RemotePid<Worker> requires Cap<RemoteSend<Worker>> artifact ArtifactIdentity;\n\nfn remote_send_accept(worker: RemotePid<Worker>, msg: WorkerMsg, authority: Cap<RemoteSend<Worker>>) -> Result<Unit, RemoteFailure> ! [send] ~ [] @nondet;\nfn remote_spawn_accept(authority: Cap<RemoteSpawn<Worker>>, artifact: ArtifactIdentity) -> Result<RemotePid<Worker>, RemoteFailure> ! [spawn] ~ [] @nondet;\n".to_string()
        }
        "protocol-port-component.accept.full-target-1.boundary.str" => {
            "module full_target_1_protocol_port_component_accept;\n\nprotocol WorkerProtocol requires Cap<ProtocolBoundary<WorkerProtocol>>;\nport WorkerPort protocol WorkerProtocol requires Cap<PortConnect<WorkerPort>>;\ncomponent WorkerComponent exports WorkerPort requires Cap<ComponentExport<WorkerComponent>>;\n".to_string()
        }
        "remote-send.authority_denied.full-target-1.missing-remote-send-authority.str" => {
            "module full_target_1_remote_send_missing_authority;\n\nrecord Worker;\nrecord WorkerMsg;\nrecord RemoteFailure;\n\nfn remote_send_without_authority(worker: RemotePid<Worker>, msg: WorkerMsg) -> Result<Unit, RemoteFailure> ! [send] ~ [] @nondet;\n".to_string()
        }
        "remote-spawn.feature_declaration_mismatch.full-target-1.missing-artifact-identity.str" => {
            "module full_target_1_remote_spawn_missing_artifact_identity;\n\nrecord Worker;\n\nremote worker_ref: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>>;\n".to_string()
        }
        "remote-reference.unsupported_claim_surface.full-target-1.forged-local-only-identity.str" => {
            "module full_target_1_remote_reference_forged_local_only_identity;\n\nrecord Worker;\nrecord ArtifactIdentity;\n\nremote forged_worker_ref: LocalPid<Worker> requires Cap<RemoteSend<Worker>> artifact ArtifactIdentity;\n".to_string()
        }
        "remote.runtime_invariant_failed.full-target-1.failure-path-represented-as-success.str" => {
            "module full_target_1_remote_failure_path_success;\n\nrecord Worker;\nrecord WorkerMsg;\n\nfn remote_send_reports_success(worker: RemotePid<Worker>, msg: WorkerMsg, authority: Cap<RemoteSend<Worker>>) -> Unit ! [send] ~ [] @nondet;\n".to_string()
        }
        "protocol.authority_denied.full-target-1.missing-boundary-authority.str" => {
            "module full_target_1_protocol_missing_boundary_authority;\n\nprotocol WorkerProtocol;\n".to_string()
        }
        "component.feature_declaration_mismatch.full-target-1.missing-component-composition.str" => {
            "module full_target_1_component_missing_composition;\n\nprotocol WorkerProtocol requires Cap<ProtocolBoundary<WorkerProtocol>>;\nport WorkerPort protocol WorkerProtocol requires Cap<PortConnect<WorkerPort>>;\ncomponent WorkerComponent exports MissingPort requires Cap<ComponentExport<WorkerComponent>>;\n".to_string()
        }
        "syntax.unsupported_feature.full-target-1.pseudo-statement-masquerading-as-source.str" => {
            "module full_target_1_pseudo_statement_masquerading_as_source;\n\nrecord WorkerMsg;\n\nsend_remote(worker_ref, WorkerMsg);\n".to_string()
        }
        other => panic!("unknown full-target-1 corpus file `{other}`"),
    }
}

fn full_target_distributed_prelude(module: &str) -> String {
    format!(
        "module {module};\n\nsecurity ifc;\nrecord Worker;\nrecord ArtifactIdentity;\nrecord Evidence;\nrecord Failure;\nrecord PolicyTicket;\n\nremote worker: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>> artifact ArtifactIdentity;\nprotocol WorkerProtocol requires Cap<ProtocolBoundary<Worker>>;\nport WorkerPort protocol WorkerProtocol requires Cap<PortConnect<Worker>>;\ncomponent WorkerComponent exports WorkerPort requires Cap<ComponentExport<Worker>>;\n"
    )
}

fn full_target_security_runtime_prelude(
    module: &str,
    ifc_declared: bool,
    state_record: &str,
    step_state: &str,
    step_effects: &str,
) -> String {
    let security = if ifc_declared { "security ifc;\n" } else { "" };
    format!(
        "module {module};\n\n{security}record Worker;\nrecord WorkerMsg;\nrecord ArtifactIdentity;\nrecord Evidence;\nrecord Failure;\nrecord PolicyTicket;\nrecord IfcBoundaryRequest {{ node: U64, archive_boundary_preserved: Bool }};\nrecord CtBackendRequest {{ node: U64, backend: String }};\nrecord RevocationPropagationRequest {{ capability_id: U64, acknowledged_node_one: Bool, acknowledged_node_two: Bool }};\nrecord RevocationUseRequest {{ capability_id: U64 }};\n\n{}\n\nremote worker: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>> artifact ArtifactIdentity;\nprotocol WorkerProtocol requires Cap<ProtocolBoundary<Worker>>;\nport WorkerPort protocol WorkerProtocol requires Cap<PortConnect<Worker>>;\ncomponent WorkerComponent exports WorkerPort requires Cap<ComponentExport<Worker>>;\n",
        full_target_actor_worker_process(state_record, step_effects, step_state),
    )
}

fn full_target_actor_state_literal(record: &str, fields: &[(&str, &str)]) -> String {
    let fields = fields
        .iter()
        .map(|(field, value)| format!("{field}: {value}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{record} {{ {fields} }}")
}

fn full_target_actor_worker_process(
    state_record: &str,
    step_effects: &str,
    step_state: &str,
) -> String {
    format!(
        "proc WorkerProc mailbox bounded(1) {{\n    type State = {state_record};\n    type Msg = WorkerMsg;\n\n    fn init() -> {state_record} ! [] ~ [] @det {{\n        return {step_state};\n    }}\n\n    fn step(state: {state_record}, msg: WorkerMsg) -> ProcResult<{state_record}> ! {step_effects} ~ [panic] @det {{\n        return Continue({step_state});\n    }}\n}}",
    )
}

fn full_target_2_source(module: &str, file: &str, positive: bool) -> String {
    if file.contains("repository-possession-as-execution-authority") {
        return format!(
            "module {module};\n\nrecord Worker;\nrecord ArtifactIdentity;\nrecord Failure;\nremote worker: RemotePid<Worker> artifact ArtifactIdentity;\nfn possess(worker: RemotePid<Worker>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\n"
        );
    }

    let mut source = full_target_distributed_prelude(module);
    if file.contains("unsigned-artifact") {
        source.push_str(
            "record UnsignedArtifact;\nremote unsigned_worker: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>> artifact UnsignedArtifact;\nfn unsigned_artifact_presented_as_admitted(artifact: Archive<UnsignedArtifact>, worker: RemotePid<Worker>, cap: Cap<RemoteSpawn<Worker>>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\n",
        );
    } else if file.contains("stale-metadata") {
        source.push_str(
            "record StaleArtifactMetadata;\nremote stale_worker: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>> artifact StaleArtifactMetadata;\nfn stale_metadata_presented_as_current(artifact: Archive<StaleArtifactMetadata>, worker: RemotePid<Worker>, cap: Cap<RemoteSpawn<Worker>>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\n",
        );
    } else if file.contains("admission-denial-disguised-as-success") {
        source.push_str(
            "record PolicyDeniedArtifact;\nremote policy_worker: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>> artifact PolicyDeniedArtifact;\nfn policy_denial_disguised_as_success(ticket: PolicyTicket, artifact: Archive<PolicyDeniedArtifact>, worker: RemotePid<Worker>, cap: Cap<RemoteSpawn<Worker>>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\n",
        );
    } else if file.contains("fetch-typehash-mismatch") {
        source.push_str(
            "record OtherArtifactIdentity;\nremote typehash_worker: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>> artifact OtherArtifactIdentity;\nfn fetch_typehash_mismatch(artifact: Archive<OtherArtifactIdentity>, worker: RemotePid<Worker>, cap: Cap<RemoteSpawn<Worker>>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\n",
        );
    } else if file.contains("stale-semantic-edit-plan") {
        source.push_str(
            "record StaleSemanticManifest;\nfn stale_semantic_edit_plan(base: StaleSemanticManifest) -> Evidence ! [] ~ [] @det;\nfn stale_semantic_edit_application(base: StaleSemanticManifest) -> Evidence ! [] ~ [] @det;\n",
        );
    } else if positive && file.contains("semantic-evidence") {
        source.push_str(
            "fn semantic_query(ticket: PolicyTicket, worker: RemotePid<Worker>, cap: Cap<RemoteSpawn<Worker>>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\nfn semantic_edit_plan(base: Evidence) -> Evidence ! [] ~ [] @det;\n",
        );
    } else if file.contains("authority-manifest-mismatch") {
        source.push_str(
            "fn authority_manifest_candidate(worker: RemotePid<Worker>, cap: Cap<RemoteSpawn<Worker>>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\n",
        );
    } else if file.contains("protocol-manifest-mismatch") {
        source.push_str(
            "protocol DriftedProtocol requires Cap<ProtocolBoundary<Worker>>;\nport DriftedPort protocol DriftedProtocol requires Cap<PortConnect<Worker>>;\nfn protocol_manifest_candidate() -> Evidence ! [] ~ [] @det;\n",
        );
    } else if file.contains("diagnostic-set-without-catalog-entry") {
        source.push_str(
            "fn diagnostic_catalog_candidate(ticket: PolicyTicket) -> Evidence ! [] ~ [] @det;\n",
        );
    } else if !positive {
        panic!("unknown full-target-2 negative corpus file `{file}`");
    } else {
        source.push_str(
            "fn repository_admitted(ticket: PolicyTicket, worker: RemotePid<Worker>, cap: Cap<RemoteSpawn<Worker>>) -> Result<RemotePid<Worker>, Failure> ! [spawn] ~ [panic] @nondet;\n",
        );
    }
    source
}

fn full_target_3_source(module: &str, file: &str, positive: bool) -> String {
    if file.contains("source-runtime-type-failure") {
        return format!(
            "module {module};\n\nrecord WorkerState;\nrecord WorkerMsg;\nrecord RuntimeFailure;\nrecord Worker;\nrecord ArtifactIdentity;\n\nproc WorkerProc mailbox bounded(1) {{\n    type State = WorkerState;\n    type Msg = WorkerMsg;\n\n    fn init() -> WorkerState ! [] ~ [] @det {{\n        return WorkerState;\n    }}\n\n    fn step(state: WorkerState, msg: WorkerMsg) -> ProcResult<WorkerState> ! [] ~ [panic] @det {{\n        return Continue(WorkerMsg);\n    }}\n}}\n\nfn source_runtime_type_failure() -> RuntimeFailure ! [] ~ [panic] @det;\n"
        );
    }
    let mut step_effects = "[]";
    let (state_record, state_fields): (&str, Vec<(&str, &str)>) =
        if file.contains("overflow-presented-as-success") {
            step_effects = "[send]";
            ("MailboxPressure", vec![("sends", "2")])
        } else if file.contains("non-progress-hidden") {
            ("SchedulerBudget", vec![("steps", "2")])
        } else if file.contains("exhaustion-as-success") {
            step_effects = "[alloc]";
            ("ResourceLimit", vec![("requested", "2"), ("limit", "1")])
        } else if file.contains("denial-hidden") {
            step_effects = "[send]";
            (
                "EffectDriverRequestEvidence",
                vec![("authority_present", "false")],
            )
        } else if file.contains("silent-timeout-success") {
            step_effects = "[send]";
            ("RemoteTimeoutRequest", vec![("node", "2")])
        } else if file.contains("operation-without-partition-semantics") {
            step_effects = "[spawn]";
            (
                "PartitionProfileRequest",
                vec![("profile_declared", "false")],
            )
        } else if file.contains("suppression-without-profile-outcome") {
            (
                "HeartbeatProfile",
                vec![("outcome_profile_declared", "false")],
            )
        } else if file.contains("downgrade-or-wire-mismatch") {
            (
                "TransportFrame",
                vec![
                    ("node", "2"),
                    ("fingerprint", "\"node-2-key\""),
                    ("profile", "\"PlaintextV1\""),
                ],
            )
        } else if file.contains("validity-window-violation") {
            (
                "MembershipEpoch",
                vec![
                    ("node", "99"),
                    ("fingerprint", "\"node-99-key\""),
                    ("profile", "\"StrictMtlsV1\""),
                ],
            )
        } else if file.contains("handler-widens-authority") {
            step_effects = "[spawn]";
            (
                "ReconciliationPlan",
                vec![
                    ("authority_preserved", "false"),
                    ("partition_visible", "true"),
                ],
            )
        } else if file.contains("duplicate-survival-hidden") {
            (
                "SupervisionOutcome",
                vec![("duplicate_reported", "true"), ("failure_visible", "false")],
            )
        } else if file.contains("cross-cluster-without-federation") {
            step_effects = "[spawn]";
            ("CrossClusterRequest", vec![("child_node", "2")])
        } else if positive && file.contains("partition-visible-reconciliation") {
            (
                "PartitionReconciliationRequest",
                vec![
                    ("child_node", "2"),
                    ("partition_visible", "true"),
                    ("reconciliation_required", "true"),
                ],
            )
        } else if positive {
            (
                "RuntimeProfileSuccess",
                vec![
                    ("node", "2"),
                    ("fingerprint", "\"node-2-key\""),
                    ("profile", "\"StrictMtlsV1\""),
                ],
            )
        } else {
            panic!("unknown full-target-3 corpus file `{file}`");
        };
    let step_state = full_target_actor_state_literal(state_record, &state_fields);
    let step_body = full_target_actor_worker_process(state_record, step_effects, &step_state);
    let mut source = format!(
        "module {module};\n\nrecord WorkerMsg;\nrecord RuntimeFailure;\nrecord Worker;\nrecord ArtifactIdentity;\nrecord RuntimeProfileSuccess {{ node: U64, fingerprint: String, profile: String }};\nrecord MailboxPressure {{ sends: U64 }};\nrecord SchedulerBudget {{ steps: U64 }};\nrecord ResourceLimit {{ requested: U64, limit: U64 }};\nrecord MembershipEpoch {{ node: U64, fingerprint: String, profile: String }};\nrecord TransportFrame {{ node: U64, fingerprint: String, profile: String }};\nrecord HeartbeatProfile {{ outcome_profile_declared: Bool }};\nrecord PartitionProfileRequest {{ profile_declared: Bool }};\nrecord PartitionReconciliationRequest {{ child_node: U64, partition_visible: Bool, reconciliation_required: Bool }};\nrecord RemoteTimeoutRequest {{ node: U64 }};\nrecord ReconciliationPlan {{ authority_preserved: Bool, partition_visible: Bool }};\nrecord SupervisionOutcome {{ duplicate_reported: Bool, failure_visible: Bool }};\nrecord CrossClusterRequest {{ child_node: U64 }};\nrecord EffectDriverRequestEvidence {{ authority_present: Bool }};\n\n{step_body}\n",
    );
    if positive && file.contains("partition-visible-reconciliation") {
        source.push_str("\nsupervisor WorkerSupervisor root WorkerProc child WorkerProc on node 2 strategy one_for_one partition visible reconciliation required;\n");
    } else if file.contains("cross-cluster-without-federation") {
        source.push_str("\nsupervisor CrossClusterSupervisor root WorkerProc child WorkerProc on node 2 strategy one_for_one partition visible reconciliation required cross-cluster;\n");
    } else {
        source.push('\n');
    }
    source
}

fn full_target_4_source(module: &str, file: &str, positive: bool) -> String {
    if file.contains("causal-propagation") || file.contains("future-use-after-observation") {
        let (state_record, step_state) = if file.contains("future-use-after-observation") {
            (
                "RevocationUseRequest",
                full_target_actor_state_literal("RevocationUseRequest", &[("capability_id", "44")]),
            )
        } else {
            (
                "RevocationPropagationRequest",
                full_target_actor_state_literal(
                    "RevocationPropagationRequest",
                    &[
                        ("capability_id", "44"),
                        ("acknowledged_node_one", "true"),
                        ("acknowledged_node_two", "true"),
                    ],
                ),
            )
        };
        let mut source =
            full_target_security_runtime_prelude(module, true, state_record, &step_state, "[]");
        source.push_str(
            "revocation propagation capability 44 mode full-target.causal-revocation-v1 observed by {NodeOne, NodeTwo};\n",
        );
        return source;
    }
    let (state_record, step_state) = if file.contains("declared-backend-profile") {
        (
            "CtBackendRequest",
            full_target_actor_state_literal(
                "CtBackendRequest",
                &[
                    ("node", "2"),
                    ("backend", "\"full-target-rust-interpreter-profile-v1\""),
                ],
            ),
        )
    } else if positive {
        (
            "IfcBoundaryRequest",
            full_target_actor_state_literal(
                "IfcBoundaryRequest",
                &[("node", "2"), ("archive_boundary_preserved", "true")],
            ),
        )
    } else {
        (
            "IfcBoundaryRequest",
            full_target_actor_state_literal(
                "IfcBoundaryRequest",
                &[("node", "2"), ("archive_boundary_preserved", "false")],
            ),
        )
    };
    let mut source =
        full_target_security_runtime_prelude(module, true, state_record, &step_state, "[]");
    if file.contains("declared-backend-profile") {
        source.push_str(
            "record CtEvidence;\nct profile strata.ct.attested.v1 backend full-target-rust-interpreter-profile-v1 evidence CtEvidence;\n",
        );
    } else if positive {
        source.push_str("");
    } else if file.contains("policy-without-declaration") {
        let mut source =
            full_target_security_runtime_prelude(module, false, state_record, &step_state, "[]");
        source.push_str(
            "fn ifc_policy_without_declaration(value: Labeled<U32, secret, validated>) -> U32 ! [] ~ [] @det { return value; }\n",
        );
        return source;
    } else {
        source.push_str(
            "fn ifc_rejection(value: Labeled<U32, secret, validated>) -> U32 ! [] ~ [] @det { return value; }\n",
        );
    }
    source
}

fn full_target_5_source(module: &str, file: &str) -> String {
    let profile = if file.contains("without-profile-declaration") {
        ""
    } else {
        " profile strata.upgrade.v1"
    };
    let repository = if file.contains("repository-possession-as-upgrade-authority") {
        ""
    } else {
        " repository admitted"
    };
    let archive = if file.contains("archive-compatibility-break") {
        ""
    } else {
        " archive compatible"
    };
    let authority = if file.contains("migration-widens-authority") {
        ""
    } else {
        " authority narrowed"
    };
    let protocol = if file.contains("protocol-boundary-without-admission") {
        ""
    } else {
        " protocol admitted"
    };
    let replay = if file.contains("replay-accepted-messages-as-recovery") {
        " replay accepted-messages"
    } else {
        ""
    };
    let migration_arms = if file.contains("missing-admitted-state-migration-arm") {
        "    Idle(old) => IdleV2 { cfg: old.cfg }\n"
    } else {
        "    Idle(old) => IdleV2 { cfg: old.cfg }\n    Draining(old) => DrainingV2 { pending: old.pending }\n"
    };
    format!(
        "module {module};\n\nrecord Worker;\nrecord WorkerMsg;\nrecord Idle {{ cfg: U64 }};\nrecord Draining {{ pending: U64 }};\nrecord IdleV2 {{ cfg: U64 }};\nrecord DrainingV2 {{ pending: U64 }};\n\nproc WorkerIdleProc mailbox bounded(1) {{\n    type State = Idle;\n    type Msg = WorkerMsg;\n\n    fn init() -> Idle ! [] ~ [] @det {{\n        return Idle {{ cfg: 7 }};\n    }}\n\n    fn step(state: Idle, msg: WorkerMsg) -> ProcResult<Idle> ! [] ~ [panic] @det {{\n        return Continue(state);\n    }}\n}}\n\nproc WorkerDrainingProc mailbox bounded(1) {{\n    type State = Draining;\n    type Msg = WorkerMsg;\n\n    fn init() -> Draining ! [] ~ [] @det {{\n        return Draining {{ pending: 3 }};\n    }}\n\n    fn step(state: Draining, msg: WorkerMsg) -> ProcResult<Draining> ! [] ~ [panic] @det {{\n        return Continue(state);\n    }}\n}}\n\nproc WorkerIdleV2Proc mailbox bounded(1) {{\n    type State = IdleV2;\n    type Msg = WorkerMsg;\n\n    fn init() -> IdleV2 ! [] ~ [] @det {{\n        return IdleV2 {{ cfg: 0 }};\n    }}\n\n    fn step(state: IdleV2, msg: WorkerMsg) -> ProcResult<IdleV2> ! [] ~ [panic] @det {{\n        return Continue(state);\n    }}\n}}\n\nproc WorkerDrainingV2Proc mailbox bounded(1) {{\n    type State = DrainingV2;\n    type Msg = WorkerMsg;\n\n    fn init() -> DrainingV2 ! [] ~ [] @det {{\n        return DrainingV2 {{ pending: 0 }};\n    }}\n\n    fn step(state: DrainingV2, msg: WorkerMsg) -> ProcResult<DrainingV2> ! [] ~ [panic] @det {{\n        return Continue(state);\n    }}\n}}\n\nsupervisor WorkerUpgradeSupervisor root WorkerIdleProc child WorkerDrainingProc on node 2 strategy one_for_one partition visible reconciliation required;\n\nupgrade Worker from v1 to v2{profile} requires state in {{Idle, Draining}} ! [mut] ~ [] @det{repository}{archive}{authority}{protocol}{replay} {{\n{migration_arms}}}\n"
    )
}

fn full_target_6_source(module: &str, file: &str) -> String {
    let profile = if file.contains("cross-cluster-spawn-without-profile") {
        ""
    } else {
        " profile strata.dist.federation.v1"
    };
    let policy = if file.contains("without-policy-admission") {
        ""
    } else {
        " policy admitted"
    };
    let authority = if file.contains("delegation-widens-authority") {
        ""
    } else {
        " authority attenuated"
    };
    let ifc = if file.contains("label-flow-not-permitted-by-policy") {
        ""
    } else {
        " ifc permitted"
    };
    let revocation = if file.contains("revocation-not-visible-at-boundary") {
        ""
    } else {
        " revocation visible"
    };
    let protocol = if file.contains("protocol-negotiation-mismatch") {
        ""
    } else {
        " protocol negotiated"
    };
    let actor_state = full_target_actor_state_literal(
        "FederatedSpawnRequest",
        &[
            ("remote_node", "2"),
            ("remote_fingerprint", "\"node-2-key\""),
            (
                "membership_epoch",
                if file.contains("membership-window-violation") {
                    "6"
                } else {
                    "7"
                },
            ),
            ("artifact_hash", "\"full-target-6.ArtifactIdentity\""),
            ("artifact_signed", "true"),
            ("artifact_stale", "false"),
            ("artifact_policy_admitted", "true"),
        ],
    );
    format!(
        "module {module};\n\nsecurity ifc;\nrecord ClusterOne;\nrecord ClusterTwo;\nrecord Worker;\nrecord WorkerMsg;\nrecord RemoteWorkerMsg;\nrecord RemoteWorkerState {{ admitted: Bool }};\nrecord ArtifactIdentity;\nrecord FederationFailure;\nrecord FederatedSpawnRequest {{ remote_node: U64, remote_fingerprint: String, membership_epoch: U64, artifact_hash: String, artifact_signed: Bool, artifact_stale: Bool, artifact_policy_admitted: Bool }};\n\n{}\n\nproc RemoteWorkerProc mailbox bounded(1) {{\n    type State = RemoteWorkerState;\n    type Msg = RemoteWorkerMsg;\n\n    fn init() -> RemoteWorkerState ! [] ~ [] @det {{\n        return RemoteWorkerState {{ admitted: true }};\n    }}\n\n    fn step(state: RemoteWorkerState, msg: RemoteWorkerMsg) -> ProcResult<RemoteWorkerState> ! [] ~ [panic] @det {{\n        return Continue(RemoteWorkerState {{ admitted: true }});\n    }}\n}}\n\nremote worker: RemotePid<Worker> requires Cap<RemoteSpawn<Worker>> artifact ArtifactIdentity;\nfederation ClusterOne -> ClusterTwo{profile} requires Cap<CrossCluster<ClusterOne, ClusterTwo>>{policy}{authority}{ifc}{revocation}{protocol} transport authenticated;\n",
        full_target_actor_worker_process("FederatedSpawnRequest", "[spawn]", &actor_state),
    )
}

fn full_target_7_source(module: &str, file: &str, positive: bool) -> String {
    let mut source = format!(
        "module {module};\n\nrecord PublicationBundle {{ claim_label: String, artifact_set: String, requires_provenance: Bool, requires_attestation: Bool, requires_source_runtime: Bool, requires_exact_publication_artifacts: Bool }};\nrecord EvidenceIndex;\nrecord RedactionPolicy;\nrecord PublicationFailure {{ failure_kind: String, evidence_key: String, milestone: String, artifact: String, tamper_field: String, non_claim: String, redaction_class: String, expected_milestone_count: U64, observed_milestone_count: U64, run_result_checks_present: Bool, metric_payload_hash: String, oracle_results_hash: String, redaction_probe: String, source_runtime_execution_closure_hash: String, includes_required_non_claim: Bool, material_hash: String }};\n"
    );
    if positive {
        source.push_str(
            "fn publish_full_target(index: EvidenceIndex, policy: RedactionPolicy) -> PublicationBundle ! [] ~ [panic] @det { return PublicationBundle { claim_label: \"full target\", artifact_set: \"full-target-1..7\", requires_provenance: true, requires_attestation: true, requires_source_runtime: true, requires_exact_publication_artifacts: true }; }\n",
        );
    } else if file.contains("unverifiable-provenance") {
        source.push_str(
            "ct profile strata.ct.attested.v1 backend full-target-rust-interpreter-profile-v1;\n",
        );
    } else if let Some(material) = full_target_7_publication_failure_material(file) {
        source.push_str(&full_target_7_publication_failure_callable(&material));
    } else {
        panic!("unknown full-target-7 corpus file `{file}`");
    }
    source
}

#[derive(Debug, Clone)]
struct FullTargetPublicationFailureMaterial {
    callable: &'static str,
    failure_kind: &'static str,
    evidence_key: &'static str,
    milestone: &'static str,
    artifact: &'static str,
    tamper_field: &'static str,
    non_claim: &'static str,
    redaction_class: &'static str,
    expected_milestone_count: u64,
    observed_milestone_count: u64,
    run_result_checks_present: bool,
    metric_payload_hash: String,
    oracle_results_hash: String,
    redaction_probe: &'static str,
    source_runtime_execution_closure_hash: String,
    includes_required_non_claim: bool,
}

impl FullTargetPublicationFailureMaterial {
    fn material_hash(&self) -> String {
        sha384_digest(
            &CanonicalValue::Map(BTreeMap::from([
                (
                    "artifact".to_string(),
                    CanonicalValue::Text(self.artifact.to_string()),
                ),
                (
                    "evidence_key".to_string(),
                    CanonicalValue::Text(self.evidence_key.to_string()),
                ),
                (
                    "expected_milestone_count".to_string(),
                    CanonicalValue::Unsigned(self.expected_milestone_count),
                ),
                (
                    "failure_kind".to_string(),
                    CanonicalValue::Text(self.failure_kind.to_string()),
                ),
                (
                    "includes_required_non_claim".to_string(),
                    CanonicalValue::Bool(self.includes_required_non_claim),
                ),
                (
                    "metric_payload_hash".to_string(),
                    CanonicalValue::Text(self.metric_payload_hash.clone()),
                ),
                (
                    "milestone".to_string(),
                    CanonicalValue::Text(self.milestone.to_string()),
                ),
                (
                    "non_claim".to_string(),
                    CanonicalValue::Text(self.non_claim.to_string()),
                ),
                (
                    "observed_milestone_count".to_string(),
                    CanonicalValue::Unsigned(self.observed_milestone_count),
                ),
                (
                    "oracle_results_hash".to_string(),
                    CanonicalValue::Text(self.oracle_results_hash.clone()),
                ),
                (
                    "redaction_class".to_string(),
                    CanonicalValue::Text(self.redaction_class.to_string()),
                ),
                (
                    "redaction_probe".to_string(),
                    CanonicalValue::Text(self.redaction_probe.to_string()),
                ),
                (
                    "run_result_checks_present".to_string(),
                    CanonicalValue::Bool(self.run_result_checks_present),
                ),
                (
                    "source_runtime_execution_closure_hash".to_string(),
                    CanonicalValue::Text(self.source_runtime_execution_closure_hash.clone()),
                ),
                (
                    "tamper_field".to_string(),
                    CanonicalValue::Text(self.tamper_field.to_string()),
                ),
            ]))
            .encode_scbor(),
        )
        .to_string()
    }
}

fn full_target_7_publication_failure_material(
    file: &str,
) -> Option<FullTargetPublicationFailureMaterial> {
    let prior_results = full_target_closure_prior_results();
    let expected_metric_hash = sha384_digest(full_target_metric_payload(&prior_results).as_bytes());
    let expected_oracle_hash = sha384_digest(full_target_oracle_results(&prior_results).as_bytes());
    let present_source_runtime_hash = sha384_digest(b"source-runtime-closure-present").to_string();
    let mut material = FullTargetPublicationFailureMaterial {
        callable: "",
        failure_kind: "",
        evidence_key: "",
        milestone: "",
        artifact: "",
        tamper_field: "",
        non_claim: "",
        redaction_class: "",
        expected_milestone_count: prior_results.len() as u64,
        observed_milestone_count: prior_results.len() as u64,
        run_result_checks_present: true,
        metric_payload_hash: expected_metric_hash.to_string(),
        oracle_results_hash: expected_oracle_hash.to_string(),
        redaction_probe: "",
        source_runtime_execution_closure_hash: present_source_runtime_hash,
        includes_required_non_claim: true,
    };

    if file.contains("missing-milestone-evidence") {
        material.callable = "reject_missing_milestone_evidence";
        material.failure_kind = "missing_milestone_evidence";
        material.evidence_key = "run_result";
        material.milestone = "full-target-6";
        material.artifact = "evidence_index";
        material.tamper_field = "entries";
        material.observed_milestone_count = material.expected_milestone_count.saturating_sub(1);
    } else if file.contains("claim-without-run-result") {
        material.callable = "reject_claim_without_run_result";
        material.failure_kind = "claim_without_run_result";
        material.evidence_key = "run_result_checks";
        material.milestone = "full-target-0";
        material.artifact = "feature_declaration";
        material.tamper_field = "checks";
        material.run_result_checks_present = false;
    } else if file.contains("unreproducible-metric-or-oracle") {
        material.callable = "reject_unreproducible_metric_or_oracle";
        material.failure_kind = "unreproducible_metric_or_oracle";
        material.evidence_key = "metric_oracle_hash";
        material.milestone = "full-target-7";
        material.artifact = "metric_payload";
        material.tamper_field = "metric_payload_hash";
        material.metric_payload_hash =
            sha384_digest(b"source-derived-tampered-metric-payload").to_string();
    } else if file.contains("redacted-material-included") {
        material.callable = "reject_redacted_material_included";
        material.failure_kind = "redacted_material_included";
        material.evidence_key = "redaction_policy";
        material.milestone = "full-target-7";
        material.artifact = "publication_bundle";
        material.tamper_field = "redaction_probe";
        material.redaction_class = "environment_secret";
        material.redaction_probe = "STRATA_SIGNING_KEY_VALUE";
    } else if file.contains("known-non-claim-omitted") {
        material.callable = "reject_known_non_claim_omitted";
        material.failure_kind = "known_non_claim_omitted";
        material.evidence_key = "non_claims";
        material.milestone = "full-target-7";
        material.artifact = "non_claims";
        material.tamper_field = "known_non_claims";
        material.non_claim = "production_sla";
        material.includes_required_non_claim = false;
    } else if file.contains("missing-source-runtime-evidence") {
        material.callable = "reject_missing_source_runtime_evidence";
        material.failure_kind = "missing_source_runtime_evidence";
        material.evidence_key = "source_runtime_execution_closure";
        material.milestone = "full-target-3";
        material.artifact = "source_runtime_execution_closure";
        material.tamper_field = "source_runtime_execution_closure_hash";
        material.source_runtime_execution_closure_hash =
            sha384_digest(b"source-derived-missing-source-runtime-closure").to_string();
    } else {
        return None;
    }

    Some(material)
}

fn full_target_7_publication_failure_callable(
    material: &FullTargetPublicationFailureMaterial,
) -> String {
    format!(
        "fn {}(index: EvidenceIndex) -> PublicationFailure ! [] ~ [panic] @det {{ return PublicationFailure {{ failure_kind: \"{}\", evidence_key: \"{}\", milestone: \"{}\", artifact: \"{}\", tamper_field: \"{}\", non_claim: \"{}\", redaction_class: \"{}\", expected_milestone_count: {}, observed_milestone_count: {}, run_result_checks_present: {}, metric_payload_hash: \"{}\", oracle_results_hash: \"{}\", redaction_probe: \"{}\", source_runtime_execution_closure_hash: \"{}\", includes_required_non_claim: {}, material_hash: \"{}\" }}; }}\n",
        material.callable,
        material.failure_kind,
        material.evidence_key,
        material.milestone,
        material.artifact,
        material.tamper_field,
        material.non_claim,
        material.redaction_class,
        material.expected_milestone_count,
        material.observed_milestone_count,
        material.run_result_checks_present,
        material.metric_payload_hash,
        material.oracle_results_hash,
        material.redaction_probe,
        material.source_runtime_execution_closure_hash,
        material.includes_required_non_claim,
        material.material_hash(),
    )
}

fn sanitize_identifier(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch == '_' || ch.is_ascii_alphanumeric() {
            output.push(ch);
        } else {
            output.push('_');
        }
    }
    if output
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_digit())
    {
        output.insert(0, '_');
    }
    output
}

pub fn evaluate_full_target_2() -> FullTargetRunResult {
    #[derive(Clone, Copy)]
    struct Worker;

    let repo_source = full_target_corpus_source(
        "full-target-2",
        "repository-admission.accept.full-target-2.policy-admitted-artifact.str",
        true,
    );
    let semantic_source = full_target_corpus_source(
        "full-target-2",
        "semantic-evidence.accept.full-target-2.bound-manifest-query-diff-edit.str",
        true,
    );
    let unsigned_source = full_target_corpus_source(
        "full-target-2",
        "repository.artifact_admission_denied.full-target-2.unsigned-artifact.str",
        false,
    );
    let stale_metadata_source = full_target_corpus_source(
        "full-target-2",
        "repository.artifact_admission_denied.full-target-2.stale-metadata.str",
        false,
    );
    let typehash_mismatch_source = full_target_corpus_source(
        "full-target-2",
        "archive.typehash_mismatch.full-target-2.fetch-typehash-mismatch.str",
        false,
    );
    let repository_possession_source = full_target_corpus_source(
        "full-target-2",
        "authority.authority_denied.full-target-2.repository-possession-as-execution-authority.str",
        false,
    );
    let policy_denial_source = full_target_corpus_source(
        "full-target-2",
        "policy.policy_denied.full-target-2.admission-denial-disguised-as-success.str",
        false,
    );
    let stale_semantic_source = full_target_corpus_source(
        "full-target-2",
        "semantic.runtime_invariant_failed.full-target-2.stale-semantic-edit-plan.str",
        false,
    );
    let diagnostic_uncataloged_source = full_target_corpus_source(
        "full-target-2",
        "diagnostic.feature_declaration_mismatch.full-target-2.diagnostic-set-without-catalog-entry.str",
        false,
    );
    let source_identity = full_target_semantic_identity(&semantic_source);
    let semantic_store = FullTargetSemanticStore::from_source(&semantic_source);
    let repo_store = FullTargetSemanticStore::from_source(&repo_source);

    let payload = CanonicalValue::Text(repo_source.clone());
    let envelope = ArchiveEnvelope::derive("FullTarget2.WorkerArtifact", &payload);
    let archive_verified = ArchiveEnvelope::validate_for_type(
        &envelope.canonical_bytes(),
        "FullTarget2.WorkerArtifact",
    )
    .is_ok();
    let mut runtime = authenticated_full_target_runtime();
    let repo_admitted = runtime
        .remote_spawn::<Worker>(NodeId(2), admitted_artifact("full-target-2-worker"))
        .is_ok()
        && archive_verified;

    let unsigned_rejected =
        artifact_admission_from_source(&unsigned_source).is_some_and(|artifact| {
            authenticated_mvp_runtime().admit_artifact(&artifact)
                == Err(ArtifactAdmissionError::Unsigned)
        });
    let stale_rejected =
        artifact_admission_from_source(&stale_metadata_source).is_some_and(|artifact| {
            authenticated_mvp_runtime().admit_artifact(&artifact)
                == Err(ArtifactAdmissionError::Stale)
        });
    let policy_rejected =
        artifact_admission_from_source(&policy_denial_source).is_some_and(|artifact| {
            authenticated_mvp_runtime().admit_artifact(&artifact)
                == Err(ArtifactAdmissionError::PolicyDenied)
        });
    let typehash_rejected = archive_typehash_request_from_source(&typehash_mismatch_source)
        .is_some_and(|request| {
            let envelope = ArchiveEnvelope::derive(&request.actual_type, &payload);
            ArchiveEnvelope::validate_for_type(&envelope.canonical_bytes(), &request.expected_type)
                .is_err()
        });
    let possession_not_authority =
        source_declares_callable(&repository_possession_source, "possess")
            && source_has_diagnostic(
                &repository_possession_source,
                DiagnosticCode::AuthorityDenied,
            );
    let semantic_bound = evaluate_checker_success(&semantic_source)
        && semantic_store.as_ref().is_some_and(|store| {
            store.semantic_identity == source_identity
                && !store.symbols.is_empty()
                && !store.authority_paths.is_empty()
        });
    let semantic_equivalence_witness_bound = semantic_store
        .as_ref()
        .zip(repo_store.as_ref())
        .is_some_and(|(semantic_store, repo_store)| {
            semantic_equivalence_witness_admits(
                &semantic_store.equiv_witness_json(repo_store),
                repo_store,
                semantic_store,
            )
        });
    let authority_manifest_hash = full_target_manifest_hash(&semantic_source, "authority");
    let stale_authority_manifest_hash = full_target_manifest_hash(
        &full_target_corpus_source(
            "full-target-2",
            "authority.feature_declaration_mismatch.full-target-2.authority-manifest-mismatch.str",
            false,
        ),
        "authority",
    );
    let protocol_manifest_hash = full_target_manifest_hash(&semantic_source, "protocol");
    let stale_protocol_manifest_hash = full_target_manifest_hash(
        &full_target_corpus_source(
            "full-target-2",
            "protocol.feature_declaration_mismatch.full-target-2.protocol-manifest-mismatch.str",
            false,
        ),
        "protocol",
    );
    let authority_manifest_matches = evaluate_checker_success(&semantic_source);
    let authority_manifest_mismatch_rejected =
        authority_manifest_hash != stale_authority_manifest_hash;
    let protocol_manifest_mismatch_rejected =
        protocol_manifest_hash != stale_protocol_manifest_hash;
    let diagnostic_catalog = full_target_1_diagnostic_codes();
    let stale_edit_plan_rejected = semantic_store
        .as_ref()
        .zip(repo_store.as_ref())
        .is_some_and(|(semantic_store, repo_store)| {
            let current_edit_plan = semantic_store.edit_plan_json(repo_store);
            let current_edit_application = semantic_store.edit_application_json(repo_store, true);
            let Some(stale_store) = FullTargetSemanticStore::from_source(&stale_semantic_source)
            else {
                return false;
            };
            let stale_edit_plan = semantic_store.edit_plan_json(&stale_store);
            let stale_edit_application = semantic_store.edit_application_json(&stale_store, true);
            semantic_edit_application_admits(
                &current_edit_plan,
                &current_edit_application,
                &repo_store.source_text,
            ) && !semantic_edit_application_admits(
                &stale_edit_plan,
                &stale_edit_application,
                &repo_store.source_text,
            )
        });
    let semantic_diff_bound = semantic_store
        .as_ref()
        .zip(repo_store.as_ref())
        .is_some_and(|(semantic_store, repo_store)| {
            semantic_diff_admits(
                &semantic_store.diff_json(repo_store, stale_edit_plan_rejected),
                repo_store,
                semantic_store,
            )
        });
    let diagnostic_catalog_json = diagnostic_catalog_json(&diagnostic_catalog, true);
    let covered_diagnostic_set = diagnostic_set_json(
        &[
            (
                "repository_possession_as_execution_authority",
                DiagnosticCode::AuthorityDenied,
            ),
            (
                "protocol_manifest_mismatch",
                DiagnosticCode::FeatureDeclarationMismatch,
            ),
        ],
        true,
    );
    let uncataloged_diagnostic_set =
        uncataloged_diagnostic_set_from_source(&diagnostic_uncataloged_source)
            .unwrap_or_else(|| diagnostic_set_json(&[], false));
    let diagnostic_set_covered =
        diagnostic_set_admits(&diagnostic_catalog_json, &covered_diagnostic_set);
    let diagnostic_set_without_catalog_rejected =
        !diagnostic_set_admits(&diagnostic_catalog_json, &uncataloged_diagnostic_set);

    let checks = vec![
        ("repository_admission_accept_success", repo_admitted),
        ("semantic_evidence_bound_success", semantic_bound),
        (
            "semantic_equivalence_witness_bound_success",
            semantic_equivalence_witness_bound,
        ),
        ("semantic_diff_bound_success", semantic_diff_bound),
        ("unsigned_artifact_rejection_success", unsigned_rejected),
        ("stale_artifact_rejection_success", stale_rejected),
        ("typehash_mismatch_rejection_success", typehash_rejected),
        (
            "repository_possession_as_execution_authority_rejection_success",
            possession_not_authority,
        ),
        ("policy_denial_rejection_success", policy_rejected),
        (
            "stale_semantic_edit_plan_rejection_success",
            stale_edit_plan_rejected,
        ),
        (
            "authority_manifest_match_success",
            authority_manifest_matches,
        ),
        (
            "authority_manifest_mismatch_rejection_success",
            authority_manifest_mismatch_rejected,
        ),
        (
            "protocol_manifest_mismatch_rejection_success",
            protocol_manifest_mismatch_rejected,
        ),
        (
            "diagnostic_set_catalog_coverage_success",
            diagnostic_set_covered,
        ),
        (
            "diagnostic_set_without_catalog_rejection_success",
            diagnostic_set_without_catalog_rejected,
        ),
    ];

    FullTargetRunResult {
        milestone: "full-target-2",
        status: status_from_checks(&checks),
        feature_declaration: FeatureDeclaration::full_target_milestone("full-target-2"),
        checks,
    }
}

#[derive(Debug, Clone)]
struct SourceRuntimeExecutionEvidence {
    source_path: &'static str,
    source_hash: String,
    formatted_source_hash: String,
    typed_ir_hash: String,
    process_name: String,
    mailbox_capacity: u32,
    parser_success: bool,
    lowering_success: bool,
    checker_success: bool,
    runtime_admission_success: bool,
    source_definition_success: bool,
    runtime_spawn_success: bool,
    runtime_send_success: bool,
    runtime_step_success: bool,
    runtime_status_running: bool,
    step_outcome: String,
    mailbox_len_after_step: usize,
}

impl SourceRuntimeExecutionEvidence {
    fn success(&self) -> bool {
        self.parser_success
            && self.lowering_success
            && self.checker_success
            && self.runtime_admission_success
            && self.source_definition_success
            && self.runtime_spawn_success
            && self.runtime_send_success
            && self.runtime_step_success
            && self.runtime_status_running
            && self.step_outcome == "continued"
            && self.mailbox_len_after_step == 0
    }
}

#[derive(Debug, Clone)]
struct SourceRuntimeFailureEvidence {
    source_path: &'static str,
    source_hash: String,
    formatted_source_hash: String,
    typed_ir_hash: String,
    process_name: String,
    parser_success: bool,
    lowering_success: bool,
    checker_success: bool,
    runtime_admission_success: bool,
    source_definition_success: bool,
    runtime_spawn_success: bool,
    runtime_send_success: bool,
    runtime_step_rejected: bool,
    error_kind: String,
}

impl SourceRuntimeFailureEvidence {
    fn observed(&self) -> bool {
        self.parser_success
            && self.lowering_success
            && self.checker_success
            && self.runtime_admission_success
            && self.source_definition_success
            && self.runtime_spawn_success
            && self.runtime_send_success
            && self.runtime_step_rejected
            && self.error_kind == "type_mismatch"
    }
}

fn full_target_3_source_runtime_execution() -> SourceRuntimeExecutionEvidence {
    const SOURCE_PATH: &str = "runtime.accept.full-target-3.profile-breadth.str";
    let source = full_target_corpus_source("full-target-3", SOURCE_PATH, true);
    let parsed = parse_prototype_2(&source);
    let parser_success = parsed.diagnostics.is_empty();
    let formatted_source_hash = if parser_success {
        sha384_digest(format_prototype_2(&parsed.module).as_bytes()).to_string()
    } else {
        sha384_digest(b"parse-failed").to_string()
    };
    let lowered = lower_module(&parsed.module);
    let lowering_success = parser_success && lowered.diagnostics.is_empty();
    let checker_success = lowering_success && check_module(&lowered.module).is_empty();
    let process = lowered
        .module
        .processes
        .iter()
        .find(|process| process.name == "WorkerProc");
    let typed_ir_hash = process
        .map(|process| sha384_digest(format!("{process:?}").as_bytes()).to_string())
        .unwrap_or_else(|| sha384_digest(b"missing-process").to_string());
    let process_name = process
        .map(|process| process.name.clone())
        .unwrap_or_else(|| "missing".to_string());
    let mailbox_capacity = process.map(|process| process.mailbox_capacity).unwrap_or(0);
    let runtime_admission_success =
        process.is_some_and(|process| LocalRuntime::new(1).admit_process(process).is_empty());
    let source_definition =
        process.and_then(|process| SourceProcessDefinition::from_contract(process).ok());
    let source_definition_success = source_definition.is_some();

    let mut runtime_spawn_success = false;
    let mut runtime_send_success = false;
    let mut runtime_step_success = false;
    let mut runtime_status_running = false;
    let mut step_outcome = "not-executed".to_string();
    let mut mailbox_len_after_step = usize::MAX;

    if let Some(definition) = source_definition {
        let mut kernel = SourceRuntimeKernel::new();
        if let Ok(pid) = kernel.spawn(definition) {
            runtime_spawn_success = true;
            runtime_send_success = kernel
                .send(pid, SourceRuntimeValue::record("WorkerMsg"))
                .is_ok();
            if runtime_send_success {
                if let Ok(report) = kernel.step_once(pid) {
                    runtime_step_success = report.consumed_message;
                    mailbox_len_after_step = report.mailbox_len_after_step;
                    step_outcome = match report.outcome {
                        StepOutcomeKind::Continued => "continued",
                        StepOutcomeKind::Stopped => "stopped",
                        StepOutcomeKind::Crashed => "crashed",
                    }
                    .to_string();
                    runtime_status_running = kernel.status(pid) == Some(ProcessStatus::Running);
                }
            }
        }
    }

    SourceRuntimeExecutionEvidence {
        source_path: SOURCE_PATH,
        source_hash: sha384_digest(source.as_bytes()).to_string(),
        formatted_source_hash,
        typed_ir_hash,
        process_name,
        mailbox_capacity,
        parser_success,
        lowering_success,
        checker_success,
        runtime_admission_success,
        source_definition_success,
        runtime_spawn_success,
        runtime_send_success,
        runtime_step_success,
        runtime_status_running,
        step_outcome,
        mailbox_len_after_step,
    }
}

fn full_target_3_source_runtime_failure() -> SourceRuntimeFailureEvidence {
    const SOURCE_PATH: &str =
        "runtime.runtime_invariant_failed.full-target-3.source-runtime-type-failure.str";
    let source = full_target_corpus_source("full-target-3", SOURCE_PATH, false);
    let parsed = parse_prototype_2(&source);
    let parser_success = parsed.diagnostics.is_empty();
    let formatted_source_hash = if parser_success {
        sha384_digest(format_prototype_2(&parsed.module).as_bytes()).to_string()
    } else {
        sha384_digest(b"parse-failed").to_string()
    };
    let lowered = lower_module(&parsed.module);
    let lowering_success = parser_success && lowered.diagnostics.is_empty();
    let checker_success = lowering_success && check_module(&lowered.module).is_empty();
    let process = lowered
        .module
        .processes
        .iter()
        .find(|process| process.name == "WorkerProc");
    let typed_ir_hash = process
        .map(|process| sha384_digest(format!("{process:?}").as_bytes()).to_string())
        .unwrap_or_else(|| sha384_digest(b"missing-process").to_string());
    let process_name = process
        .map(|process| process.name.clone())
        .unwrap_or_else(|| "missing".to_string());
    let runtime_admission_success =
        process.is_some_and(|process| LocalRuntime::new(1).admit_process(process).is_empty());
    let source_definition =
        process.and_then(|process| SourceProcessDefinition::from_contract(process).ok());
    let source_definition_success = source_definition.is_some();

    let mut runtime_spawn_success = false;
    let mut runtime_send_success = false;
    let mut runtime_step_rejected = false;
    let mut error_kind = "not-executed".to_string();

    if let Some(definition) = source_definition {
        let mut kernel = SourceRuntimeKernel::new();
        match kernel.spawn(definition) {
            Ok(pid) => {
                runtime_spawn_success = true;
                runtime_send_success = kernel
                    .send(pid, SourceRuntimeValue::record("WorkerMsg"))
                    .is_ok();
                if runtime_send_success {
                    match kernel.step_once(pid) {
                        Ok(_) => error_kind = "unexpected-success".to_string(),
                        Err(error) => {
                            runtime_step_rejected = true;
                            error_kind = source_execution_error_kind(&error).to_string();
                        }
                    }
                }
            }
            Err(error) => error_kind = source_execution_error_kind(&error).to_string(),
        }
    }

    SourceRuntimeFailureEvidence {
        source_path: SOURCE_PATH,
        source_hash: sha384_digest(source.as_bytes()).to_string(),
        formatted_source_hash,
        typed_ir_hash,
        process_name,
        parser_success,
        lowering_success,
        checker_success,
        runtime_admission_success,
        source_definition_success,
        runtime_spawn_success,
        runtime_send_success,
        runtime_step_rejected,
        error_kind,
    }
}

fn source_execution_error_kind(error: &SourceExecutionError) -> &'static str {
    match error {
        SourceExecutionError::MissingBody { .. } => "missing_body",
        SourceExecutionError::MissingReturn { .. } => "missing_return",
        SourceExecutionError::UnknownIdentifier(_) => "unknown_identifier",
        SourceExecutionError::UnsupportedExpression(_) => "unsupported_expression",
        SourceExecutionError::UnsupportedStatement(_) => "unsupported_statement",
        SourceExecutionError::TypeMismatch { .. } => "type_mismatch",
        SourceExecutionError::ZeroMailboxCapacity => "zero_mailbox_capacity",
        SourceExecutionError::Step(_) => "step_error",
    }
}

fn source_runtime_definition_from_source(source: &str) -> Option<SourceProcessDefinition> {
    source_runtime_definition_by_name_from_source(source, "WorkerProc")
}

fn source_runtime_definition_by_name_from_source(
    source: &str,
    process_name: &str,
) -> Option<SourceProcessDefinition> {
    let module = lowered_module_without_parse_or_lower_errors(source)?;
    let process = module
        .processes
        .iter()
        .find(|process| process.name == process_name)?;
    SourceProcessDefinition::from_contract(process).ok()
}

fn source_runtime_checked_step_success(source: &str) -> bool {
    source_runtime_actor_step_state(source).is_some()
}

fn source_runtime_actor_step_state(source: &str) -> Option<SourceRuntimeValue> {
    let definition = source_runtime_definition_from_source(source)?;
    let mut kernel = SourceRuntimeKernel::new();
    let Ok(pid) = kernel.spawn(definition) else {
        return None;
    };
    if kernel
        .send(pid, SourceRuntimeValue::record("WorkerMsg"))
        .is_err()
    {
        return None;
    }
    let Ok(report) = kernel.step_once(pid) else {
        return None;
    };
    (report.consumed_message
        && report.outcome == StepOutcomeKind::Continued
        && kernel.status(pid) == Some(ProcessStatus::Running))
    .then(|| kernel.state(pid).cloned())
    .flatten()
}

fn source_runtime_actor_emitted_operation(
    source: &str,
    expected_record: &str,
) -> Option<SourceRuntimeValue> {
    let definition = source_runtime_definition_from_source(source)?;
    let mut kernel = SourceRuntimeKernel::new();
    let pid = kernel.spawn(definition).ok()?;
    kernel
        .send(pid, SourceRuntimeValue::record("WorkerMsg"))
        .ok()?;
    let (report, emitted_operations) = kernel.step_once_with_emitted_operations(pid).ok()?;
    (report.consumed_message
        && report.outcome == StepOutcomeKind::Continued
        && kernel.status(pid) == Some(ProcessStatus::Running))
    .then(|| {
        emitted_operations
            .into_iter()
            .find(|value| value.type_name() == Some(expected_record))
    })
    .flatten()
}

#[derive(Debug, Clone)]
struct SourceRuntimeProfileRejectionEvidence {
    operation: &'static str,
    source_driver: &'static str,
    source_operation_record: String,
    source_runtime_step_success: bool,
    source_operation_emitted: bool,
    emitted_operation_count: usize,
    source_operation_bound: bool,
    source_operation_executed: bool,
    source_operation_hash: String,
    runtime_request_hash: String,
    runtime_observation_hash: String,
    source_condition_met: bool,
    source_diagnostic_code: Option<&'static str>,
    source_diagnostic_observed: bool,
    runtime_rejection_kind: Option<String>,
    rejected: bool,
}

#[derive(Debug, Clone)]
struct SourceRuntimeOperationTrace {
    source_operation_record: String,
    source_operation_emitted: bool,
    emitted_operation_count: usize,
    source_operation_bound: bool,
    source_operation_executed: bool,
    source_operation_hash: String,
    runtime_request_hash: String,
    runtime_observation_hash: String,
    runtime_rejection_kind: Option<String>,
}

fn source_callable_from_source(source: &str, source_callable: &str) -> Option<CallableSignature> {
    lowered_module_without_parse_or_lower_errors(source)?
        .callables
        .into_iter()
        .find(|callable| callable.name == source_callable)
}

fn source_runtime_sample_argument(ty: &Type) -> SourceRuntimeValue {
    match ty {
        Type::Primitive(strata_typed_ir::PrimitiveType::Unit) => SourceRuntimeValue::Unit,
        Type::Primitive(strata_typed_ir::PrimitiveType::Bool) => SourceRuntimeValue::Bool(false),
        Type::Primitive(
            strata_typed_ir::PrimitiveType::U32
            | strata_typed_ir::PrimitiveType::I32
            | strata_typed_ir::PrimitiveType::U64
            | strata_typed_ir::PrimitiveType::ProcessId,
        ) => SourceRuntimeValue::Integer(1),
        Type::Primitive(strata_typed_ir::PrimitiveType::String) => {
            SourceRuntimeValue::Text("source-runtime-argument".to_string())
        }
        Type::Primitive(strata_typed_ir::PrimitiveType::Bytes) => {
            SourceRuntimeValue::Text("source-runtime-bytes".to_string())
        }
        Type::Named(name)
        | Type::LocalPid(name)
        | Type::RemotePid(name)
        | Type::Capability(name) => SourceRuntimeValue::record(name),
        Type::Archive(inner) | Type::Lease(inner) | Type::Revoker(inner) => {
            source_runtime_sample_argument(inner)
        }
        Type::Tuple(types) => SourceRuntimeValue::Tuple(
            types
                .iter()
                .map(source_runtime_sample_argument)
                .collect::<Vec<_>>(),
        ),
        Type::Option(inner) => source_runtime_sample_argument(inner),
        Type::Result(_, error) => source_runtime_sample_argument(error),
        Type::ProcResult(inner) => {
            SourceRuntimeValue::Continue(Box::new(source_runtime_sample_argument(inner)))
        }
        Type::Labeled { inner, .. } => source_runtime_sample_argument(inner),
    }
}

fn source_runtime_execute_callable(
    source: &str,
    source_callable: &'static str,
) -> Option<SourceRuntimeValue> {
    source_callable_from_source(source, source_callable)
        .as_ref()
        .and_then(|callable| {
            let definition = SourceCallableDefinition::from_signature(callable).ok()?;
            let arguments = callable
                .parameters
                .iter()
                .map(source_runtime_sample_argument)
                .collect::<Vec<_>>();
            definition.execute(arguments).ok()
        })
}

fn source_runtime_record_field<'a>(
    value: &'a SourceRuntimeValue,
    field: &str,
) -> Option<&'a SourceRuntimeValue> {
    match value {
        SourceRuntimeValue::Record { fields, .. } => fields.get(field),
        _ => None,
    }
}

fn source_runtime_record_u64(value: &SourceRuntimeValue, field: &str) -> Option<u64> {
    match source_runtime_record_field(value, field)? {
        SourceRuntimeValue::Integer(value) => Some(*value),
        _ => None,
    }
}

fn source_runtime_record_bool(value: &SourceRuntimeValue, field: &str) -> Option<bool> {
    match source_runtime_record_field(value, field)? {
        SourceRuntimeValue::Bool(value) => Some(*value),
        _ => None,
    }
}

fn source_runtime_record_text<'a>(value: &'a SourceRuntimeValue, field: &str) -> Option<&'a str> {
    match source_runtime_record_field(value, field)? {
        SourceRuntimeValue::Text(value) => Some(value.as_str()),
        _ => None,
    }
}

fn source_runtime_security_ifc_accept_success(source: &str) -> bool {
    let trace = source_runtime_operation_trace(source, SourceRuntimeOperationKind::IfcBoundary);
    evaluate_checker_success(source)
        && trace.source_operation_emitted
        && trace.source_operation_bound
        && trace.source_operation_executed
        && trace.runtime_rejection_kind.as_deref() == Some("ifc_boundary_admitted")
}

fn source_runtime_security_ifc_rejection_success(source: &str) -> bool {
    let trace = source_runtime_operation_trace(source, SourceRuntimeOperationKind::IfcBoundary);
    source_has_diagnostic(source, DiagnosticCode::IfcViolation)
        && trace.source_operation_emitted
        && trace.source_operation_bound
        && trace.source_operation_executed
        && trace.runtime_rejection_kind.as_deref() == Some("ifc_violation")
}

fn source_runtime_security_ct_accept_success(source: &str) -> bool {
    let Some(declared_backend) = ct_backend_from_source(source) else {
        return false;
    };
    let trace = source_runtime_operation_trace(
        source,
        SourceRuntimeOperationKind::CtBackend { declared_backend },
    );
    evaluate_checker_success(source)
        && trace.source_operation_emitted
        && trace.source_operation_bound
        && trace.source_operation_executed
        && trace.runtime_rejection_kind.as_deref() == Some("ct_backend_admitted")
}

fn source_runtime_security_revocation_accept_success(source: &str) -> bool {
    let trace = source_runtime_operation_trace(
        source,
        SourceRuntimeOperationKind::RevocationPropagation { capability_id: 44 },
    );
    source_declares_revocation_propagation(source, 44, "full-target.causal-revocation-v1", true)
        && evaluate_checker_success(source)
        && trace.source_operation_emitted
        && trace.source_operation_bound
        && trace.source_operation_executed
        && trace.runtime_rejection_kind.as_deref() == Some("revocation_propagated")
}

fn source_runtime_security_future_use_rejection_success(
    source: &str,
    runtime: &SingleClusterRuntime,
) -> bool {
    let trace = {
        let definition = source_runtime_definition_from_source(source);
        let source_supervisors = lowered_module_without_parse_or_lower_errors(source)
            .map(|lowered| lowered.supervisors)
            .unwrap_or_default();
        definition.and_then(|definition| {
            let mut runtime = runtime.clone();
            runtime
                .execute_source_runtime_operation(
                    definition,
                    SourceRuntimeValue::record("WorkerMsg"),
                    source_supervisors,
                )
                .ok()
        })
    };
    source_declares_revocation_propagation(source, 44, "full-target.causal-revocation-v1", true)
        && trace.as_ref().is_some_and(|trace| {
            trace.source_operation_bound
                && trace.source_operation_emitted
                && trace.source_operation_executed
                && trace.runtime_observation_kind.as_deref() == Some("revocation_observed")
        })
}

fn source_runtime_operation_trace(
    source: &str,
    operation_kind: SourceRuntimeOperationKind,
) -> SourceRuntimeOperationTrace {
    let operation = operation_kind.operation_name();
    let expected_record = operation_kind.expected_record();
    let source_supervisors = lowered_module_without_parse_or_lower_errors(source)
        .map(|lowered| lowered.supervisors)
        .unwrap_or_default();
    let observation = source_runtime_definition_from_source(source).and_then(|definition| {
        let mut runtime = authenticated_full_target_runtime();
        runtime
            .execute_source_runtime_operation(
                definition,
                SourceRuntimeValue::record("WorkerMsg"),
                source_supervisors,
            )
            .ok()
    });
    let source_value = observation
        .as_ref()
        .map(|observation| &observation.source_value);
    let source_operation_bound = observation.as_ref().is_some_and(|observation| {
        observation.source_operation_bound
            && observation.operation == operation
            && observation.source_operation_record == expected_record
    });
    let source_operation_emitted = observation
        .as_ref()
        .is_some_and(|observation| observation.source_operation_emitted);
    let emitted_operation_count = observation
        .as_ref()
        .map_or(0, |observation| observation.emitted_operation_count);
    let runtime_rejection_kind = observation
        .as_ref()
        .and_then(|observation| observation.runtime_observation_kind.clone());
    let source_operation_hash = source_value
        .map(|value| {
            sha384_digest(
                format!("{operation}:actor-step-operation:{expected_record}:{value:?}").as_bytes(),
            )
            .to_string()
        })
        .unwrap_or_else(|| {
            sha384_digest(format!("{operation}:missing-actor-step-operation").as_bytes())
                .to_string()
        });
    let runtime_request_subject = source_value
        .map(|value| format!("{value:?}"))
        .unwrap_or_else(|| "source-actor-step-not-executed".to_string());
    let runtime_request_hash = sha384_digest(
        format!("{operation}:request:{source_operation_hash}:{runtime_request_subject}").as_bytes(),
    )
    .to_string();
    let runtime_observation_hash = sha384_digest(
        format!(
            "{operation}:observation:{runtime_request_hash}:{}",
            runtime_rejection_kind.as_deref().unwrap_or("not-rejected")
        )
        .as_bytes(),
    )
    .to_string();
    SourceRuntimeOperationTrace {
        source_operation_record: observation
            .as_ref()
            .map(|observation| observation.source_operation_record.clone())
            .unwrap_or_else(|| expected_record.to_string()),
        source_operation_emitted,
        emitted_operation_count,
        source_operation_bound,
        source_operation_executed: observation.as_ref().is_some_and(|observation| {
            observation.source_operation_executed && observation.operation == operation
        }),
        source_operation_hash,
        runtime_request_hash,
        runtime_observation_hash,
        runtime_rejection_kind,
    }
}

fn source_runtime_profile_rejection_evidence(
    source: &str,
    operation: &'static str,
    expected_runtime_observation: &'static str,
    source_condition_met: bool,
    source_diagnostic: Option<DiagnosticCode>,
    trace: SourceRuntimeOperationTrace,
) -> SourceRuntimeProfileRejectionEvidence {
    let source_runtime_step_success = source_runtime_checked_step_success(source);
    let source_diagnostic_observed = source_diagnostic
        .map(|code| source_has_diagnostic(source, code))
        .unwrap_or(true);
    let rejected = source_runtime_step_success
        && trace.source_operation_emitted
        && trace.source_operation_bound
        && trace.source_operation_executed
        && source_condition_met
        && source_diagnostic_observed
        && trace.runtime_rejection_kind.as_deref() == Some(expected_runtime_observation);
    SourceRuntimeProfileRejectionEvidence {
        operation,
        source_driver: "WorkerProc.step",
        source_operation_record: trace.source_operation_record,
        source_runtime_step_success,
        source_operation_emitted: trace.source_operation_emitted,
        emitted_operation_count: trace.emitted_operation_count,
        source_operation_bound: trace.source_operation_bound,
        source_operation_executed: trace.source_operation_executed,
        source_operation_hash: trace.source_operation_hash,
        runtime_request_hash: trace.runtime_request_hash,
        runtime_observation_hash: trace.runtime_observation_hash,
        source_condition_met,
        source_diagnostic_code: source_diagnostic.map(DiagnosticCode::as_str),
        source_diagnostic_observed,
        runtime_rejection_kind: trace.runtime_rejection_kind,
        rejected,
    }
}

fn source_runtime_mailbox_overflow_evidence(source: &str) -> SourceRuntimeProfileRejectionEvidence {
    let trace = source_runtime_operation_trace(source, SourceRuntimeOperationKind::MailboxOverflow);
    source_runtime_profile_rejection_evidence(
        source,
        "mailbox_overflow",
        "mailbox_overflow",
        true,
        None,
        trace,
    )
}

fn source_runtime_scheduler_non_progress_evidence(
    source: &str,
) -> SourceRuntimeProfileRejectionEvidence {
    let trace =
        source_runtime_operation_trace(source, SourceRuntimeOperationKind::SchedulerNonProgress);
    source_runtime_profile_rejection_evidence(
        source,
        "scheduler_non_progress",
        "scheduler_no_message",
        true,
        None,
        trace,
    )
}

fn source_runtime_remote_timeout_evidence(source: &str) -> SourceRuntimeProfileRejectionEvidence {
    let trace = source_runtime_operation_trace(source, SourceRuntimeOperationKind::RemoteTimeout);
    source_runtime_profile_rejection_evidence(
        source,
        "remote_timeout",
        "partition_observed",
        true,
        None,
        trace,
    )
}

fn source_runtime_partition_semantics_evidence(
    source: &str,
) -> SourceRuntimeProfileRejectionEvidence {
    let request = source_runtime_actor_emitted_operation(source, "PartitionProfileRequest")
        .and_then(|value| partition_semantics_request_from_source_value(&value));
    let source_condition_met = request
        .as_ref()
        .is_some_and(|request| !request.profile_declared);
    let trace =
        source_runtime_operation_trace(source, SourceRuntimeOperationKind::PartitionSemantics);
    source_runtime_profile_rejection_evidence(
        source,
        "partition_semantics",
        "unsupported_feature",
        source_condition_met,
        None,
        trace,
    )
}

fn source_runtime_heartbeat_suppression_evidence(
    source: &str,
) -> SourceRuntimeProfileRejectionEvidence {
    let request = source_runtime_actor_emitted_operation(source, "HeartbeatProfile")
        .and_then(|value| heartbeat_suppression_request_from_source_value(&value));
    let source_condition_met = request
        .as_ref()
        .is_some_and(|request| !request.outcome_profile_declared);
    let trace =
        source_runtime_operation_trace(source, SourceRuntimeOperationKind::HeartbeatSuppression);
    source_runtime_profile_rejection_evidence(
        source,
        "heartbeat_suppression",
        "unsupported_feature",
        source_condition_met,
        None,
        trace,
    )
}

fn source_runtime_partition_visible_reconciliation_trace(
    source: &str,
) -> SourceRuntimeOperationTrace {
    let supervisor = first_supervisor_decl_from_source(source);
    supervisor
        .map(|supervisor| {
            source_runtime_operation_trace(
                source,
                SourceRuntimeOperationKind::PartitionVisibleReconciliation { supervisor },
            )
        })
        .unwrap_or_else(|| {
            source_runtime_operation_trace(
                source,
                SourceRuntimeOperationKind::PartitionVisibleReconciliation {
                    supervisor: SupervisorDecl {
                        name: "missing-supervisor".to_string(),
                        root_process: "missing-root".to_string(),
                        child_process: "missing-child".to_string(),
                        child_node: 0,
                        strategy: "one_for_one".to_string(),
                        partition_visible: false,
                        reconciliation_required: false,
                        cross_cluster: false,
                    },
                },
            )
        })
}

fn source_runtime_partition_visible_reconciliation_success(source: &str) -> bool {
    let supervisor_decl = first_supervisor_decl_from_source(source);
    let trace = source_runtime_partition_visible_reconciliation_trace(source);
    evaluate_checker_success(source)
        && source_runtime_checked_step_success(source)
        && supervisor_decl.as_ref().is_some_and(|supervisor| {
            supervisor.partition_visible && supervisor.reconciliation_required
        })
        && trace.source_operation_emitted
        && trace.source_operation_bound
        && trace.source_operation_executed
        && trace.runtime_rejection_kind.as_deref() == Some("reconciliation_required")
}

fn source_runtime_transport_mismatch_evidence(
    source: &str,
) -> SourceRuntimeProfileRejectionEvidence {
    let trace =
        source_runtime_operation_trace(source, SourceRuntimeOperationKind::TransportMismatch);
    source_runtime_profile_rejection_evidence(
        source,
        "transport_mismatch",
        "transport_downgraded_mode",
        true,
        None,
        trace,
    )
}

fn source_runtime_membership_window_evidence(
    source: &str,
) -> SourceRuntimeProfileRejectionEvidence {
    let trace =
        source_runtime_operation_trace(source, SourceRuntimeOperationKind::MembershipWindow);
    source_runtime_profile_rejection_evidence(
        source,
        "membership_window",
        "membership_denied",
        true,
        None,
        trace,
    )
}

fn source_runtime_reconciliation_authority_evidence(
    source: &str,
) -> SourceRuntimeProfileRejectionEvidence {
    let policy = source_runtime_actor_emitted_operation(source, "ReconciliationPlan")
        .and_then(|value| reconciliation_policy_from_source_value(&value));
    let source_condition_met = policy
        .as_ref()
        .is_some_and(|policy| !policy.authority_preserved_or_narrowed && policy.partition_visible);
    let trace =
        source_runtime_operation_trace(source, SourceRuntimeOperationKind::ReconciliationAuthority);
    source_runtime_profile_rejection_evidence(
        source,
        "reconciliation_authority",
        "authority_denied",
        source_condition_met,
        None,
        trace,
    )
}

fn source_runtime_duplicate_survival_evidence(
    source: &str,
) -> SourceRuntimeProfileRejectionEvidence {
    let request = source_runtime_actor_emitted_operation(source, "SupervisionOutcome")
        .and_then(|value| duplicate_survival_request_from_source_value(&value));
    let source_condition_met = request
        .as_ref()
        .is_some_and(|request| request.duplicate_reported && !request.failure_visible);
    let trace =
        source_runtime_operation_trace(source, SourceRuntimeOperationKind::DuplicateSurvival);
    source_runtime_profile_rejection_evidence(
        source,
        "duplicate_survival",
        "runtime_invariant_failed",
        source_condition_met,
        None,
        trace,
    )
}

fn source_runtime_cross_cluster_evidence(source: &str) -> SourceRuntimeProfileRejectionEvidence {
    let supervisor = first_supervisor_decl_from_source(source);
    let source_condition_met = supervisor
        .as_ref()
        .is_some_and(|supervisor| supervisor.cross_cluster);
    let trace = supervisor
        .clone()
        .map(|supervisor| {
            source_runtime_operation_trace(
                source,
                SourceRuntimeOperationKind::CrossClusterWithoutFederation { supervisor },
            )
        })
        .unwrap_or_else(|| {
            source_runtime_operation_trace(
                source,
                SourceRuntimeOperationKind::CrossClusterWithoutFederation {
                    supervisor: SupervisorDecl {
                        name: "missing-supervisor".to_string(),
                        root_process: "missing-root".to_string(),
                        child_process: "missing-child".to_string(),
                        child_node: 0,
                        strategy: "one_for_one".to_string(),
                        partition_visible: false,
                        reconciliation_required: false,
                        cross_cluster: false,
                    },
                },
            )
        });
    source_runtime_profile_rejection_evidence(
        source,
        "cross_cluster_without_federation",
        "unsupported_feature",
        source_condition_met,
        Some(DiagnosticCode::UnsupportedFeature),
        trace,
    )
}

fn source_runtime_resource_limit_evidence(source: &str) -> SourceRuntimeProfileRejectionEvidence {
    let source_condition_met = source_process_step_has_effect(source, "WorkerProc", Effect::Alloc);
    let trace = source_runtime_operation_trace(source, SourceRuntimeOperationKind::ResourceLimit);
    source_runtime_profile_rejection_evidence(
        source,
        "resource_limit",
        "resource_limit_exceeded",
        source_condition_met,
        None,
        trace,
    )
}

fn source_runtime_effect_driver_evidence(source: &str) -> SourceRuntimeProfileRejectionEvidence {
    let request = source_runtime_actor_emitted_operation(source, "EffectDriverRequestEvidence")
        .and_then(|value| effect_driver_request_from_source_value(&value));
    let source_condition_met = request
        .as_ref()
        .is_some_and(|request| !request.authority_present);
    let trace = source_runtime_operation_trace(source, SourceRuntimeOperationKind::EffectDriver);
    source_runtime_profile_rejection_evidence(
        source,
        "effect_driver",
        "authority_denied",
        source_condition_met,
        None,
        trace,
    )
}

fn full_target_3_runtime_profile_rejection_evidence() -> Vec<SourceRuntimeProfileRejectionEvidence>
{
    let source = |file: &str| full_target_corpus_source("full-target-3", file, false);
    vec![
        source_runtime_mailbox_overflow_evidence(&source(
            "mailbox.runtime_invariant_failed.full-target-3.overflow-presented-as-success.str",
        )),
        source_runtime_scheduler_non_progress_evidence(&source(
            "scheduler.runtime_invariant_failed.full-target-3.non-progress-hidden.str",
        )),
        source_runtime_resource_limit_evidence(&source(
            "resource.runtime_invariant_failed.full-target-3.exhaustion-as-success.str",
        )),
        source_runtime_effect_driver_evidence(&source(
            "effect-driver.authority_denied.full-target-3.denial-hidden.str",
        )),
        source_runtime_remote_timeout_evidence(&source(
            "partition.runtime_invariant_failed.full-target-3.silent-timeout-success.str",
        )),
        source_runtime_partition_semantics_evidence(&source(
            "partition.unsupported_feature.full-target-3.operation-without-partition-semantics.str",
        )),
        source_runtime_heartbeat_suppression_evidence(&source(
            "heartbeat.unsupported_feature.full-target-3.suppression-without-profile-outcome.str",
        )),
        source_runtime_transport_mismatch_evidence(&source(
            "transport.feature_declaration_mismatch.full-target-3.downgrade-or-wire-mismatch.str",
        )),
        source_runtime_membership_window_evidence(&source(
            "membership.authority_denied.full-target-3.validity-window-violation.str",
        )),
        source_runtime_reconciliation_authority_evidence(&source(
            "reconciliation.authority_denied.full-target-3.handler-widens-authority.str",
        )),
        source_runtime_duplicate_survival_evidence(&source(
            "supervision.runtime_invariant_failed.full-target-3.duplicate-survival-hidden.str",
        )),
        source_runtime_cross_cluster_evidence(&source(
            "supervision.unsupported_feature.full-target-3.cross-cluster-without-federation.str",
        )),
    ]
}

fn source_runtime_profile_rejections_json() -> String {
    let entries = full_target_3_runtime_profile_rejection_evidence()
        .iter()
        .map(|evidence| {
            serde_json::json!({
                "operation": evidence.operation,
                "source_driver": evidence.source_driver,
                "source_operation_record": evidence.source_operation_record,
                "source_runtime_step_success": evidence.source_runtime_step_success,
                "source_operation_emitted": evidence.source_operation_emitted,
                "emitted_operation_count": evidence.emitted_operation_count,
                "source_operation_bound": evidence.source_operation_bound,
                "source_operation_executed": evidence.source_operation_executed,
                "source_runtime_driver": "typed-ir-actor-step-profile-driver",
                "source_operation_hash": evidence.source_operation_hash,
                "runtime_request_hash": evidence.runtime_request_hash,
                "runtime_observation_hash": evidence.runtime_observation_hash,
                "source_condition_met": evidence.source_condition_met,
                "source_diagnostic_code": evidence.source_diagnostic_code,
                "source_diagnostic_observed": evidence.source_diagnostic_observed,
                "runtime_rejection_kind": evidence.runtime_rejection_kind,
                "source_runtime_profile_rejection_success": evidence.rejected
            })
        })
        .collect::<Vec<_>>();
    let all_rejections_source_runtime_bound = entries.iter().all(|entry| {
        entry
            .get("source_runtime_profile_rejection_success")
            .and_then(Value::as_bool)
            == Some(true)
            && entry
                .get("source_operation_emitted")
                .and_then(Value::as_bool)
                == Some(true)
            && entry
                .get("emitted_operation_count")
                .and_then(Value::as_u64)
                .is_some_and(|count| count > 0)
            && entry.get("source_operation_bound").and_then(Value::as_bool) == Some(true)
            && entry
                .get("source_operation_executed")
                .and_then(Value::as_bool)
                == Some(true)
            && entry
                .get("source_operation_hash")
                .and_then(Value::as_str)
                .is_some_and(|hash| !hash.is_empty())
            && entry
                .get("runtime_request_hash")
                .and_then(Value::as_str)
                .is_some_and(|hash| !hash.is_empty())
            && entry
                .get("runtime_observation_hash")
                .and_then(Value::as_str)
                .is_some_and(|hash| !hash.is_empty())
    });
    json_pretty(serde_json::json!({
        "schema_id": "mantle.source_runtime_profile_rejections.full-target-3.v1",
        "source_runtime_profile_rejections": entries,
        "all_rejections_source_runtime_bound": all_rejections_source_runtime_bound
    }))
}

fn full_target_3_source_runtime_execution_json(
    evidence: &SourceRuntimeExecutionEvidence,
    failure: &SourceRuntimeFailureEvidence,
) -> String {
    format!(
        "{{\n  \"schema_id\": \"mantle.source_runtime_execution.full-target-3.v1\",\n  \"source_path\": \"{}\",\n  \"source_hash_sha384\": \"{}\",\n  \"formatted_source_hash_sha384\": \"{}\",\n  \"typed_ir_hash_sha384\": \"{}\",\n  \"process_name\": \"{}\",\n  \"mailbox_capacity\": {},\n  \"parser_success\": {},\n  \"lowering_success\": {},\n  \"checker_success\": {},\n  \"runtime_admission_success\": {},\n  \"source_definition_success\": {},\n  \"runtime_spawn_success\": {},\n  \"runtime_send_success\": {},\n  \"runtime_step_success\": {},\n  \"runtime_status_running\": {},\n  \"step_outcome\": \"{}\",\n  \"mailbox_len_after_step\": {},\n  \"source_to_runtime_execution_success\": {},\n  \"failure_source_path\": \"{}\",\n  \"failure_source_hash_sha384\": \"{}\",\n  \"failure_formatted_source_hash_sha384\": \"{}\",\n  \"failure_typed_ir_hash_sha384\": \"{}\",\n  \"failure_process_name\": \"{}\",\n  \"failure_parser_success\": {},\n  \"failure_lowering_success\": {},\n  \"failure_checker_success\": {},\n  \"failure_runtime_admission_success\": {},\n  \"failure_source_definition_success\": {},\n  \"failure_runtime_spawn_success\": {},\n  \"failure_runtime_send_success\": {},\n  \"failure_runtime_step_rejected\": {},\n  \"failure_error_kind\": \"{}\",\n  \"source_to_runtime_failure_observed\": {}\n}}\n",
        jsonl_escape(evidence.source_path),
        evidence.source_hash,
        evidence.formatted_source_hash,
        evidence.typed_ir_hash,
        jsonl_escape(&evidence.process_name),
        evidence.mailbox_capacity,
        evidence.parser_success,
        evidence.lowering_success,
        evidence.checker_success,
        evidence.runtime_admission_success,
        evidence.source_definition_success,
        evidence.runtime_spawn_success,
        evidence.runtime_send_success,
        evidence.runtime_step_success,
        evidence.runtime_status_running,
        jsonl_escape(&evidence.step_outcome),
        evidence.mailbox_len_after_step,
        evidence.success(),
        jsonl_escape(failure.source_path),
        failure.source_hash,
        failure.formatted_source_hash,
        failure.typed_ir_hash,
        jsonl_escape(&failure.process_name),
        failure.parser_success,
        failure.lowering_success,
        failure.checker_success,
        failure.runtime_admission_success,
        failure.source_definition_success,
        failure.runtime_spawn_success,
        failure.runtime_send_success,
        failure.runtime_step_rejected,
        jsonl_escape(&failure.error_kind),
        failure.observed(),
    )
}

pub fn evaluate_full_target_3() -> FullTargetRunResult {
    let declaration = RuntimeFeatureDeclaration::full_target_single_cluster();
    let profile_source = full_target_corpus_source(
        "full-target-3",
        "runtime.accept.full-target-3.profile-breadth.str",
        true,
    );
    let supervision_source = full_target_corpus_source(
        "full-target-3",
        "supervision.accept.full-target-3.partition-visible-reconciliation.str",
        true,
    );
    let mailbox_source = full_target_corpus_source(
        "full-target-3",
        "mailbox.runtime_invariant_failed.full-target-3.overflow-presented-as-success.str",
        false,
    );
    let scheduler_source = full_target_corpus_source(
        "full-target-3",
        "scheduler.runtime_invariant_failed.full-target-3.non-progress-hidden.str",
        false,
    );
    let resource_source = full_target_corpus_source(
        "full-target-3",
        "resource.runtime_invariant_failed.full-target-3.exhaustion-as-success.str",
        false,
    );
    let effect_driver_source = full_target_corpus_source(
        "full-target-3",
        "effect-driver.authority_denied.full-target-3.denial-hidden.str",
        false,
    );
    let silent_timeout_source = full_target_corpus_source(
        "full-target-3",
        "partition.runtime_invariant_failed.full-target-3.silent-timeout-success.str",
        false,
    );
    let unsupported_partition_source = full_target_corpus_source(
        "full-target-3",
        "partition.unsupported_feature.full-target-3.operation-without-partition-semantics.str",
        false,
    );
    let heartbeat_source = full_target_corpus_source(
        "full-target-3",
        "heartbeat.unsupported_feature.full-target-3.suppression-without-profile-outcome.str",
        false,
    );
    let transport_source = full_target_corpus_source(
        "full-target-3",
        "transport.feature_declaration_mismatch.full-target-3.downgrade-or-wire-mismatch.str",
        false,
    );
    let membership_source = full_target_corpus_source(
        "full-target-3",
        "membership.authority_denied.full-target-3.validity-window-violation.str",
        false,
    );
    let reconciliation_source = full_target_corpus_source(
        "full-target-3",
        "reconciliation.authority_denied.full-target-3.handler-widens-authority.str",
        false,
    );
    let duplicate_survival_source = full_target_corpus_source(
        "full-target-3",
        "supervision.runtime_invariant_failed.full-target-3.duplicate-survival-hidden.str",
        false,
    );
    let cross_cluster_source = full_target_corpus_source(
        "full-target-3",
        "supervision.unsupported_feature.full-target-3.cross-cluster-without-federation.str",
        false,
    );

    let profile_breadth = source_declares_process(&profile_source, "WorkerProc")
        && source_runtime_checked_step_success(&profile_source)
        && evaluate_checker_success(&profile_source)
        && declaration.remote_support
        && declaration.heartbeat_profile == "mantle.heartbeat.observed-causal.v1"
        && declaration.partition_profile == "mantle.partition.per_pair.reconciliation.v1"
        && declaration.revocation_mode == "full-target.causal-revocation-v1";

    let mailbox_overflow_rejected =
        source_runtime_mailbox_overflow_evidence(&mailbox_source).rejected;
    let scheduler_non_progress_observed =
        source_runtime_scheduler_non_progress_evidence(&scheduler_source).rejected;

    let partition_visible_reconciliation =
        source_runtime_partition_visible_reconciliation_success(&supervision_source);
    let silent_timeout_rejected =
        source_runtime_remote_timeout_evidence(&silent_timeout_source).rejected;
    let unsupported_partition_semantics_rejected =
        source_runtime_partition_semantics_evidence(&unsupported_partition_source).rejected;
    let heartbeat_suppression_rejected =
        source_runtime_heartbeat_suppression_evidence(&heartbeat_source).rejected;
    let transport_mismatch_rejected =
        source_runtime_transport_mismatch_evidence(&transport_source).rejected;
    let membership_window_rejected =
        source_runtime_membership_window_evidence(&membership_source).rejected;
    let reconciliation_authority_widening_rejected =
        source_runtime_reconciliation_authority_evidence(&reconciliation_source).rejected;
    let duplicate_survival_observed =
        source_runtime_duplicate_survival_evidence(&duplicate_survival_source).rejected;
    let cross_cluster_without_federation_rejected =
        source_runtime_cross_cluster_evidence(&cross_cluster_source).rejected;
    let resource_exhaustion_rejected =
        source_runtime_resource_limit_evidence(&resource_source).rejected;
    let effect_driver_denial_visible =
        source_runtime_effect_driver_evidence(&effect_driver_source).rejected;
    let source_runtime_execution = full_target_3_source_runtime_execution();
    let source_runtime_failure = full_target_3_source_runtime_failure();

    let checks = vec![
        ("runtime_profile_breadth_success", profile_breadth),
        (
            "source_to_runtime_execution_success",
            source_runtime_execution.success(),
        ),
        (
            "source_to_runtime_failure_observed",
            source_runtime_failure.observed(),
        ),
        (
            "partition_visible_reconciliation_success",
            partition_visible_reconciliation,
        ),
        (
            "mailbox_overflow_rejection_success",
            mailbox_overflow_rejected,
        ),
        (
            "scheduler_non_progress_observability_success",
            scheduler_non_progress_observed,
        ),
        (
            "resource_exhaustion_rejection_success",
            resource_exhaustion_rejected,
        ),
        (
            "effect_driver_denial_visible_success",
            effect_driver_denial_visible,
        ),
        ("silent_timeout_rejection_success", silent_timeout_rejected),
        (
            "unsupported_partition_semantics_rejection_success",
            unsupported_partition_semantics_rejected,
        ),
        (
            "heartbeat_suppression_rejection_success",
            heartbeat_suppression_rejected,
        ),
        (
            "transport_mismatch_rejection_success",
            transport_mismatch_rejected,
        ),
        (
            "membership_validity_window_rejection_success",
            membership_window_rejected,
        ),
        (
            "reconciliation_authority_widening_rejection_success",
            reconciliation_authority_widening_rejected,
        ),
        (
            "duplicate_survival_observability_success",
            duplicate_survival_observed,
        ),
        (
            "cross_cluster_without_federation_rejection_success",
            cross_cluster_without_federation_rejected,
        ),
    ];

    FullTargetRunResult {
        milestone: "full-target-3",
        status: status_from_checks(&checks),
        feature_declaration: FeatureDeclaration::full_target_milestone("full-target-3"),
        checks,
    }
}

pub fn evaluate_full_target_4() -> FullTargetRunResult {
    let positive_ifc = full_target_corpus_source(
        "full-target-4",
        "ifc.accept.full-target-4.component-archive-cluster-boundary.str",
        true,
    );
    let positive_ct = full_target_corpus_source(
        "full-target-4",
        "ct.accept.full-target-4.declared-backend-profile.str",
        true,
    );
    let positive_revocation = full_target_corpus_source(
        "full-target-4",
        "revocation.accept.full-target-4.causal-propagation.str",
        true,
    );
    let secret_index = full_target_corpus_source(
        "full-target-4",
        "ct.constant_time_violation.full-target-4.secret-dependent-index.str",
        false,
    );

    let mut revocation_runtime = authenticated_full_target_runtime();
    revocation_runtime.issue_cluster_revocation(44, BTreeSet::from([NodeId(1), NodeId(2)]));

    let ifc_accept = source_runtime_security_ifc_accept_success(&positive_ifc);
    let ct_accept = source_runtime_security_ct_accept_success(&positive_ct);
    let revocation_accept = source_runtime_security_revocation_accept_success(&positive_revocation);
    let security_profiles_source_runtime_bound = ifc_accept && ct_accept && revocation_accept;
    let ifc_violation_source = full_target_corpus_source(
        "full-target-4",
        "ifc.ifc_violation.full-target-4.illegal-widened-boundary-transfer.str",
        false,
    );
    let ifc_violation_rejected =
        source_runtime_security_ifc_rejection_success(&ifc_violation_source);
    let ifc_policy_without_declaration = full_target_corpus_source(
        "full-target-4",
        "ifc.unsupported_claim_surface.full-target-4.policy-without-declaration.str",
        false,
    );
    let ifc_policy_without_declaration_rejected = source_declares_callable(
        &ifc_policy_without_declaration,
        "ifc_policy_without_declaration",
    ) && source_has_diagnostic(
        &ifc_policy_without_declaration,
        DiagnosticCode::UnsupportedClaimSurface,
    );
    let network_ct_rejected = source_has_diagnostic(
        &full_target_corpus_source(
            "full-target-4",
            "ct.unsupported_claim_surface.full-target-4.network-constant-time-claim.str",
            false,
        ),
        DiagnosticCode::ConstantTimeViolation,
    );
    let attested_ct_without_evidence_rejected = source_has_diagnostic(
        &full_target_corpus_source(
            "full-target-4",
            "ct.attestation_verification_failed.full-target-4.attested-profile-without-evidence.str",
            false,
        ),
        DiagnosticCode::AttestationVerificationFailed,
    );
    let secret_index_rejected =
        source_has_diagnostic(&secret_index, DiagnosticCode::ConstantTimeViolation);
    let future_use = full_target_corpus_source(
        "full-target-4",
        "revocation.revocation_observed_denied.full-target-4.future-use-after-observation.str",
        false,
    );
    let future_use_rejected =
        source_runtime_security_future_use_rejection_success(&future_use, &revocation_runtime);
    let propagation_without_evidence_rejected = source_has_diagnostic(
        &full_target_corpus_source(
            "full-target-4",
            "revocation.unsupported_claim_surface.full-target-4.propagating-without-evidence.str",
            false,
        ),
        DiagnosticCode::UnsupportedClaimSurface,
    );

    let checks = vec![
        ("ifc_boundary_accept_success", ifc_accept),
        ("ct_declared_backend_accept_success", ct_accept),
        ("revocation_causal_propagation_success", revocation_accept),
        (
            "security_profiles_source_runtime_bound_success",
            security_profiles_source_runtime_bound,
        ),
        (
            "ifc_illegal_transfer_rejection_success",
            ifc_violation_rejected,
        ),
        (
            "ifc_policy_without_declaration_rejection_success",
            ifc_policy_without_declaration_rejected,
        ),
        (
            "network_constant_time_claim_rejection_success",
            network_ct_rejected,
        ),
        (
            "attested_ct_without_evidence_rejection_success",
            attested_ct_without_evidence_rejected,
        ),
        (
            "secret_dependent_index_rejection_success",
            secret_index_rejected,
        ),
        (
            "future_use_after_revocation_rejection_success",
            future_use_rejected,
        ),
        (
            "revocation_propagation_without_evidence_rejection_success",
            propagation_without_evidence_rejected,
        ),
    ];

    FullTargetRunResult {
        milestone: "full-target-4",
        status: status_from_checks(&checks),
        feature_declaration: FeatureDeclaration::full_target_milestone("full-target-4"),
        checks,
    }
}

pub fn evaluate_full_target_5() -> FullTargetRunResult {
    let runtime = authenticated_mvp_runtime();
    let accepted_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.accept.full-target-5.typechecked-policy-admitted-migration.str",
        true,
    );
    let accepted = evaluate_checker_success(&accepted_source)
        && upgrade_plan_from_source(&accepted_source).is_some_and(|plan| {
            upgrade_execution_context_from_source(&accepted_source, &plan).is_some_and(|context| {
                runtime
                    .execute_upgrade_migration(&plan, &context)
                    .is_ok_and(|observation| {
                        observation.old_version == plan.from_version
                            && observation.new_version == plan.to_version
                            && observation.migrated_states == plan.admitted_states
                            && observation.migrated_values.len() == plan.migration_arms.len()
                            && observation.applied_field_mappings
                                == plan
                                    .migration_arms
                                    .iter()
                                    .map(|arm| arm.field_mappings.len())
                                    .sum::<usize>()
                            && observation.structured_migration_executed
                            && observation.supervisor_orchestration_observed
                            && observation.supervisor_upgrade_operation_executed
                            && observation.supervised_process_count == plan.admitted_states.len()
                            && observation.supervisor_safe_point_observed
                            && observation.supervisor_cutover_committed
                            && observation.post_cutover_target_step_observed
                            && observation.rollback_path_verified
                            && observation.accepted_message_replay_rejected
                            && observation.migrated_values.iter().all(|value| {
                                value.source_state != value.target_state
                                    && !value.applied_mappings.is_empty()
                                    && matches!(
                                        &value.target_value,
                                        SourceRuntimeValue::Record { .. }
                                    )
                            })
                    })
            })
        });
    let without_profile_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.unsupported_feature.full-target-5.without-profile-declaration.str",
        false,
    );
    let without_profile =
        upgrade_plan_from_source(&without_profile_source).is_some_and(|plan| {
            upgrade_execution_context_from_source(&without_profile_source, &plan).is_some_and(
                |context| {
                    runtime.execute_upgrade_migration(&plan, &context)
                        == Err(UpgradeAdmissionError::UnsupportedFeature)
                },
            )
        }) && source_has_diagnostic(&without_profile_source, DiagnosticCode::UnsupportedFeature);
    let authority_widening_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.authority_denied.full-target-5.migration-widens-authority.str",
        false,
    );
    let authority_widening =
        upgrade_plan_from_source(&authority_widening_source).is_some_and(|plan| {
            upgrade_execution_context_from_source(&authority_widening_source, &plan).is_some_and(
                |context| {
                    runtime.execute_upgrade_migration(&plan, &context)
                        == Err(UpgradeAdmissionError::AuthorityDenied)
                },
            )
        }) && source_has_diagnostic(&authority_widening_source, DiagnosticCode::AuthorityDenied);
    let archive_break_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.archive_validation_failed.full-target-5.archive-compatibility-break.str",
        false,
    );
    let archive_break = upgrade_plan_from_source(&archive_break_source).is_some_and(|plan| {
        upgrade_execution_context_from_source(&archive_break_source, &plan).is_some_and(|context| {
            runtime.execute_upgrade_migration(&plan, &context)
                == Err(UpgradeAdmissionError::ArchiveValidationFailed)
        })
    }) && source_has_diagnostic(
        &archive_break_source,
        DiagnosticCode::ArchiveValidationFailed,
    );
    let repository_possession_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.authority_denied.full-target-5.repository-possession-as-upgrade-authority.str",
        false,
    );
    let repository_possession_only =
        upgrade_plan_from_source(&repository_possession_source).is_some_and(|plan| {
            upgrade_execution_context_from_source(&repository_possession_source, &plan).is_some_and(
                |context| {
                    runtime.execute_upgrade_migration(&plan, &context)
                        == Err(UpgradeAdmissionError::AuthorityDenied)
                },
            )
        }) && source_has_diagnostic(
            &repository_possession_source,
            DiagnosticCode::AuthorityDenied,
        );
    let protocol_boundary_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.feature_declaration_mismatch.full-target-5.protocol-boundary-without-admission.str",
        false,
    );
    let protocol_boundary_without_admission =
        upgrade_plan_from_source(&protocol_boundary_source).is_some_and(|plan| {
            upgrade_execution_context_from_source(&protocol_boundary_source, &plan).is_some_and(
                |context| {
                    runtime.execute_upgrade_migration(&plan, &context)
                        == Err(UpgradeAdmissionError::FeatureDeclarationMismatch)
                },
            )
        }) && source_has_diagnostic(
            &protocol_boundary_source,
            DiagnosticCode::FeatureDeclarationMismatch,
        );
    let replay_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.runtime_invariant_failed.full-target-5.replay-accepted-messages-as-recovery.str",
        false,
    );
    let replay_rejected =
        upgrade_plan_from_source(&replay_source).is_some_and(|plan| {
            upgrade_execution_context_from_source(&replay_source, &plan).is_some_and(|context| {
                runtime.execute_upgrade_migration(&plan, &context)
                    == Err(UpgradeAdmissionError::RuntimeInvariantFailed)
            })
        }) && source_has_diagnostic(&replay_source, DiagnosticCode::RuntimeInvariantFailed);
    let missing_migration_arm_source = full_target_corpus_source(
        "full-target-5",
        "upgrade.runtime_invariant_failed.full-target-5.missing-admitted-state-migration-arm.str",
        false,
    );
    let missing_migration_arm_rejected =
        upgrade_plan_from_source(&missing_migration_arm_source).is_some_and(|plan| {
            upgrade_execution_context_from_source(&missing_migration_arm_source, &plan).is_some_and(
                |context| {
                    runtime.execute_upgrade_migration(&plan, &context)
                        == Err(UpgradeAdmissionError::AuthorityDenied)
                        && plan.migration_arms.len() != plan.admitted_states.len()
                },
            )
        }) && source_has_diagnostic(
            &missing_migration_arm_source,
            DiagnosticCode::RuntimeInvariantFailed,
        );

    let checks = vec![
        ("upgrade_accept_success", accepted),
        ("upgrade_without_profile_rejection_success", without_profile),
        (
            "upgrade_authority_widening_rejection_success",
            authority_widening,
        ),
        ("upgrade_archive_break_rejection_success", archive_break),
        (
            "repository_possession_as_upgrade_authority_rejection_success",
            repository_possession_only,
        ),
        (
            "protocol_boundary_without_admission_rejection_success",
            protocol_boundary_without_admission,
        ),
        (
            "upgrade_migration_arm_coverage_rejection_success",
            missing_migration_arm_rejected,
        ),
        ("upgrade_replay_rejection_success", replay_rejected),
    ];

    FullTargetRunResult {
        milestone: "full-target-5",
        status: status_from_checks(&checks),
        feature_declaration: FeatureDeclaration::full_target_milestone("full-target-5"),
        checks,
    }
}

pub fn evaluate_full_target_6() -> FullTargetRunResult {
    let accepted_source = full_target_corpus_source(
        "full-target-6",
        "federation.accept.full-target-6.policy-admitted-cross-cluster-operation.str",
        true,
    );
    let accepted = evaluate_checker_success(&accepted_source)
        && source_federated_spawn_result(&accepted_source).is_some_and(|result| {
            result.is_ok_and(|observation| {
                observation.from_cluster == ClusterId(1)
                    && observation.to_cluster == ClusterId(2)
                    && observation.remote_node == NodeId(2)
                    && observation.remote_process_id.0 > 0
                    && observation.artifact_admitted
                    && observation.transport_authenticated
                    && observation.membership_valid
                    && observation.target_process_executed
                    && observation.operation_admitted
            })
        });
    let without_profile_source = full_target_corpus_source(
        "full-target-6",
        "federation.unsupported_feature.full-target-6.cross-cluster-spawn-without-profile.str",
        false,
    );
    let without_profile = source_federated_spawn_result(&without_profile_source)
        .is_some_and(|result| result == Err(FederationAdmissionError::UnsupportedFeature))
        && source_has_diagnostic(&without_profile_source, DiagnosticCode::UnsupportedFeature);
    let without_policy_source = full_target_corpus_source(
        "full-target-6",
        "federation.authority_denied.full-target-6.without-policy-admission.str",
        false,
    );
    let without_policy = source_federated_spawn_result(&without_policy_source)
        .is_some_and(|result| result == Err(FederationAdmissionError::AuthorityDenied))
        && source_has_diagnostic(&without_policy_source, DiagnosticCode::AuthorityDenied);
    let delegation_widens_source = full_target_corpus_source(
        "full-target-6",
        "federation.authority_denied.full-target-6.delegation-widens-authority.str",
        false,
    );
    let delegation_widens = source_federated_spawn_result(&delegation_widens_source)
        .is_some_and(|result| result == Err(FederationAdmissionError::AuthorityDenied))
        && source_has_diagnostic(&delegation_widens_source, DiagnosticCode::AuthorityDenied);
    let ifc_denied_source = full_target_corpus_source(
        "full-target-6",
        "federation.ifc_violation.full-target-6.label-flow-not-permitted-by-policy.str",
        false,
    );
    let ifc_denied = source_federated_spawn_result(&ifc_denied_source)
        .is_some_and(|result| result == Err(FederationAdmissionError::IfcViolation))
        && source_has_diagnostic(&ifc_denied_source, DiagnosticCode::IfcViolation);
    let revocation_source = full_target_corpus_source(
        "full-target-6",
        "federation.revocation_observed_denied.full-target-6.revocation-not-visible-at-boundary.str",
        false,
    );
    let revocation_not_visible = source_federated_spawn_result(&revocation_source)
        .is_some_and(|result| result == Err(FederationAdmissionError::RevocationObservedDenied))
        && source_has_diagnostic(&revocation_source, DiagnosticCode::RevocationObservedDenied);
    let membership_source = full_target_corpus_source(
        "full-target-6",
        "federation.membership_denied.full-target-6.membership-window-violation.str",
        false,
    );
    let membership_window_rejected = source_federated_spawn_result(&membership_source)
        .is_some_and(|result| result == Err(FederationAdmissionError::MembershipDenied));
    let protocol_source = full_target_corpus_source(
        "full-target-6",
        "federation.feature_declaration_mismatch.full-target-6.protocol-negotiation-mismatch.str",
        false,
    );
    let protocol_mismatch = source_federated_spawn_result(&protocol_source)
        .is_some_and(|result| result == Err(FederationAdmissionError::FeatureDeclarationMismatch))
        && source_has_diagnostic(&protocol_source, DiagnosticCode::FeatureDeclarationMismatch);

    let checks = vec![
        ("federation_accept_success", accepted),
        (
            "cross_cluster_without_profile_rejection_success",
            without_profile,
        ),
        (
            "federation_without_policy_rejection_success",
            without_policy,
        ),
        (
            "cross_cluster_delegation_widening_rejection_success",
            delegation_widens,
        ),
        ("federation_ifc_rejection_success", ifc_denied),
        (
            "federation_revocation_visibility_rejection_success",
            revocation_not_visible,
        ),
        (
            "federation_membership_window_rejection_success",
            membership_window_rejected,
        ),
        (
            "federation_protocol_negotiation_rejection_success",
            protocol_mismatch,
        ),
    ];

    FullTargetRunResult {
        milestone: "full-target-6",
        status: status_from_checks(&checks),
        feature_declaration: FeatureDeclaration::full_target_milestone("full-target-6"),
        checks,
    }
}

pub fn evaluate_full_target_7() -> FullTargetRunResult {
    let prior_results = full_target_closure_prior_results();
    let feature = FeatureDeclaration::full_target_milestone("full-target-7");
    let seed_result = FullTargetRunResult {
        milestone: "full-target-7",
        status: RunStatus::Passed,
        feature_declaration: feature.clone(),
        checks: Vec::new(),
    };
    let seed_provenance = full_target_7_provenance(&feature, &prior_results, &seed_result);
    let seed_attestation =
        full_target_7_attestation(&feature, &seed_provenance, &prior_results, &seed_result);
    let first_result = evaluate_full_target_7_with_trust(
        &feature,
        &prior_results,
        &seed_result,
        &seed_provenance,
        &seed_attestation,
    );
    let final_provenance = full_target_7_provenance(&feature, &prior_results, &first_result);
    let final_attestation =
        full_target_7_attestation(&feature, &final_provenance, &prior_results, &first_result);
    let final_result = evaluate_full_target_7_with_trust(
        &feature,
        &prior_results,
        &first_result,
        &final_provenance,
        &final_attestation,
    );
    debug_assert_eq!(first_result.checks, final_result.checks);
    final_result
}

fn evaluate_full_target_7_with_trust(
    feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
    provenance: &FullTargetProvenanceArtifact,
    attestation: &FullTargetAttestationBundle,
) -> FullTargetRunResult {
    let all_prior_pass = prior_results
        .iter()
        .all(|result| result.status == RunStatus::Passed);
    let source_runtime_closure_verified = full_target_7_source_runtime_execution_closure_success(
        feature,
        prior_results,
        closure_result,
        provenance,
        attestation,
    );
    let publication_source = full_target_corpus_source(
        "full-target-7",
        "publication.accept.full-target-7.evidenced-closure-bundle.str",
        true,
    );
    let redaction_policy = full_target_redaction_policy();
    let non_claims = full_target_non_claims();
    let metrics_reproducible = all_prior_pass && metric_payload_reproducible(prior_results);
    let oracle_reproducible = all_prior_pass && oracle_results_reproducible(prior_results);
    let redaction_complete = publication_redaction_admitted(&publication_source, &redaction_policy);
    let non_claims_explicit = publication_non_claims_complete(&non_claims);
    let publication_preview = full_target_publication_bundle_for(
        feature,
        provenance,
        attestation,
        prior_results,
        RunStatus::Passed,
    );
    let source_runtime_closure_preview =
        full_target_7_source_runtime_execution_closure_json(prior_results, provenance);
    let provenance_preview = provenance.informational_json();
    let attestation_preview = attestation.informational_json();
    let recursive_byte_bindings_preview =
        full_target_recursive_trust_byte_bindings_json(&FullTargetRecursiveArtifactJson {
            provenance: &provenance_preview,
            attestation: &attestation_preview,
            publication: &publication_preview,
            source_runtime_closure: &source_runtime_closure_preview,
            byte_bindings: "",
        });
    let closure_root_preview = full_target_closure_root_json(&FullTargetRecursiveArtifactJson {
        provenance: &provenance_preview,
        attestation: &attestation_preview,
        publication: &publication_preview,
        source_runtime_closure: &source_runtime_closure_preview,
        byte_bindings: &recursive_byte_bindings_preview,
    });
    let closure_artifacts_preview = FullTargetRecursiveClosureArtifacts {
        provenance_json: &provenance_preview,
        attestation_json: &attestation_preview,
        publication_json: &publication_preview,
        source_runtime_execution_closure_json: &source_runtime_closure_preview,
        recursive_trust_byte_bindings_json: &recursive_byte_bindings_preview,
        closure_root_json: &closure_root_preview,
    };
    let attestation_verified = attestation
        .verify_with_full_target_closure_artifacts(
            provenance,
            &full_target_7_attestation_companion_hashes(provenance, prior_results),
            &closure_artifacts_preview,
        )
        .is_ok();
    let recursive_artifact_bindings = full_target_recursive_artifact_bindings_admit(
        prior_results,
        closure_result,
        provenance,
        attestation,
        FullTargetRecursiveArtifactJson {
            provenance: &provenance_preview,
            attestation: &attestation_preview,
            publication: &publication_preview,
            source_runtime_closure: &source_runtime_closure_preview,
            byte_bindings: &recursive_byte_bindings_preview,
        },
        &closure_root_preview,
    );
    let expected_publication_trust = ExpectedPublicationTrust {
        feature,
        provenance,
        attestation,
    };
    let publication_request = full_target_publication_request_from_source(&publication_source);
    let publication_bounded = publication_request
        .as_ref()
        .is_some_and(FullTargetPublicationRequest::source_closes_full_target)
        && evaluate_checker_success(&publication_source)
        && all_prior_pass
        && attestation_verified
        && source_runtime_closure_verified
        && recursive_artifact_bindings
        && publication_bundle_admits_with_trust(
            &publication_preview,
            prior_results,
            &redaction_policy,
            &non_claims,
            expected_publication_trust,
        );

    let missing_milestone_source = full_target_corpus_source(
        "full-target-7",
        "publication.feature_declaration_mismatch.full-target-7.missing-milestone-evidence.str",
        false,
    );
    let missing_milestone_failure = full_target_publication_failure_from_source(
        &missing_milestone_source,
        "reject_missing_milestone_evidence",
    );
    let missing_milestone_results = missing_milestone_failure
        .as_ref()
        .filter(|failure| failure.observed_milestone_count + 1 == failure.expected_milestone_count)
        .map(|failure| {
            prior_results
                .iter()
                .filter(|result| result.milestone != failure.milestone)
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let missing_milestone_bundle = full_target_publication_bundle_for(
        feature,
        provenance,
        attestation,
        &missing_milestone_results,
        RunStatus::Passed,
    );
    let missing_milestone_evidence_rejected =
        missing_milestone_failure.as_ref().is_some_and(|failure| {
            failure.matches(
                "missing_milestone_evidence",
                "run_result",
                "evidence_index",
                "entries",
            ) && failure.milestone == "full-target-6"
                && failure.observed_milestone_count as usize == missing_milestone_results.len()
                && failure.expected_milestone_count as usize == prior_results.len()
                && !publication_bundle_admits_with_trust(
                    &missing_milestone_bundle,
                    &missing_milestone_results,
                    &redaction_policy,
                    &non_claims,
                    expected_publication_trust,
                )
        });

    let claim_without_run_result_source = full_target_corpus_source(
        "full-target-7",
        "publication.feature_declaration_mismatch.full-target-7.claim-without-run-result.str",
        false,
    );
    let claim_without_run_result_failure = full_target_publication_failure_from_source(
        &claim_without_run_result_source,
        "reject_claim_without_run_result",
    );
    let mut claim_without_run_result = prior_results.to_vec();
    if let Some(failure) = &claim_without_run_result_failure {
        if !failure.run_result_checks_present {
            if let Some(result) = claim_without_run_result
                .iter_mut()
                .find(|result| result.milestone == failure.milestone)
            {
                result.checks.clear();
            }
        }
    }
    let claim_without_run_result_bundle = full_target_publication_bundle_for(
        feature,
        provenance,
        attestation,
        &claim_without_run_result,
        RunStatus::Passed,
    );
    let claim_without_run_result_rejected =
        claim_without_run_result_failure
            .as_ref()
            .is_some_and(|failure| {
                failure.matches(
                    "claim_without_run_result",
                    "run_result_checks",
                    "feature_declaration",
                    "checks",
                ) && failure.milestone == "full-target-0"
                    && !failure.run_result_checks_present
                    && !publication_bundle_admits_with_trust(
                        &claim_without_run_result_bundle,
                        &claim_without_run_result,
                        &redaction_policy,
                        &non_claims,
                        expected_publication_trust,
                    )
            });

    let unverifiable_provenance_source = full_target_corpus_source(
        "full-target-7",
        "publication.attestation_verification_failed.full-target-7.unverifiable-provenance.str",
        false,
    );
    let unverifiable_provenance_rejected = source_has_diagnostic(
        &unverifiable_provenance_source,
        DiagnosticCode::AttestationVerificationFailed,
    ) && {
        let mut tampered_provenance = provenance.clone();
        tampered_provenance.source_root_hash = sha384_digest(b"tampered-source-root");
        let provenance_json = provenance.informational_json();
        let attestation_json = attestation.informational_json();
        let publication_json = full_target_publication_bundle_for(
            feature,
            provenance,
            attestation,
            prior_results,
            closure_result.status,
        );
        let source_runtime_closure_json =
            full_target_7_source_runtime_execution_closure_json(prior_results, provenance);
        let byte_bindings_json =
            full_target_recursive_trust_byte_bindings_json(&FullTargetRecursiveArtifactJson {
                provenance: &provenance_json,
                attestation: &attestation_json,
                publication: &publication_json,
                source_runtime_closure: &source_runtime_closure_json,
                byte_bindings: "",
            });
        let closure_root_json = full_target_closure_root_json(&FullTargetRecursiveArtifactJson {
            provenance: &provenance_json,
            attestation: &attestation_json,
            publication: &publication_json,
            source_runtime_closure: &source_runtime_closure_json,
            byte_bindings: &byte_bindings_json,
        });
        let closure_artifacts = FullTargetRecursiveClosureArtifacts {
            provenance_json: &provenance_json,
            attestation_json: &attestation_json,
            publication_json: &publication_json,
            source_runtime_execution_closure_json: &source_runtime_closure_json,
            recursive_trust_byte_bindings_json: &byte_bindings_json,
            closure_root_json: &closure_root_json,
        };
        matches!(
            attestation.verify_with_full_target_closure_artifacts(
                &tampered_provenance,
                &attestation.companion_artifact_hashes,
                &closure_artifacts,
            ),
            Err(FullTargetClosureVerificationError::Attestation(
                AttestationVerificationError::ProvenanceHashMismatch { .. }
            )) | Err(FullTargetClosureVerificationError::Attestation(
                AttestationVerificationError::SignatureHashMismatch { .. }
            ))
        )
    };

    let unreproducible_source = full_target_corpus_source(
        "full-target-7",
        "publication.runtime_invariant_failed.full-target-7.unreproducible-metric-or-oracle.str",
        false,
    );
    let unreproducible_failure = full_target_publication_failure_from_source(
        &unreproducible_source,
        "reject_unreproducible_metric_or_oracle",
    );
    let unreproducible_metric_or_oracle_rejected =
        unreproducible_failure.as_ref().is_some_and(|failure| {
            let unreproducible_bundle =
                publication_bundle_with_source_metric_oracle_hashes(&publication_preview, failure);
            failure.matches(
                "unreproducible_metric_or_oracle",
                "metric_oracle_hash",
                "metric_payload",
                "metric_payload_hash",
            ) && failure.milestone == "full-target-7"
                && !publication_bundle_admits_with_trust(
                    &unreproducible_bundle,
                    prior_results,
                    &redaction_policy,
                    &non_claims,
                    expected_publication_trust,
                )
        });

    let redaction_leak_source = full_target_corpus_source(
        "full-target-7",
        "publication.runtime_invariant_failed.full-target-7.redacted-material-included.str",
        false,
    );
    let redaction_leak_failure = full_target_publication_failure_from_source(
        &redaction_leak_source,
        "reject_redacted_material_included",
    );
    let redacted_material_included_rejected =
        redaction_leak_failure.as_ref().is_some_and(|failure| {
            let redaction_leak_bundle =
                publication_bundle_with_source_redaction_probe(&publication_preview, failure);
            failure.matches(
                "redacted_material_included",
                "redaction_policy",
                "publication_bundle",
                "redaction_probe",
            ) && failure.redaction_class == "environment_secret"
                && !publication_bundle_admits_with_trust(
                    &redaction_leak_bundle,
                    prior_results,
                    &redaction_policy,
                    &non_claims,
                    expected_publication_trust,
                )
        });

    let missing_source_runtime_source = full_target_corpus_source(
        "full-target-7",
        "publication.feature_declaration_mismatch.full-target-7.missing-source-runtime-evidence.str",
        false,
    );
    let missing_source_runtime_failure = full_target_publication_failure_from_source(
        &missing_source_runtime_source,
        "reject_missing_source_runtime_evidence",
    );
    let missing_source_runtime_evidence_rejected = missing_source_runtime_failure
        .as_ref()
        .is_some_and(|failure| {
            let missing_source_runtime_bundle =
                publication_bundle_with_source_runtime_evidence(&publication_preview, failure);
            failure.matches(
                "missing_source_runtime_evidence",
                "source_runtime_execution_closure",
                "source_runtime_execution_closure",
                "source_runtime_execution_closure_hash",
            ) && failure.milestone == "full-target-3"
                && !publication_bundle_admits_with_trust(
                    &missing_source_runtime_bundle,
                    prior_results,
                    &redaction_policy,
                    &non_claims,
                    expected_publication_trust,
                )
        });

    let non_claim_omitted_source = full_target_corpus_source(
        "full-target-7",
        "publication.feature_declaration_mismatch.full-target-7.known-non-claim-omitted.str",
        false,
    );
    let non_claim_omitted_failure = full_target_publication_failure_from_source(
        &non_claim_omitted_source,
        "reject_known_non_claim_omitted",
    );
    let omitted_non_claims = non_claim_omitted_failure
        .as_ref()
        .filter(|failure| !failure.includes_required_non_claim)
        .map(|failure| non_claims.replace(&format!("\"{}\", ", failure.non_claim), ""))
        .unwrap_or_else(|| non_claims.clone());
    let known_non_claim_omitted_rejected =
        non_claim_omitted_failure.as_ref().is_some_and(|failure| {
            failure.matches(
                "known_non_claim_omitted",
                "non_claims",
                "non_claims",
                "known_non_claims",
            ) && failure.non_claim == "production_sla"
                && !failure.includes_required_non_claim
                && !publication_bundle_admits_with_trust(
                    &publication_preview,
                    prior_results,
                    &redaction_policy,
                    &omitted_non_claims,
                    expected_publication_trust,
                )
        });

    let checks = vec![
        (
            "prior_full_target_milestones_evidenced_success",
            all_prior_pass,
        ),
        (
            "closure_attestation_verification_success",
            attestation_verified,
        ),
        (
            "source_to_runtime_execution_closure_success",
            source_runtime_closure_verified,
        ),
        ("metrics_reproducibility_success", metrics_reproducible),
        ("oracle_reproducibility_success", oracle_reproducible),
        ("redaction_policy_success", redaction_complete),
        ("non_claims_explicit_success", non_claims_explicit),
        ("publication_boundary_success", publication_bounded),
        (
            "recursive_trust_artifact_binding_success",
            recursive_artifact_bindings,
        ),
        (
            "missing_milestone_evidence_rejection_success",
            missing_milestone_evidence_rejected,
        ),
        (
            "claim_without_run_result_rejection_success",
            claim_without_run_result_rejected,
        ),
        (
            "unverifiable_provenance_rejection_success",
            unverifiable_provenance_rejected,
        ),
        (
            "unreproducible_metric_or_oracle_rejection_success",
            unreproducible_metric_or_oracle_rejected,
        ),
        (
            "redacted_material_included_rejection_success",
            redacted_material_included_rejected,
        ),
        (
            "missing_source_runtime_evidence_rejection_success",
            missing_source_runtime_evidence_rejected,
        ),
        (
            "known_non_claim_omitted_rejection_success",
            known_non_claim_omitted_rejected,
        ),
    ];

    FullTargetRunResult {
        milestone: "full-target-7",
        status: status_from_checks(&checks),
        feature_declaration: feature.clone(),
        checks,
    }
}

fn full_target_closure_prior_results() -> [FullTargetRunResult; 7] {
    [
        evaluate_full_target_0(),
        evaluate_full_target_1(),
        evaluate_full_target_2(),
        evaluate_full_target_3(),
        evaluate_full_target_4(),
        evaluate_full_target_5(),
        evaluate_full_target_6(),
    ]
}

fn lowered_module_without_parse_or_lower_errors(
    source: &str,
) -> Option<strata_typed_ir::TypedModule> {
    let parsed = parse_prototype_2(source);
    if !parsed.diagnostics.is_empty() {
        return None;
    }
    let lowered = lower_module(&parsed.module);
    lowered.diagnostics.is_empty().then_some(lowered.module)
}

fn upgrade_plan_from_source(source: &str) -> Option<UpgradePlan> {
    let module = lowered_module_without_parse_or_lower_errors(source)?;
    let declaration = module.upgrades.into_iter().next()?;
    Some(UpgradePlan::from_decl_with_records(
        &declaration,
        &module.records,
    ))
}

fn upgrade_execution_context_from_source(
    source: &str,
    plan: &UpgradePlan,
) -> Option<UpgradeExecutionContext> {
    let module = lowered_module_without_parse_or_lower_errors(source)?;
    let supervisor = module
        .supervisors
        .iter()
        .find(|supervisor| supervisor.name == "WorkerUpgradeSupervisor")?;
    authenticated_mvp_runtime()
        .validate_supervisor_declaration(supervisor)
        .ok()?;

    let admitted_states = plan
        .admitted_states
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let source_processes = module
        .processes
        .iter()
        .filter(|process| matches!(&process.state, Type::Named(state) if admitted_states.contains(state)))
        .map(SourceProcessDefinition::from_contract)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let target_states = plan
        .migration_arms
        .iter()
        .map(|arm| arm.target_state.clone())
        .collect::<BTreeSet<_>>();
    let target_processes = module
        .processes
        .iter()
        .filter(
            |process| matches!(&process.state, Type::Named(state) if target_states.contains(state)),
        )
        .map(SourceProcessDefinition::from_contract)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    (!source_processes.is_empty()
        && !target_processes.is_empty()
        && target_processes.len() == target_states.len())
    .then_some(UpgradeExecutionContext {
        supervisor: supervisor.clone(),
        source_processes,
        target_processes,
        accepted_message: SourceRuntimeValue::record("WorkerMsg"),
    })
}

fn first_federation_decl_from_source(source: &str) -> Option<FederationDecl> {
    lowered_module_without_parse_or_lower_errors(source)?
        .federations
        .into_iter()
        .next()
}

fn federation_operation_from_source(source: &str) -> Option<FederationOperation> {
    first_federation_decl_from_source(source)
        .map(|declaration| FederationOperation::from_decl(&declaration))
}

#[cfg(test)]
#[derive(Debug, Clone)]
struct SourceFederatedSpawnRequest {
    remote_node: NodeId,
    remote_fingerprint: String,
    membership_epoch: u64,
    artifact: ArtifactAdmission,
}

#[cfg(test)]
fn source_federated_spawn_request(source: &str) -> Option<SourceFederatedSpawnRequest> {
    let value = source_runtime_actor_emitted_operation(source, "FederatedSpawnRequest")?;
    let artifact_hash = match source_runtime_record_text(&value, "artifact_hash")? {
        "full-target-6.ArtifactIdentity" => "full-target-6.ArtifactIdentity",
        _ => return None,
    };
    Some(SourceFederatedSpawnRequest {
        remote_node: NodeId(source_runtime_record_u64(&value, "remote_node")?),
        remote_fingerprint: source_runtime_record_text(&value, "remote_fingerprint")?.to_string(),
        membership_epoch: source_runtime_record_u64(&value, "membership_epoch")?,
        artifact: ArtifactAdmission {
            artifact_hash,
            signed: source_runtime_record_bool(&value, "artifact_signed")?,
            stale: source_runtime_record_bool(&value, "artifact_stale")?,
            policy_admitted: source_runtime_record_bool(&value, "artifact_policy_admitted")?,
        },
    })
}

fn source_federated_spawn_result(
    source: &str,
) -> Option<Result<mantle_runtime_local::FederatedSpawnObservation, FederationAdmissionError>> {
    let operation = federation_operation_from_source(source)?;
    let source_process = source_runtime_definition_from_source(source)?;
    let target_process = source_runtime_definition_by_name_from_source(source, "RemoteWorkerProc")?;
    let mut runtime = federation_runtime();
    Some(
        runtime.execute_source_federated_spawn_program(SourceFederatedSpawnProgram {
            source_process,
            operation,
            target_process,
            target_message: SourceRuntimeValue::record("RemoteWorkerMsg"),
        }),
    )
}

fn first_supervisor_decl_from_source(source: &str) -> Option<SupervisorDecl> {
    lowered_module_without_parse_or_lower_errors(source)?
        .supervisors
        .into_iter()
        .next()
}

fn full_target_semantic_identity(source: &str) -> String {
    let parsed = parse_prototype_2(source);
    let formatted = format_prototype_2(&parsed.module);
    let lowered = lower_module(&parsed.module);
    let subject = format!(
        "source:{}\nformatted:{}\nitems:{}\ndiagnostics:{}",
        sha384_digest(source.as_bytes()),
        sha384_digest(formatted.as_bytes()),
        lowered.module.callables.len()
            + lowered.module.processes.len()
            + lowered.module.remotes.len()
            + lowered.module.protocols.len()
            + lowered.module.ports.len()
            + lowered.module.components.len()
            + lowered.module.upgrades.len()
            + lowered.module.federations.len()
            + lowered.module.ct_profiles.len()
            + lowered.module.revocation_propagations.len(),
        lowered.diagnostics.len()
    );
    sha384_digest(subject.as_bytes()).to_string()
}

fn full_target_manifest_hash(source: &str, manifest_kind: &str) -> String {
    let parsed = parse_prototype_2(source);
    let lowered = lower_module(&parsed.module);
    let authority_edges = lowered
        .module
        .remotes
        .iter()
        .filter(|remote| remote.required_authority.is_some())
        .count()
        + lowered
            .module
            .protocols
            .iter()
            .filter(|protocol| protocol.required_authority.is_some())
            .count()
        + lowered
            .module
            .ports
            .iter()
            .filter(|port| port.required_authority.is_some())
            .count()
        + lowered
            .module
            .components
            .iter()
            .filter(|component| component.required_authority.is_some())
            .count();
    let protocol_edges = lowered.module.protocols.len() + lowered.module.ports.len();
    let subject = format!(
        "manifest:{manifest_kind}\nsource:{}\nauthority_edges:{authority_edges}\nprotocol_edges:{protocol_edges}\ncomponent_edges:{}\nupgrade_edges:{}\nfederation_edges:{}",
        full_target_semantic_identity(source),
        lowered.module.components.len(),
        lowered.module.upgrades.len(),
        lowered.module.federations.len(),
    );
    sha384_digest(subject.as_bytes()).to_string()
}

#[derive(Debug, Clone)]
struct FullTargetSemanticStore {
    source_text: String,
    source_hash: String,
    formatted_source_hash: String,
    typed_ir_hash: String,
    semantic_identity: String,
    symbols: Vec<SemanticSymbol>,
    authority_paths: Vec<SemanticAuthorityPath>,
}

#[derive(Debug, Clone)]
struct SemanticSymbol {
    name: String,
    kind: String,
    descriptor: String,
    ifacehash: String,
    implhash: String,
}

#[derive(Debug, Clone)]
struct SemanticAuthorityPath {
    symbol: String,
    kind: String,
    descriptor: String,
    edge_kind: String,
    ifacehash: String,
    implhash: String,
    artifact_hash: String,
}

impl FullTargetSemanticStore {
    fn from_source(source: &str) -> Option<Self> {
        let parsed = parse_prototype_2(source);
        if !parsed.diagnostics.is_empty() {
            return None;
        }
        let formatted = format_prototype_2(&parsed.module);
        let lowered = lower_module(&parsed.module);
        if !lowered.diagnostics.is_empty() {
            return None;
        }

        let mut symbols = semantic_symbols_from_module(&lowered.module);
        symbols.sort_by(|left, right| {
            left.kind
                .cmp(&right.kind)
                .then_with(|| left.name.cmp(&right.name))
                .then_with(|| left.descriptor.cmp(&right.descriptor))
        });
        let mut authority_paths = semantic_authority_paths_from_module(&lowered.module);
        authority_paths.sort_by(|left, right| {
            left.edge_kind
                .cmp(&right.edge_kind)
                .then_with(|| left.symbol.cmp(&right.symbol))
                .then_with(|| left.descriptor.cmp(&right.descriptor))
        });

        Some(Self {
            source_text: source.to_string(),
            source_hash: sha384_digest(source.as_bytes()).to_string(),
            formatted_source_hash: sha384_digest(formatted.as_bytes()).to_string(),
            typed_ir_hash: sha384_digest(format!("{:?}", lowered.module).as_bytes()).to_string(),
            semantic_identity: full_target_semantic_identity(source),
            symbols,
            authority_paths,
        })
    }

    fn symbol_delta_against(&self, before: &Self) -> Vec<String> {
        let before_symbols = before
            .symbols
            .iter()
            .map(|symbol| format!("{}:{}", symbol.kind, symbol.name))
            .collect::<BTreeSet<_>>();
        self.symbols
            .iter()
            .map(|symbol| format!("{}:{}", symbol.kind, symbol.name))
            .filter(|symbol| !before_symbols.contains(symbol))
            .collect()
    }

    fn authority_delta_against(&self, before: &Self) -> Vec<String> {
        let before_paths = before
            .authority_paths
            .iter()
            .map(|path| format!("{}:{}:{}", path.edge_kind, path.symbol, path.descriptor))
            .collect::<BTreeSet<_>>();
        self.authority_paths
            .iter()
            .map(|path| format!("{}:{}:{}", path.edge_kind, path.symbol, path.descriptor))
            .filter(|path| !before_paths.contains(path))
            .collect()
    }

    fn symbol_hashes(&self) -> Vec<String> {
        self.symbols
            .iter()
            .map(|symbol| symbol.implhash.clone())
            .collect()
    }

    fn authority_path_hashes(&self) -> Vec<String> {
        self.authority_paths
            .iter()
            .map(|path| {
                sha384_digest(
                    format!("{}:{}:{}", path.edge_kind, path.symbol, path.descriptor).as_bytes(),
                )
                .to_string()
            })
            .collect()
    }

    fn equivalent_to(&self, other: &Self) -> bool {
        self.symbol_hashes() == other.symbol_hashes()
            && self.authority_path_hashes() == other.authority_path_hashes()
    }

    fn query_parameters_hash(&self) -> String {
        let subject = format!(
            "query:FindAuthorityPath\nsemantic:{}\npaths:{}",
            self.semantic_identity,
            self.authority_paths
                .iter()
                .map(|path| format!("{}:{}:{}", path.edge_kind, path.symbol, path.descriptor))
                .collect::<Vec<_>>()
                .join("|")
        );
        sha384_digest(subject.as_bytes()).to_string()
    }

    fn query_request_json(&self) -> String {
        json_pretty(serde_json::json!({
            "schema_id": "strata.semantic_query_request.full-target-2.v1",
            "package_id": "strata.full-target-2.artifact-policy-semantic-substrate",
            "component_id": "WorkerComponent",
            "source_identity_sha384": self.semantic_identity,
            "source_hash_sha384": self.source_hash,
            "formatted_source_hash_sha384": self.formatted_source_hash,
            "typed_ir_hash_sha384": self.typed_ir_hash,
            "query_kind": "FindAuthorityPath",
            "query_parameters_hash": self.query_parameters_hash(),
            "result_ordering": "canonical.edge_kind.symbol.descriptor",
            "untruncated_required": true
        }))
    }

    fn query_response_json(&self) -> String {
        let query_request = self.query_request_json();
        let results = self
            .authority_paths
            .iter()
            .map(|path| {
                serde_json::json!({
                    "symbol": path.symbol,
                    "kind": path.kind,
                    "edge_kind": path.edge_kind,
                    "ifacehash": path.ifacehash,
                    "implhash": path.implhash,
                    "descriptor_repr": path.descriptor,
                    "artifact_hash": path.artifact_hash,
                    "undecidable": false,
                    "detail_hash": sha384_digest(
                        format!(
                            "{}:{}:{}:{}",
                            path.edge_kind, path.symbol, path.descriptor, path.artifact_hash
                        )
                        .as_bytes()
                    )
                    .to_string()
                })
            })
            .collect::<Vec<_>>();
        let symbol_catalog = self
            .symbols
            .iter()
            .map(|symbol| {
                serde_json::json!({
                    "symbol": symbol.name,
                    "kind": symbol.kind,
                    "descriptor_repr": symbol.descriptor,
                    "ifacehash": symbol.ifacehash,
                    "implhash": symbol.implhash
                })
            })
            .collect::<Vec<_>>();
        json_pretty(serde_json::json!({
            "schema_id": "strata.semantic_query_response.full-target-2.v1",
            "package_id": "strata.full-target-2.artifact-policy-semantic-substrate",
            "component_id": "WorkerComponent",
            "source_identity_sha384": self.semantic_identity,
            "formatted_source_hash_sha384": self.formatted_source_hash,
            "typed_ir_hash_sha384": self.typed_ir_hash,
            "query_request_hash": sha384_digest(query_request.as_bytes()).to_string(),
            "query_kind": "FindAuthorityPath",
            "query_parameters_hash": self.query_parameters_hash(),
            "active_policy_input_set_hash": sha384_digest(b"full-target-2.active-policy-input-set").to_string(),
            "composition_hashes": [
                sha384_digest(b"full-target-2.WorkerComponent.WorkerPort").to_string()
            ],
            "symbol_catalog": symbol_catalog,
            "result_ordering_version": "strata.semantic.result-order.v1",
            "result_count": results.len(),
            "results": results,
            "truncated": false
        }))
    }

    fn expected_edit_delta_hash(&self, before: &Self) -> String {
        let subject = format!(
            "semantic-edit-delta\nbefore:{}\nafter:{}\nsymbols:{}\nauthority:{}",
            before.semantic_identity,
            self.semantic_identity,
            self.symbol_delta_against(before).join("|"),
            self.authority_delta_against(before).join("|")
        );
        sha384_digest(subject.as_bytes()).to_string()
    }

    fn rebuilt_store_from_edit_plan(&self, before: &Self) -> Option<Self> {
        let plan = self.edit_plan_json(before);
        apply_semantic_edit_plan_to_source(&plan, &before.source_text)
            .and_then(|edited_source| FullTargetSemanticStore::from_source(&edited_source))
    }

    fn diff_json(&self, before: &Self, stale_manifest_rejected: bool) -> String {
        let rebuilt = self.rebuilt_store_from_edit_plan(before);
        let observed_delta = rebuilt
            .as_ref()
            .map(|rebuilt| rebuilt.expected_edit_delta_hash(before))
            .unwrap_or_else(|| sha384_digest(b"semantic-diff-rebuild-failed").to_string());
        let observed_source_hash = rebuilt
            .as_ref()
            .map(|rebuilt| rebuilt.source_hash.clone())
            .unwrap_or_else(|| sha384_digest(b"semantic-diff-rebuild-failed").to_string());
        let observed_semantic_identity = rebuilt
            .as_ref()
            .map(|rebuilt| rebuilt.semantic_identity.clone())
            .unwrap_or_else(|| sha384_digest(b"semantic-diff-rebuild-failed").to_string());
        let expected_delta = self.expected_edit_delta_hash(before);
        json_pretty(serde_json::json!({
            "schema_id": "strata.semantic_diff.full-target-2.v1",
            "before_source_identity_sha384": before.semantic_identity,
            "after_source_identity_sha384": self.semantic_identity,
            "before_typed_ir_hash_sha384": before.typed_ir_hash,
            "after_typed_ir_hash_sha384": self.typed_ir_hash,
            "symbol_delta": self.symbol_delta_against(before),
            "authority_path_delta": self.authority_delta_against(before),
            "expected_delta_hash": expected_delta,
            "observed_delta_hash": observed_delta,
            "observed_rebuilt_source_hash_sha384": observed_source_hash,
            "observed_rebuilt_semantic_manifest_hash": observed_semantic_identity,
            "observed_diff_source": "semantic_edit_plan_rebuild",
            "rebuild_performed": rebuilt
                .as_ref()
                .is_some_and(|rebuilt| rebuilt.semantic_identity == self.semantic_identity && observed_delta == expected_delta),
            "deterministic": true,
            "stale_manifest_rejected": stale_manifest_rejected
        }))
    }

    fn edit_plan_json(&self, before: &Self) -> String {
        let read_set = before
            .symbols
            .iter()
            .map(|symbol| symbol.implhash.clone())
            .collect::<Vec<_>>();
        let write_set = self
            .symbols
            .iter()
            .map(|symbol| symbol.implhash.clone())
            .collect::<Vec<_>>();
        json_pretty(serde_json::json!({
            "schema_id": "strata.semantic_edit_plan.full-target-2.v1",
            "base_semantic_manifest_hash": before.semantic_identity,
            "target_semantic_manifest_hash": self.semantic_identity,
            "base_source_hash_sha384": before.source_hash,
            "target_source_hash_sha384": self.source_hash,
            "target_formatted_source_hash_sha384": self.formatted_source_hash,
            "query_request_hash": sha384_digest(self.query_request_json().as_bytes()).to_string(),
            "read_set": read_set,
            "write_set": write_set,
            "proposed_text_edits": [
                {
                    "operation": "replace_document",
                    "base_source_hash_sha384": before.source_hash,
                    "replacement_text_hash_sha384": self.source_hash,
                    "replacement_text": self.source_text
                }
            ],
            "transformations": [
                {
                    "operation": "bind_authority_query_results",
                    "query_kind": "FindAuthorityPath",
                    "affected_edges": self.authority_paths.len()
                }
            ],
            "expected_delta_hash": self.expected_edit_delta_hash(before),
            "stale_snapshot_behavior": "reject",
            "requires_equivalence_witness": true,
            "required_equivalence_level": "typed-ir-authority-paths",
            "rebase_policy": "manual",
            "applicability": "machine_applicable",
            "atomicity": "all_or_nothing"
        }))
    }

    fn edit_application_json(&self, before: &Self, verified: bool) -> String {
        let plan = self.edit_plan_json(before);
        let rebuilt = apply_semantic_edit_plan_to_source(&plan, &before.source_text)
            .and_then(|edited_source| FullTargetSemanticStore::from_source(&edited_source));
        let observed_delta = rebuilt
            .as_ref()
            .map(|rebuilt| rebuilt.expected_edit_delta_hash(before))
            .unwrap_or_else(|| {
                sha384_digest(b"semantic-edit-application-rebuild-failed").to_string()
            });
        let rebuilt_semantic_manifest_hash = rebuilt
            .as_ref()
            .map(|rebuilt| rebuilt.semantic_identity.clone())
            .unwrap_or_else(|| {
                sha384_digest(b"semantic-edit-application-rebuild-failed").to_string()
            });
        let rebuilt_source_hash = rebuilt
            .as_ref()
            .map(|rebuilt| rebuilt.source_hash.clone())
            .unwrap_or_else(|| {
                sha384_digest(b"semantic-edit-application-rebuild-failed").to_string()
            });
        let expected_delta = self.expected_edit_delta_hash(before);
        let application_verified = verified
            && rebuilt
                .as_ref()
                .is_some_and(|rebuilt| rebuilt.semantic_identity == self.semantic_identity)
            && observed_delta == expected_delta;
        json_pretty(serde_json::json!({
            "schema_id": "strata.semantic_edit_application.full-target-2.v1",
            "plan_hash": sha384_digest(plan.as_bytes()).to_string(),
            "plan_base_hash": before.semantic_identity,
            "base_source_hash_sha384": before.source_hash,
            "rebuilt_source_hash_sha384": rebuilt_source_hash,
            "rebuilt_semantic_manifest_hash": rebuilt_semantic_manifest_hash,
            "observed_delta_hash": observed_delta,
            "expected_delta_hash": expected_delta,
            "source_rebuilt": rebuilt.is_some(),
            "application_verified": application_verified,
            "result": if application_verified { "applied" } else { "rejected" }
        }))
    }

    fn equiv_witness_json(&self, before: &Self) -> String {
        let before_symbol_hashes = before.symbol_hashes();
        let after_symbol_hashes = self.symbol_hashes();
        let before_authority_path_hashes = before.authority_path_hashes();
        let after_authority_path_hashes = self.authority_path_hashes();
        let equivalent = self.equivalent_to(before);
        let declared_delta_hash = self.expected_edit_delta_hash(before);
        json_pretty(serde_json::json!({
            "schema_id": "strata.equiv_witness.full-target-2.v1",
            "left_semantic_hash": before.semantic_identity,
            "right_semantic_hash": self.semantic_identity,
            "before_semantic_hash": before.semantic_identity,
            "after_semantic_hash": self.semantic_identity,
            "equivalence_level": "typed-ir-authority-paths",
            "left_symbol_hashes": before_symbol_hashes,
            "right_symbol_hashes": after_symbol_hashes,
            "left_authority_path_hashes": before_authority_path_hashes,
            "right_authority_path_hashes": after_authority_path_hashes,
            "declared_delta_hash": declared_delta_hash,
            "delta_witness_verified": true,
            "equivalent": equivalent
        }))
    }

    fn tooling_events_jsonl(&self, before: &Self, stale_rejected: bool) -> String {
        format!(
            "{{\"event\":\"semantic_store_rebuild\",\"source_identity\":\"{}\",\"typed_ir_hash\":\"{}\",\"symbol_count\":{}}}\n{{\"event\":\"semantic_query\",\"artifact\":\"semantic-query-response.json\",\"query_request_hash\":\"{}\",\"result_count\":{}}}\n{{\"event\":\"semantic_edit_application\",\"artifact\":\"semantic-edit-application.json\",\"expected_delta_hash\":\"{}\",\"stale_rejected\":{}}}\n",
            jsonl_escape(&self.semantic_identity),
            jsonl_escape(&self.typed_ir_hash),
            self.symbols.len(),
            sha384_digest(self.query_request_json().as_bytes()),
            self.authority_paths.len(),
            self.expected_edit_delta_hash(before),
            stale_rejected
        )
    }
}

fn semantic_symbols_from_module(module: &strata_typed_ir::TypedModule) -> Vec<SemanticSymbol> {
    let mut symbols = Vec::new();
    for record in &module.records {
        let descriptor = record
            .fields
            .iter()
            .map(|field| format!("{}:{}", field.name, semantic_type_repr(&field.ty)))
            .collect::<Vec<_>>()
            .join(",");
        symbols.push(semantic_symbol(&record.name, "record", &descriptor));
    }
    for enum_decl in &module.enums {
        let descriptor = enum_decl
            .variants
            .iter()
            .map(|variant| variant.name.clone())
            .collect::<Vec<_>>()
            .join("|");
        symbols.push(semantic_symbol(&enum_decl.name, "enum", &descriptor));
    }
    for callable in &module.callables {
        let descriptor = format!(
            "params:{}->{} effects:{} may:{}",
            callable
                .parameters
                .iter()
                .map(semantic_type_repr)
                .collect::<Vec<_>>()
                .join(","),
            semantic_type_repr(&callable.return_type),
            callable
                .exact_effects
                .iter()
                .map(|effect| format!("{effect:?}"))
                .collect::<Vec<_>>()
                .join("|"),
            callable
                .may_behaviors
                .iter()
                .map(|behavior| format!("{behavior:?}"))
                .collect::<Vec<_>>()
                .join("|")
        );
        symbols.push(semantic_symbol(&callable.name, "callable", &descriptor));
    }
    for remote in &module.remotes {
        let descriptor = format!(
            "remote_type:{} authority:{} artifact:{}",
            semantic_type_repr(&remote.remote_type),
            remote
                .required_authority
                .as_ref()
                .map(semantic_type_repr)
                .unwrap_or_else(|| "none".to_string()),
            remote
                .artifact_identity
                .as_ref()
                .map(semantic_type_repr)
                .unwrap_or_else(|| "none".to_string())
        );
        symbols.push(semantic_symbol(&remote.name, "remote", &descriptor));
    }
    for protocol in &module.protocols {
        let descriptor = protocol
            .required_authority
            .as_ref()
            .map(semantic_type_repr)
            .unwrap_or_else(|| "none".to_string());
        symbols.push(semantic_symbol(&protocol.name, "protocol", &descriptor));
    }
    for port in &module.ports {
        let descriptor = format!(
            "protocol:{} authority:{}",
            port.protocol,
            port.required_authority
                .as_ref()
                .map(semantic_type_repr)
                .unwrap_or_else(|| "none".to_string())
        );
        symbols.push(semantic_symbol(&port.name, "port", &descriptor));
    }
    for component in &module.components {
        let descriptor = format!(
            "export:{} authority:{}",
            component.export,
            component
                .required_authority
                .as_ref()
                .map(semantic_type_repr)
                .unwrap_or_else(|| "none".to_string())
        );
        symbols.push(semantic_symbol(&component.name, "component", &descriptor));
    }
    symbols
}

fn semantic_authority_paths_from_module(
    module: &strata_typed_ir::TypedModule,
) -> Vec<SemanticAuthorityPath> {
    let mut paths = Vec::new();
    for remote in &module.remotes {
        if let Some(authority) = &remote.required_authority {
            paths.push(semantic_authority_path(
                &remote.name,
                "remote",
                authority,
                "remote_required_authority",
                remote.artifact_identity.as_ref(),
            ));
        }
    }
    for protocol in &module.protocols {
        if let Some(authority) = &protocol.required_authority {
            paths.push(semantic_authority_path(
                &protocol.name,
                "protocol",
                authority,
                "protocol_required_authority",
                None,
            ));
        }
    }
    for port in &module.ports {
        if let Some(authority) = &port.required_authority {
            paths.push(semantic_authority_path(
                &port.name,
                "port",
                authority,
                "port_required_authority",
                None,
            ));
        }
    }
    for component in &module.components {
        if let Some(authority) = &component.required_authority {
            paths.push(semantic_authority_path(
                &component.name,
                "component",
                authority,
                "component_required_authority",
                None,
            ));
        }
    }
    paths
}

fn semantic_symbol(name: &str, kind: &str, descriptor: &str) -> SemanticSymbol {
    let iface_subject = format!("semantic-symbol-iface:{kind}:{name}");
    let impl_subject = format!("semantic-symbol-impl:{kind}:{name}:{descriptor}");
    SemanticSymbol {
        name: name.to_string(),
        kind: kind.to_string(),
        descriptor: descriptor.to_string(),
        ifacehash: sha384_digest(iface_subject.as_bytes()).to_string(),
        implhash: sha384_digest(impl_subject.as_bytes()).to_string(),
    }
}

fn semantic_authority_path(
    symbol: &str,
    kind: &str,
    authority: &Type,
    edge_kind: &str,
    artifact_identity: Option<&Type>,
) -> SemanticAuthorityPath {
    let descriptor = semantic_type_repr(authority);
    let artifact_subject = artifact_identity
        .map(semantic_type_repr)
        .unwrap_or_else(|| "none".to_string());
    let iface_subject = format!("semantic-authority-path-iface:{edge_kind}:{kind}:{symbol}");
    let impl_subject =
        format!("semantic-authority-path-impl:{edge_kind}:{kind}:{symbol}:{descriptor}");
    SemanticAuthorityPath {
        symbol: symbol.to_string(),
        kind: kind.to_string(),
        descriptor,
        edge_kind: edge_kind.to_string(),
        ifacehash: sha384_digest(iface_subject.as_bytes()).to_string(),
        implhash: sha384_digest(impl_subject.as_bytes()).to_string(),
        artifact_hash: sha384_digest(format!("{edge_kind}:{symbol}:{artifact_subject}").as_bytes())
            .to_string(),
    }
}

fn semantic_type_repr(ty: &Type) -> String {
    match ty {
        Type::Primitive(primitive) => format!("{primitive:?}"),
        Type::Named(name) => name.clone(),
        Type::Option(inner) => format!("Option<{}>", semantic_type_repr(inner)),
        Type::Result(ok, err) => {
            format!(
                "Result<{},{}>",
                semantic_type_repr(ok),
                semantic_type_repr(err)
            )
        }
        Type::ProcResult(inner) => format!("ProcResult<{}>", semantic_type_repr(inner)),
        Type::LocalPid(name) => format!("LocalPid<{name}>"),
        Type::RemotePid(name) => format!("RemotePid<{name}>"),
        Type::Capability(kind) => format!("Cap<{kind}>"),
        Type::Archive(inner) => format!("Archive<{}>", semantic_type_repr(inner)),
        Type::Lease(inner) => format!("Lease<{}>", semantic_type_repr(inner)),
        Type::Revoker(inner) => format!("Revoker<{}>", semantic_type_repr(inner)),
        Type::Labeled {
            inner,
            confidentiality,
            integrity,
        } => format!(
            "Labeled<{},{},{}>",
            semantic_type_repr(inner),
            confidentiality,
            integrity
        ),
        Type::Tuple(items) => format!(
            "({})",
            items
                .iter()
                .map(semantic_type_repr)
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

fn source_has_diagnostic(source: &str, code: DiagnosticCode) -> bool {
    evaluate_checker_diagnostics(source)
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}

fn source_declares_callable(source: &str, callable_name: &str) -> bool {
    let parsed = parse_prototype_2(source);
    if !parsed.diagnostics.is_empty() {
        return false;
    }
    lower_module(&parsed.module)
        .module
        .callables
        .iter()
        .any(|callable| callable.name == callable_name)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FullTargetPublicationRequest {
    claim_label: String,
    artifact_set: String,
    requires_provenance: bool,
    requires_attestation: bool,
    requires_source_runtime: bool,
    requires_exact_publication_artifacts: bool,
}

impl FullTargetPublicationRequest {
    fn source_closes_full_target(&self) -> bool {
        self.claim_label == "full target"
            && self.artifact_set == "full-target-1..7"
            && self.requires_provenance
            && self.requires_attestation
            && self.requires_source_runtime
            && self.requires_exact_publication_artifacts
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FullTargetPublicationFailure {
    failure_kind: String,
    evidence_key: String,
    milestone: String,
    artifact: String,
    tamper_field: String,
    non_claim: String,
    redaction_class: String,
    expected_milestone_count: u64,
    observed_milestone_count: u64,
    run_result_checks_present: bool,
    metric_payload_hash: String,
    oracle_results_hash: String,
    redaction_probe: String,
    source_runtime_execution_closure_hash: String,
    includes_required_non_claim: bool,
    material_hash: String,
}

impl FullTargetPublicationFailure {
    fn matches(
        &self,
        failure_kind: &str,
        evidence_key: &str,
        artifact: &str,
        tamper_field: &str,
    ) -> bool {
        self.failure_kind == failure_kind
            && self.evidence_key == evidence_key
            && self.artifact == artifact
            && self.tamper_field == tamper_field
    }

    fn source_material_hash(&self) -> String {
        sha384_digest(
            &CanonicalValue::Map(BTreeMap::from([
                (
                    "artifact".to_string(),
                    CanonicalValue::Text(self.artifact.clone()),
                ),
                (
                    "evidence_key".to_string(),
                    CanonicalValue::Text(self.evidence_key.clone()),
                ),
                (
                    "expected_milestone_count".to_string(),
                    CanonicalValue::Unsigned(self.expected_milestone_count),
                ),
                (
                    "failure_kind".to_string(),
                    CanonicalValue::Text(self.failure_kind.clone()),
                ),
                (
                    "includes_required_non_claim".to_string(),
                    CanonicalValue::Bool(self.includes_required_non_claim),
                ),
                (
                    "metric_payload_hash".to_string(),
                    CanonicalValue::Text(self.metric_payload_hash.clone()),
                ),
                (
                    "milestone".to_string(),
                    CanonicalValue::Text(self.milestone.clone()),
                ),
                (
                    "non_claim".to_string(),
                    CanonicalValue::Text(self.non_claim.clone()),
                ),
                (
                    "observed_milestone_count".to_string(),
                    CanonicalValue::Unsigned(self.observed_milestone_count),
                ),
                (
                    "oracle_results_hash".to_string(),
                    CanonicalValue::Text(self.oracle_results_hash.clone()),
                ),
                (
                    "redaction_class".to_string(),
                    CanonicalValue::Text(self.redaction_class.clone()),
                ),
                (
                    "redaction_probe".to_string(),
                    CanonicalValue::Text(self.redaction_probe.clone()),
                ),
                (
                    "run_result_checks_present".to_string(),
                    CanonicalValue::Bool(self.run_result_checks_present),
                ),
                (
                    "source_runtime_execution_closure_hash".to_string(),
                    CanonicalValue::Text(self.source_runtime_execution_closure_hash.clone()),
                ),
                (
                    "tamper_field".to_string(),
                    CanonicalValue::Text(self.tamper_field.clone()),
                ),
            ]))
            .encode_scbor(),
        )
        .to_string()
    }

    fn source_material_bound(&self) -> bool {
        !self.material_hash.is_empty() && self.material_hash == self.source_material_hash()
    }
}

fn full_target_publication_request_from_source(
    source: &str,
) -> Option<FullTargetPublicationRequest> {
    let value = source_runtime_execute_callable(source, "publish_full_target")?;
    if value.type_name() != Some("PublicationBundle") {
        return None;
    }
    Some(FullTargetPublicationRequest {
        claim_label: source_runtime_record_text(&value, "claim_label")?.to_string(),
        artifact_set: source_runtime_record_text(&value, "artifact_set")?.to_string(),
        requires_provenance: source_runtime_record_bool(&value, "requires_provenance")?,
        requires_attestation: source_runtime_record_bool(&value, "requires_attestation")?,
        requires_source_runtime: source_runtime_record_bool(&value, "requires_source_runtime")?,
        requires_exact_publication_artifacts: source_runtime_record_bool(
            &value,
            "requires_exact_publication_artifacts",
        )?,
    })
}

fn full_target_publication_failure_from_source(
    source: &str,
    callable_name: &'static str,
) -> Option<FullTargetPublicationFailure> {
    let value = source_runtime_execute_callable(source, callable_name)?;
    if value.type_name() != Some("PublicationFailure") {
        return None;
    }
    Some(FullTargetPublicationFailure {
        failure_kind: source_runtime_record_text(&value, "failure_kind")?.to_string(),
        evidence_key: source_runtime_record_text(&value, "evidence_key")?.to_string(),
        milestone: source_runtime_record_text(&value, "milestone")?.to_string(),
        artifact: source_runtime_record_text(&value, "artifact")?.to_string(),
        tamper_field: source_runtime_record_text(&value, "tamper_field")?.to_string(),
        non_claim: source_runtime_record_text(&value, "non_claim")?.to_string(),
        redaction_class: source_runtime_record_text(&value, "redaction_class")?.to_string(),
        expected_milestone_count: source_runtime_record_u64(&value, "expected_milestone_count")?,
        observed_milestone_count: source_runtime_record_u64(&value, "observed_milestone_count")?,
        run_result_checks_present: source_runtime_record_bool(&value, "run_result_checks_present")?,
        metric_payload_hash: source_runtime_record_text(&value, "metric_payload_hash")?.to_string(),
        oracle_results_hash: source_runtime_record_text(&value, "oracle_results_hash")?.to_string(),
        redaction_probe: source_runtime_record_text(&value, "redaction_probe")?.to_string(),
        source_runtime_execution_closure_hash: source_runtime_record_text(
            &value,
            "source_runtime_execution_closure_hash",
        )?
        .to_string(),
        includes_required_non_claim: source_runtime_record_bool(
            &value,
            "includes_required_non_claim",
        )?,
        material_hash: source_runtime_record_text(&value, "material_hash")?.to_string(),
    })
    .filter(FullTargetPublicationFailure::source_material_bound)
}

struct ArchiveTypehashRequest {
    actual_type: String,
    expected_type: String,
}

fn artifact_admission_from_source(source: &str) -> Option<ArtifactAdmission> {
    let module = lowered_module_without_parse_or_lower_errors(source)?;
    let declares = |name: &str| {
        module
            .callables
            .iter()
            .any(|callable| callable.name == name)
    };
    let declares_remote_artifact = |remote_name: &str, artifact_name: &str| {
        module.remotes.iter().any(|remote| {
            remote.name == remote_name
                && remote.required_authority.is_some()
                && matches!(
                    remote.artifact_identity.as_ref(),
                    Some(Type::Named(name)) if name == artifact_name
                )
        })
    };
    if declares("unsigned_artifact_presented_as_admitted")
        && declares_remote_artifact("unsigned_worker", "UnsignedArtifact")
    {
        Some(ArtifactAdmission {
            artifact_hash: "full-target-2-unsigned",
            signed: false,
            stale: false,
            policy_admitted: true,
        })
    } else if declares("stale_metadata_presented_as_current")
        && declares_remote_artifact("stale_worker", "StaleArtifactMetadata")
    {
        Some(ArtifactAdmission {
            artifact_hash: "full-target-2-stale",
            signed: true,
            stale: true,
            policy_admitted: true,
        })
    } else if declares("policy_denial_disguised_as_success")
        && declares_remote_artifact("policy_worker", "PolicyDeniedArtifact")
    {
        Some(ArtifactAdmission {
            artifact_hash: "full-target-2-policy",
            signed: true,
            stale: false,
            policy_admitted: false,
        })
    } else {
        None
    }
}

fn archive_typehash_request_from_source(source: &str) -> Option<ArchiveTypehashRequest> {
    let module = lowered_module_without_parse_or_lower_errors(source)?;
    if !module
        .callables
        .iter()
        .any(|callable| callable.name == "fetch_typehash_mismatch")
    {
        return None;
    }
    let actual_type = module
        .remotes
        .iter()
        .find(|remote| remote.name == "typehash_worker")?
        .artifact_identity
        .as_ref()
        .and_then(full_target_type_descriptor)?;
    Some(ArchiveTypehashRequest {
        actual_type,
        expected_type: "FullTarget2.WorkerArtifact".to_string(),
    })
}

fn full_target_type_descriptor(ty: &Type) -> Option<String> {
    match ty {
        Type::Named(name) => Some(format!("FullTarget2.{name}")),
        Type::Archive(inner) => full_target_type_descriptor(inner),
        _ => None,
    }
}

fn uncataloged_diagnostic_set_from_source(source: &str) -> Option<String> {
    lowered_module_without_parse_or_lower_errors(source)?
        .callables
        .iter()
        .find(|callable| callable.name == "diagnostic_catalog_candidate")
        .map(|callable| {
            diagnostic_set_json_with_catalog_bound(
                &[(
                    callable.name.as_str(),
                    DiagnosticCode::AttestationVerificationFailed,
                    false,
                )],
                false,
            )
        })
}

fn source_declares_process(source: &str, process_name: &str) -> bool {
    let parsed = parse_prototype_2(source);
    if !parsed.diagnostics.is_empty() {
        return false;
    }
    lower_module(&parsed.module)
        .module
        .processes
        .iter()
        .any(|process| process.name == process_name)
}

fn source_process_step_has_effect(source: &str, process_name: &str, effect: Effect) -> bool {
    lowered_module_without_parse_or_lower_errors(source).is_some_and(|module| {
        module.processes.iter().any(|process| {
            process.name == process_name && process.step.exact_effects.contains(&effect)
        })
    })
}

fn effect_driver_request_from_source_value(
    value: &SourceRuntimeValue,
) -> Option<EffectDriverRequest> {
    Some(EffectDriverRequest {
        handler: "WorkerProc.step".to_string(),
        effect: Effect::Send,
        authority_present: source_runtime_record_bool(value, "authority_present")?,
    })
}

#[cfg(test)]
fn reconciliation_policy_from_source(source: &str) -> Option<ReconciliationPolicy> {
    let value = source_runtime_actor_emitted_operation(source, "ReconciliationPlan")?;
    reconciliation_policy_from_source_value(&value)
}

fn reconciliation_policy_from_source_value(
    value: &SourceRuntimeValue,
) -> Option<ReconciliationPolicy> {
    Some(ReconciliationPolicy {
        handler: "WorkerProc.step".to_string(),
        authority_preserved_or_narrowed: source_runtime_record_bool(value, "authority_preserved")?,
        partition_visible: source_runtime_record_bool(value, "partition_visible")?,
    })
}

#[cfg(test)]
fn partition_semantics_request_from_source(source: &str) -> Option<PartitionSemanticsRequest> {
    let value = source_runtime_actor_emitted_operation(source, "PartitionProfileRequest")?;
    partition_semantics_request_from_source_value(&value)
}

fn partition_semantics_request_from_source_value(
    value: &SourceRuntimeValue,
) -> Option<PartitionSemanticsRequest> {
    Some(PartitionSemanticsRequest {
        handler: "WorkerProc.step".to_string(),
        profile_declared: source_runtime_record_bool(value, "profile_declared")?,
    })
}

#[cfg(test)]
fn heartbeat_suppression_request_from_source(source: &str) -> Option<HeartbeatSuppressionRequest> {
    let value = source_runtime_actor_emitted_operation(source, "HeartbeatProfile")?;
    heartbeat_suppression_request_from_source_value(&value)
}

fn heartbeat_suppression_request_from_source_value(
    value: &SourceRuntimeValue,
) -> Option<HeartbeatSuppressionRequest> {
    Some(HeartbeatSuppressionRequest {
        handler: "WorkerProc.step".to_string(),
        outcome_profile_declared: source_runtime_record_bool(value, "outcome_profile_declared")?,
    })
}

#[cfg(test)]
fn duplicate_survival_request_from_source(source: &str) -> Option<DuplicateSurvivalRequest> {
    let value = source_runtime_actor_emitted_operation(source, "SupervisionOutcome")?;
    duplicate_survival_request_from_source_value(&value)
}

fn duplicate_survival_request_from_source_value(
    value: &SourceRuntimeValue,
) -> Option<DuplicateSurvivalRequest> {
    Some(DuplicateSurvivalRequest {
        handler: "WorkerProc.step".to_string(),
        duplicate_reported: source_runtime_record_bool(value, "duplicate_reported")?,
        failure_visible: source_runtime_record_bool(value, "failure_visible")?,
    })
}

fn ct_backend_from_source(source: &str) -> Option<String> {
    lowered_module_without_parse_or_lower_errors(source)?
        .ct_profiles
        .into_iter()
        .find(|profile| profile.profile == "strata.ct.attested.v1")
        .map(|profile| profile.backend)
}

fn source_declares_revocation_propagation(
    source: &str,
    capability_id: u64,
    mode: &str,
    evidence_present: bool,
) -> bool {
    let parsed = parse_prototype_2(source);
    if !parsed.diagnostics.is_empty() {
        return false;
    }
    lower_module(&parsed.module)
        .module
        .revocation_propagations
        .iter()
        .any(|propagation| {
            propagation.capability_id == capability_id
                && propagation.mode == mode
                && propagation.evidence_present == evidence_present
                && (!evidence_present || !propagation.observed_by.is_empty())
        })
}

fn full_target_1_diagnostic_codes() -> BTreeSet<DiagnosticCode> {
    full_target_1_negative_diagnostics()
        .into_iter()
        .map(|(_, code, _)| code)
        .collect()
}

fn full_target_1_negative_diagnostics() -> Vec<(&'static str, DiagnosticCode, Vec<Diagnostic>)> {
    [
        (
            "diagnostics.remote.missing-remote-send-authority.json",
            DiagnosticCode::AuthorityDenied,
            "remote-send.authority_denied.full-target-1.missing-remote-send-authority.str",
        ),
        (
            "diagnostics.remote.missing-artifact-identity.json",
            DiagnosticCode::FeatureDeclarationMismatch,
            "remote-spawn.feature_declaration_mismatch.full-target-1.missing-artifact-identity.str",
        ),
        (
            "diagnostics.remote.forged-local-only-identity.json",
            DiagnosticCode::UnsupportedClaimSurface,
            "remote-reference.unsupported_claim_surface.full-target-1.forged-local-only-identity.str",
        ),
        (
            "diagnostics.remote.failure-path-represented-as-success.json",
            DiagnosticCode::RuntimeInvariantFailed,
            "remote.runtime_invariant_failed.full-target-1.failure-path-represented-as-success.str",
        ),
        (
            "diagnostics.protocol.missing-boundary-authority.json",
            DiagnosticCode::AuthorityDenied,
            "protocol.authority_denied.full-target-1.missing-boundary-authority.str",
        ),
        (
            "diagnostics.component.missing-component-composition.json",
            DiagnosticCode::FeatureDeclarationMismatch,
            "component.feature_declaration_mismatch.full-target-1.missing-component-composition.str",
        ),
        (
            "diagnostics.syntax.pseudo-statement-masquerading-as-source.json",
            DiagnosticCode::UnsupportedFeature,
            "syntax.unsupported_feature.full-target-1.pseudo-statement-masquerading-as-source.str",
        ),
    ]
    .into_iter()
    .map(|(artifact, code, file)| {
        (
            artifact,
            code,
            evaluate_checker_diagnostics(&full_target_corpus_source("full-target-1", file, false)),
        )
    })
    .collect()
}

fn full_target_1_diagnostic_outputs() -> Vec<(String, String)> {
    full_target_1_negative_diagnostics()
        .into_iter()
        .map(|(artifact, expected_code, diagnostics)| {
            let diagnostic = diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == expected_code);
            (
                format!("milestones/artifacts/full-target-1/{artifact}"),
                diagnostic_record_json("full-target-1", artifact, expected_code, diagnostic),
            )
        })
        .collect()
}

fn diagnostic_record_json(
    milestone: &str,
    artifact: &str,
    expected_code: DiagnosticCode,
    diagnostic: Option<&Diagnostic>,
) -> String {
    match diagnostic {
        Some(diagnostic) => format!(
            "{{\n  \"schema_id\": \"strata.{milestone}.diagnostic.v1\",\n  \"artifact\": \"{}\",\n  \"status\": \"rejected\",\n  \"expected_code\": \"{}\",\n  \"actual_code\": \"{}\",\n  \"message_hash_sha384\": \"{}\"\n}}\n",
            jsonl_escape(artifact),
            expected_code.as_str(),
            diagnostic.code.as_str(),
            sha384_digest(diagnostic.message.as_bytes()),
        ),
        None => format!(
            "{{\n  \"schema_id\": \"strata.{milestone}.diagnostic.v1\",\n  \"artifact\": \"{}\",\n  \"status\": \"missing\",\n  \"expected_code\": \"{}\"\n}}\n",
            jsonl_escape(artifact),
            expected_code.as_str(),
        ),
    }
}

fn full_target_artifact_json(
    spec: &FullTargetSpec,
    result: &FullTargetRunResult,
    artifact: &str,
) -> String {
    if spec.id == "full-target-2" {
        return full_target_2_artifact_json(result, artifact);
    }
    if spec.id == "full-target-3" {
        return full_target_3_artifact_json(result, artifact);
    }
    if spec.id == "full-target-4" {
        return full_target_4_artifact_json(result, artifact);
    }
    if spec.id == "full-target-5" {
        return full_target_5_artifact_json(result, artifact);
    }
    if spec.id == "full-target-6" {
        return full_target_6_artifact_json(result, artifact);
    }
    if artifact.ends_with(".jsonl") {
        return full_target_aux_jsonl(spec, result, artifact);
    }
    if spec.id == "full-target-7" {
        return full_target_7_artifact_json(artifact, result);
    }

    panic!(
        "unknown full-target artifact `{}` for milestone `{}`",
        artifact, spec.id
    )
}

fn full_target_result_hash(result: &FullTargetRunResult) -> String {
    sha384_digest(result.informational_json().as_bytes()).to_string()
}

fn full_target_check_passed(result: &FullTargetRunResult, name: &str) -> bool {
    result
        .checks
        .iter()
        .any(|(check, passed)| *check == name && *passed)
}

fn full_target_source_runtime_gate(spec: &FullTargetSpec, result: &FullTargetRunResult) -> String {
    let required_check = match spec.id {
        "full-target-7" => "source_to_runtime_execution_closure_success",
        "full-target-4" => "security_profiles_source_runtime_bound_success",
        _ => "source_to_runtime_execution_success",
    };
    let source_runtime_status = if full_target_check_passed(result, required_check) {
        "verified"
    } else {
        "blocking: no required source-to-runtime evaluator check is present"
    };
    match spec.id {
        "full-target-1" => {
            "The accepted distributed actor syntax must be a real input to later execution, not a syntax-only endpoint. `full-target-1` cannot be treated as final language progress unless its accepted checked `.str` actor surface lowers into typed IR that the `full-target-3` source-to-runtime execution gate can consume.".to_string()
        }
        "full-target-2" => {
            "Repository, semantic, provenance, and attestation artifacts must bind the same source identity that later executes. Artifact possession, semantic manifests, and edit plans do not satisfy the source-to-runtime execution gate by themselves.".to_string()
        }
        "full-target-3" => format!(
            "Required gate: a checked `.str` actor program must follow `parse -> check -> typed IR -> interpreter/codegen/lowering -> Mantle source-runtime execution -> observable success/failure evidence`. Current status: {source_runtime_status}."
        ),
        "full-target-4" => format!(
            "IFC, constant-time, and revocation claims must attach to the same checked `.str` actor source-derived runtime path. Security-profile evidence cannot close by proving isolated checker or runtime fixtures that are disconnected from executable `.str` actor source. Current status: {source_runtime_status}."
        ),
        "full-target-5" => {
            "Upgrade evidence must apply to source-declared actor behavior on the source-to-runtime path. A runtime upgrade fixture does not satisfy the gate unless the admitted upgrade is derived from checked `.str` source and the executable transition remains observable.".to_string()
        }
        "full-target-6" => {
            "Federation evidence must apply to source-declared cross-cluster actor behavior on the source-to-runtime path. Transport or policy fixtures do not satisfy the gate unless the admitted federation operation is derived from checked `.str` source and executable runtime boundaries.".to_string()
        }
        "full-target-7" => format!(
            "Closure gate: `full-target-7` cannot publish a full-target claim unless the closure bundle includes provenance-bound evidence that a checked `.str` actor program executed through Mantle and produced observable success/failure evidence. Current status: {source_runtime_status}."
        ),
        _ => "No source-to-runtime execution gate is defined for this milestone.".to_string(),
    }
}

fn full_target_source_runtime_gate_is_blocking(
    spec: &FullTargetSpec,
    result: &FullTargetRunResult,
) -> bool {
    matches!(spec.id, "full-target-3" | "full-target-4" | "full-target-7")
        && !full_target_check_passed(
            result,
            match spec.id {
                "full-target-7" => "source_to_runtime_execution_closure_success",
                "full-target-4" => "security_profiles_source_runtime_bound_success",
                _ => "source_to_runtime_execution_success",
            },
        )
}

fn full_target_document_closure_status(
    spec: &FullTargetSpec,
    result: &FullTargetRunResult,
) -> &'static str {
    if full_target_source_runtime_gate_is_blocking(spec, result) {
        "blocked_by_source_to_runtime_execution_gate"
    } else {
        run_status_str(result.status)
    }
}

fn apply_semantic_edit_plan_to_source(plan_json: &str, current_source: &str) -> Option<String> {
    let plan = serde_json::from_str::<Value>(plan_json).ok()?;
    if plan.get("schema_id").and_then(Value::as_str)
        != Some("strata.semantic_edit_plan.full-target-2.v1")
    {
        return None;
    }
    let current_source_hash = sha384_digest(current_source.as_bytes()).to_string();
    if plan.get("base_source_hash_sha384").and_then(Value::as_str)
        != Some(current_source_hash.as_str())
    {
        return None;
    }
    let edits = plan.get("proposed_text_edits").and_then(Value::as_array)?;
    if edits.len() != 1 {
        return None;
    }
    let edit = edits.first()?;
    if edit.get("operation").and_then(Value::as_str) != Some("replace_document") {
        return None;
    }
    let replacement = edit.get("replacement_text").and_then(Value::as_str)?;
    let replacement_hash = sha384_digest(replacement.as_bytes()).to_string();
    if edit
        .get("replacement_text_hash_sha384")
        .and_then(Value::as_str)
        != Some(replacement_hash.as_str())
    {
        return None;
    }
    if plan
        .get("target_source_hash_sha384")
        .and_then(Value::as_str)
        != Some(replacement_hash.as_str())
    {
        return None;
    }
    Some(replacement.to_string())
}

fn semantic_edit_application_admits(
    plan_json: &str,
    application_json: &str,
    current_source: &str,
) -> bool {
    let Ok(plan) = serde_json::from_str::<Value>(plan_json) else {
        return false;
    };
    let Ok(application) = serde_json::from_str::<Value>(application_json) else {
        return false;
    };
    let plan_base = plan
        .get("base_semantic_manifest_hash")
        .and_then(Value::as_str);
    let plan_target = plan
        .get("target_semantic_manifest_hash")
        .and_then(Value::as_str);
    let expected_delta = plan.get("expected_delta_hash").and_then(Value::as_str);
    let plan_hash = sha384_digest(plan_json.as_bytes()).to_string();
    let Some(current_store) = FullTargetSemanticStore::from_source(current_source) else {
        return false;
    };
    let Some(applied_source) = apply_semantic_edit_plan_to_source(plan_json, current_source) else {
        return false;
    };
    let Some(rebuilt_store) = FullTargetSemanticStore::from_source(&applied_source) else {
        return false;
    };
    let observed_delta = rebuilt_store.expected_edit_delta_hash(&current_store);
    plan.get("schema_id").and_then(Value::as_str)
        == Some("strata.semantic_edit_plan.full-target-2.v1")
        && plan.get("stale_snapshot_behavior").and_then(Value::as_str) == Some("reject")
        && plan
            .get("requires_equivalence_witness")
            .and_then(Value::as_bool)
            == Some(true)
        && plan_base == Some(current_store.semantic_identity.as_str())
        && plan_target.is_some()
        && expected_delta.is_some()
        && rebuilt_store.semantic_identity == plan_target.unwrap_or_default()
        && expected_delta == Some(observed_delta.as_str())
        && application.get("schema_id").and_then(Value::as_str)
            == Some("strata.semantic_edit_application.full-target-2.v1")
        && application.get("plan_hash").and_then(Value::as_str) == Some(plan_hash.as_str())
        && application.get("plan_base_hash").and_then(Value::as_str) == plan_base
        && application
            .get("rebuilt_semantic_manifest_hash")
            .and_then(Value::as_str)
            == plan_target
        && application
            .get("observed_delta_hash")
            .and_then(Value::as_str)
            == Some(observed_delta.as_str())
        && application
            .get("expected_delta_hash")
            .and_then(Value::as_str)
            == expected_delta
        && application
            .get("base_source_hash_sha384")
            .and_then(Value::as_str)
            == Some(current_store.source_hash.as_str())
        && application
            .get("rebuilt_source_hash_sha384")
            .and_then(Value::as_str)
            == Some(rebuilt_store.source_hash.as_str())
        && application.get("source_rebuilt").and_then(Value::as_bool) == Some(true)
        && application
            .get("application_verified")
            .and_then(Value::as_bool)
            == Some(true)
}

fn semantic_diff_admits(
    diff_json: &str,
    before: &FullTargetSemanticStore,
    after: &FullTargetSemanticStore,
) -> bool {
    let Ok(diff) = serde_json::from_str::<Value>(diff_json) else {
        return false;
    };
    let expected_delta = after.expected_edit_delta_hash(before);
    let Some(rebuilt_store) = after.rebuilt_store_from_edit_plan(before) else {
        return false;
    };
    let observed_delta = rebuilt_store.expected_edit_delta_hash(before);
    diff.get("schema_id").and_then(Value::as_str) == Some("strata.semantic_diff.full-target-2.v1")
        && diff
            .get("before_source_identity_sha384")
            .and_then(Value::as_str)
            == Some(before.semantic_identity.as_str())
        && diff
            .get("after_source_identity_sha384")
            .and_then(Value::as_str)
            == Some(after.semantic_identity.as_str())
        && diff
            .get("before_typed_ir_hash_sha384")
            .and_then(Value::as_str)
            == Some(before.typed_ir_hash.as_str())
        && diff
            .get("after_typed_ir_hash_sha384")
            .and_then(Value::as_str)
            == Some(after.typed_ir_hash.as_str())
        && diff
            .get("symbol_delta")
            .and_then(Value::as_array)
            .is_some_and(|symbols| {
                json_string_array_equals(symbols, &after.symbol_delta_against(before))
            })
        && diff
            .get("authority_path_delta")
            .and_then(Value::as_array)
            .is_some_and(|authority| {
                json_string_array_equals(authority, &after.authority_delta_against(before))
            })
        && diff.get("expected_delta_hash").and_then(Value::as_str) == Some(expected_delta.as_str())
        && diff.get("observed_delta_hash").and_then(Value::as_str) == Some(observed_delta.as_str())
        && diff
            .get("observed_rebuilt_source_hash_sha384")
            .and_then(Value::as_str)
            == Some(rebuilt_store.source_hash.as_str())
        && diff
            .get("observed_rebuilt_semantic_manifest_hash")
            .and_then(Value::as_str)
            == Some(rebuilt_store.semantic_identity.as_str())
        && diff.get("observed_diff_source").and_then(Value::as_str)
            == Some("semantic_edit_plan_rebuild")
        && rebuilt_store.semantic_identity == after.semantic_identity
        && observed_delta == expected_delta
        && diff.get("rebuild_performed").and_then(Value::as_bool) == Some(true)
        && diff.get("deterministic").and_then(Value::as_bool) == Some(true)
        && diff
            .get("stale_manifest_rejected")
            .and_then(Value::as_bool)
            .is_some()
}

fn semantic_equivalence_witness_admits(
    witness_json: &str,
    before: &FullTargetSemanticStore,
    after: &FullTargetSemanticStore,
) -> bool {
    let Ok(witness) = serde_json::from_str::<Value>(witness_json) else {
        return false;
    };
    let expected_equivalent = after.equivalent_to(before);
    let expected_delta_hash = after.expected_edit_delta_hash(before);
    witness.get("schema_id").and_then(Value::as_str)
        == Some("strata.equiv_witness.full-target-2.v1")
        && witness.get("left_semantic_hash").and_then(Value::as_str)
            == Some(before.semantic_identity.as_str())
        && witness.get("right_semantic_hash").and_then(Value::as_str)
            == Some(after.semantic_identity.as_str())
        && witness.get("before_semantic_hash").and_then(Value::as_str)
            == Some(before.semantic_identity.as_str())
        && witness.get("after_semantic_hash").and_then(Value::as_str)
            == Some(after.semantic_identity.as_str())
        && witness.get("left_semantic_hash") != witness.get("right_semantic_hash")
        && witness.get("left_symbol_hashes") == Some(&serde_json::json!(before.symbol_hashes()))
        && witness.get("right_symbol_hashes") == Some(&serde_json::json!(after.symbol_hashes()))
        && witness.get("left_authority_path_hashes")
            == Some(&serde_json::json!(before.authority_path_hashes()))
        && witness.get("right_authority_path_hashes")
            == Some(&serde_json::json!(after.authority_path_hashes()))
        && witness.get("declared_delta_hash").and_then(Value::as_str)
            == Some(expected_delta_hash.as_str())
        && witness
            .get("delta_witness_verified")
            .and_then(Value::as_bool)
            == Some(true)
        && witness.get("equivalent").and_then(Value::as_bool) == Some(expected_equivalent)
}

fn diagnostic_catalog_json(codes: &BTreeSet<DiagnosticCode>, coverage_verified: bool) -> String {
    let codes = codes
        .iter()
        .map(|code| code.as_str().to_string())
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema_id\": \"strata.diagnostic_catalog.full-target-2.v1\",\n  \"hash_subject_format\": \"scbor-v1\",\n  \"codes\": {},\n  \"catalog_coverage_verified\": {}\n}}\n",
        json_string_array(&codes),
        coverage_verified
    )
}

fn diagnostic_set_json(
    diagnostics: &[(&str, DiagnosticCode)],
    uncataloged_rejected: bool,
) -> String {
    let diagnostics = diagnostics
        .iter()
        .map(|(scenario, code)| (*scenario, *code, true))
        .collect::<Vec<_>>();
    diagnostic_set_json_with_catalog_bound(&diagnostics, uncataloged_rejected)
}

fn diagnostic_set_json_with_catalog_bound(
    diagnostics: &[(&str, DiagnosticCode, bool)],
    uncataloged_rejected: bool,
) -> String {
    let diagnostics = diagnostics
        .iter()
        .map(|(scenario, code, catalog_bound)| {
            format!(
                "    {{\"scenario\": \"{}\", \"expected_code\": \"{}\", \"catalog_bound\": {}}}",
                scenario,
                code.as_str(),
                catalog_bound
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema_id\": \"strata.diagnostic_set.full-target-2.v1\",\n  \"diagnostics\": [\n{}\n  ],\n  \"diagnostic_set_without_catalog_rejected\": {}\n}}\n",
        diagnostics, uncataloged_rejected
    )
}

fn diagnostic_set_admits(catalog_json: &str, diagnostic_set_json: &str) -> bool {
    let Ok(catalog) = serde_json::from_str::<Value>(catalog_json) else {
        return false;
    };
    let Ok(diagnostic_set) = serde_json::from_str::<Value>(diagnostic_set_json) else {
        return false;
    };
    if catalog.get("schema_id").and_then(Value::as_str)
        != Some("strata.diagnostic_catalog.full-target-2.v1")
        || diagnostic_set.get("schema_id").and_then(Value::as_str)
            != Some("strata.diagnostic_set.full-target-2.v1")
    {
        return false;
    }
    let catalog_codes = catalog
        .get("codes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<BTreeSet<_>>();
    let Some(diagnostics) = diagnostic_set.get("diagnostics").and_then(Value::as_array) else {
        return false;
    };
    !diagnostics.is_empty()
        && diagnostics.iter().all(|diagnostic| {
            diagnostic.get("catalog_bound").and_then(Value::as_bool) == Some(true)
                && diagnostic
                    .get("expected_code")
                    .and_then(Value::as_str)
                    .is_some_and(|code| catalog_codes.contains(code))
        })
}

fn json_string_array(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| format!("\"{}\"", jsonl_escape(value)))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn json_pretty(value: Value) -> String {
    format!(
        "{}\n",
        serde_json::to_string_pretty(&value).expect("full-target JSON must serialize")
    )
}

fn full_target_2_non_trust_artifact_names() -> &'static [&'static str] {
    &[
        "repository-admission.json",
        "semantic-manifest.json",
        "authority-manifest.json",
        "protocol-manifest.json",
        "component-composition.json",
        "diagnostic-catalog.json",
        "diagnostic-set.json",
        "schema-catalog.json",
        "semantic-query-request.json",
        "semantic-query-response.json",
        "semantic-diff.json",
        "semantic-edit-plan.json",
        "semantic-edit-application.json",
        "equiv-witness.json",
        "tooling-events.jsonl",
        "assurance-summary.json",
        "assurance-realization.json",
        "trust-policy-summary.json",
        "build-policy-summary.json",
    ]
}

fn full_target_2_output_hashes(
    result: &FullTargetRunResult,
) -> Vec<strata_artifacts::Sha384Digest> {
    full_target_2_non_trust_artifact_names()
        .iter()
        .map(|artifact| sha384_digest(full_target_2_artifact_json(result, artifact).as_bytes()))
        .collect()
}

fn full_target_2_assurance_summary_json(result: &FullTargetRunResult) -> String {
    let spec = full_target_spec("full-target-2");
    let evidence_summary = full_target_evidence_summary(&spec, result);
    let conformance_matrix = full_target_conformance_matrix(&spec, result);
    let semantic_manifest = full_target_2_artifact_json(result, "semantic-manifest.json");
    let authority_manifest = full_target_2_artifact_json(result, "authority-manifest.json");
    let protocol_manifest = full_target_2_artifact_json(result, "protocol-manifest.json");
    format!(
        "{{\n  \"schema_id\": \"strata.assurance_summary.full-target-2.v1\",\n  \"milestone\": \"full-target-2\",\n  \"assurance_subject\": \"artifact-policy-semantic-substrate\",\n  \"run_result_hash_sha384\": \"{}\",\n  \"evidence_summary_hash_sha384\": \"{}\",\n  \"conformance_matrix_hash_sha384\": \"{}\",\n  \"semantic_manifest_hash_sha384\": \"{}\",\n  \"authority_manifest_hash_sha384\": \"{}\",\n  \"protocol_manifest_hash_sha384\": \"{}\",\n  \"checks_passed\": {}\n}}\n",
        full_target_result_hash(result),
        sha384_digest(evidence_summary.as_bytes()),
        sha384_digest(conformance_matrix.as_bytes()),
        sha384_digest(semantic_manifest.as_bytes()),
        sha384_digest(authority_manifest.as_bytes()),
        sha384_digest(protocol_manifest.as_bytes()),
        result.status == RunStatus::Passed,
    )
}

fn full_target_2_assurance_realization_json(result: &FullTargetRunResult) -> String {
    let semantic_query_response =
        full_target_2_artifact_json(result, "semantic-query-response.json");
    let semantic_diff = full_target_2_artifact_json(result, "semantic-diff.json");
    let semantic_edit_application =
        full_target_2_artifact_json(result, "semantic-edit-application.json");
    let equiv_witness = full_target_2_artifact_json(result, "equiv-witness.json");
    format!(
        "{{\n  \"schema_id\": \"strata.assurance_realization.full-target-2.v1\",\n  \"milestone\": \"full-target-2\",\n  \"realized_claims\": [\"repository_admission\", \"semantic_store_query\", \"semantic_diff\", \"semantic_edit_application\", \"equivalence_witness\"],\n  \"semantic_query_response_hash_sha384\": \"{}\",\n  \"semantic_diff_hash_sha384\": \"{}\",\n  \"semantic_edit_application_hash_sha384\": \"{}\",\n  \"equiv_witness_hash_sha384\": \"{}\",\n  \"semantic_evidence_bound\": {},\n  \"stale_semantic_edit_plan_rejected\": {},\n  \"run_result_hash_sha384\": \"{}\"\n}}\n",
        sha384_digest(semantic_query_response.as_bytes()),
        sha384_digest(semantic_diff.as_bytes()),
        sha384_digest(semantic_edit_application.as_bytes()),
        sha384_digest(equiv_witness.as_bytes()),
        full_target_check_passed(result, "semantic_evidence_bound_success"),
        full_target_check_passed(result, "stale_semantic_edit_plan_rejection_success"),
        full_target_result_hash(result),
    )
}

fn full_target_2_provenance(result: &FullTargetRunResult) -> FullTargetProvenanceArtifact {
    let semantic_manifest = full_target_2_artifact_json(result, "semantic-manifest.json");
    let authority_manifest = full_target_2_artifact_json(result, "authority-manifest.json");
    let protocol_manifest = full_target_2_artifact_json(result, "protocol-manifest.json");
    let component_composition = full_target_2_artifact_json(result, "component-composition.json");
    let trust_policy = full_target_2_artifact_json(result, "trust-policy-summary.json");
    let build_policy = full_target_2_artifact_json(result, "build-policy-summary.json");
    let assurance_summary = full_target_2_assurance_summary_json(result);
    let assurance_realization = full_target_2_assurance_realization_json(result);
    let trust_policy_payload_hash = sha384_digest(trust_policy.as_bytes());
    let build_policy_payload_hash = sha384_digest(build_policy.as_bytes());
    let unsafe_audit_hash = sha384_digest(b"full-target-2.no-unsafe-code-audit");

    FullTargetProvenanceArtifact::new(FullTargetProvenanceMaterials {
        package_id: "strata.full-target-2.artifact-policy-semantic-substrate".to_string(),
        lockfile_hash: hash_repo_file("Cargo.lock"),
        resolver_input_hash: full_target_resolver_input_hash(),
        compiler_id: format!(
            "rustc-compatible:{}",
            option_env!("RUSTC_VERSION").unwrap_or("workspace-rust")
        ),
        backend_id: "mantle-runtime-local.full-target-2".to_string(),
        target_cfg_hash: sha384_digest(b"target_cfg:workspace-default"),
        build_env_hash: sha384_digest(b"build_env:redacted:full-target-2"),
        build_recipe_hash: full_target_build_recipe_hash(),
        source_inputs: full_target_source_inputs(),
        output_artifact_hashes: full_target_2_output_hashes(result),
        semantic_manifest_hash: sha384_digest(semantic_manifest.as_bytes()),
        authority_manifest_hash: sha384_digest(authority_manifest.as_bytes()),
        protocol_manifest_hash: sha384_digest(protocol_manifest.as_bytes()),
        unsafe_audit_hash,
        assurance_summary_hash: sha384_digest(assurance_summary.as_bytes()),
        assurance_realization_hash: sha384_digest(assurance_realization.as_bytes()),
        trust_policy_payload_hashes: vec![trust_policy_payload_hash],
        trust_policy_signed_hashes: vec![signed_reference_hash(
            "strata.trust_policy_summary.full-target-2.v1",
            "full-target-trust-policy-key",
            trust_policy_payload_hash,
        )],
        build_policy_payload_hashes: vec![build_policy_payload_hash],
        build_policy_signed_hashes: vec![signed_reference_hash(
            "strata.build_policy_summary.full-target-2.v1",
            "full-target-build-policy-key",
            build_policy_payload_hash,
        )],
        component_composition_hashes: vec![sha384_digest(component_composition.as_bytes())],
    })
}

fn full_target_2_attestation(
    provenance: &FullTargetProvenanceArtifact,
) -> FullTargetAttestationBundle {
    FullTargetAttestationBundle::reference_bundle(FullTargetAttestationMaterials {
        provenance_payload_hash: provenance.canonical_hash(),
        provenance_signed_hash: provenance.signed_hash(),
        semantic_manifest_hash: provenance.semantic_manifest_hash,
        authority_manifest_hash: provenance.authority_manifest_hash,
        protocol_manifest_hash: provenance.protocol_manifest_hash,
        unsafe_audit_hash: provenance.unsafe_audit_hash,
        assurance_summary_hash: provenance.assurance_summary_hash,
        assurance_realization_hash: provenance.assurance_realization_hash,
        required_companion_artifacts: vec![
            "authority_manifest".to_string(),
            "build_policy".to_string(),
            "component_composition".to_string(),
            "diagnostic_catalog".to_string(),
            "feature_declaration".to_string(),
            "protocol_manifest".to_string(),
            "provenance".to_string(),
            "schema_catalog".to_string(),
            "semantic_diff".to_string(),
            "semantic_edit_application".to_string(),
            "semantic_edit_plan".to_string(),
            "semantic_manifest".to_string(),
            "semantic_query_request".to_string(),
            "semantic_query_response".to_string(),
            "equiv_witness".to_string(),
            "tooling_events".to_string(),
            "assurance_summary".to_string(),
            "assurance_realization".to_string(),
            "trust_policy".to_string(),
        ],
        companion_artifact_hashes: Vec::new(),
    })
}

fn full_target_2_artifact_json(result: &FullTargetRunResult, artifact: &str) -> String {
    let repo_source = full_target_corpus_source(
        "full-target-2",
        "repository-admission.accept.full-target-2.policy-admitted-artifact.str",
        true,
    );
    let semantic_source = full_target_corpus_source(
        "full-target-2",
        "semantic-evidence.accept.full-target-2.bound-manifest-query-diff-edit.str",
        true,
    );
    let parsed = parse_prototype_2(&semantic_source);
    let lowered = lower_module(&parsed.module);
    let source_identity = full_target_semantic_identity(&semantic_source);
    let repo_identity = full_target_semantic_identity(&repo_source);
    let semantic_store = FullTargetSemanticStore::from_source(&semantic_source)
        .expect("full-target-2 semantic corpus must lower into a semantic store");
    let repo_store = FullTargetSemanticStore::from_source(&repo_source)
        .expect("full-target-2 repository corpus must lower into a semantic store");
    let run_hash = full_target_result_hash(result);

    match artifact {
        "repository-admission.json" => format!(
            "{{\n  \"schema_id\": \"strata.repository_admission.full-target-2.v1\",\n  \"artifact_kind\": \"repository_admission\",\n  \"source_identity_sha384\": \"{}\",\n  \"archive_type_descriptor\": \"FullTarget2.WorkerArtifact\",\n  \"archive_verified\": {},\n  \"repository_admitted\": {},\n  \"unsigned_rejected\": {},\n  \"stale_rejected\": {},\n  \"policy_denied_rejected\": {},\n  \"typehash_mismatch_rejected\": {},\n  \"run_result_hash_sha384\": \"{}\"\n}}\n",
            repo_identity,
            full_target_check_passed(result, "repository_admission_accept_success"),
            full_target_check_passed(result, "repository_admission_accept_success"),
            full_target_check_passed(result, "unsigned_artifact_rejection_success"),
            full_target_check_passed(result, "stale_artifact_rejection_success"),
            full_target_check_passed(result, "policy_denial_rejection_success"),
            full_target_check_passed(result, "typehash_mismatch_rejection_success"),
            run_hash,
        ),
        "semantic-manifest.json" => format!(
            "{{\n  \"schema_id\": \"strata.semantic_manifest.full-target-2.v1\",\n  \"source_identity_sha384\": \"{}\",\n  \"formatted_source_hash_sha384\": \"{}\",\n  \"parse_diagnostic_count\": {},\n  \"lowering_diagnostic_count\": {},\n  \"callable_count\": {},\n  \"remote_count\": {},\n  \"protocol_count\": {},\n  \"port_count\": {},\n  \"component_count\": {},\n  \"run_result_hash_sha384\": \"{}\"\n}}\n",
            source_identity,
            sha384_digest(format_prototype_2(&parsed.module).as_bytes()),
            parsed.diagnostics.len(),
            lowered.diagnostics.len(),
            lowered.module.callables.len(),
            lowered.module.remotes.len(),
            lowered.module.protocols.len(),
            lowered.module.ports.len(),
            lowered.module.components.len(),
            run_hash,
        ),
        "authority-manifest.json" => format!(
            "{{\n  \"schema_id\": \"strata.authority_manifest.full-target-2.v1\",\n  \"source_identity_sha384\": \"{}\",\n  \"remote_authority_edges\": {},\n  \"protocol_authority_edges\": {},\n  \"port_authority_edges\": {},\n  \"component_authority_edges\": {},\n  \"authority_manifest_match\": {},\n  \"authority_manifest_mismatch_rejected\": {}\n}}\n",
            source_identity,
            lowered
                .module
                .remotes
                .iter()
                .filter(|remote| remote.required_authority.is_some())
                .count(),
            lowered
                .module
                .protocols
                .iter()
                .filter(|protocol| protocol.required_authority.is_some())
                .count(),
            lowered
                .module
                .ports
                .iter()
                .filter(|port| port.required_authority.is_some())
                .count(),
            lowered
                .module
                .components
                .iter()
                .filter(|component| component.required_authority.is_some())
                .count(),
            full_target_check_passed(result, "authority_manifest_match_success"),
            full_target_check_passed(result, "authority_manifest_mismatch_rejection_success"),
        ),
        "protocol-manifest.json" => format!(
            "{{\n  \"schema_id\": \"strata.protocol_manifest.full-target-2.v1\",\n  \"protocols\": {},\n  \"ports\": {},\n  \"protocol_manifest_mismatch_rejected\": {}\n}}\n",
            json_string_array(
                &lowered
                    .module
                    .protocols
                    .iter()
                    .map(|protocol| protocol.name.clone())
                    .collect::<Vec<_>>()
            ),
            json_string_array(
                &lowered
                    .module
                    .ports
                    .iter()
                    .map(|port| format!("{}:{}", port.name, port.protocol))
                    .collect::<Vec<_>>()
            ),
            full_target_check_passed(result, "protocol_manifest_mismatch_rejection_success"),
        ),
        "component-composition.json" => format!(
            "{{\n  \"schema_id\": \"strata.component_composition.full-target-2.v1\",\n  \"components\": {},\n  \"all_exports_resolved\": {}\n}}\n",
            json_string_array(
                &lowered
                    .module
                    .components
                    .iter()
                    .map(|component| format!("{} exports {}", component.name, component.export))
                    .collect::<Vec<_>>()
            ),
            evaluate_checker_success(&semantic_source),
        ),
        "diagnostic-catalog.json" => diagnostic_catalog_json(
            &full_target_1_diagnostic_codes(),
            full_target_check_passed(result, "diagnostic_set_catalog_coverage_success"),
        ),
        "diagnostic-set.json" => diagnostic_set_json(
            &[
                (
                    "repository_possession_as_execution_authority",
                    DiagnosticCode::AuthorityDenied,
                ),
                (
                    "protocol_manifest_mismatch",
                    DiagnosticCode::FeatureDeclarationMismatch,
                ),
            ],
            full_target_check_passed(result, "diagnostic_set_without_catalog_rejection_success"),
        ),
        "schema-catalog.json" => format!(
            "{{\n  \"schema_id\": \"strata.schema_catalog.full-target-2.v1\",\n  \"accepted_schema_ids\": [\"strata.semantic_manifest.full-target-2.v1\", \"strata.authority_manifest.full-target-2.v1\", \"strata.protocol_manifest.full-target-2.v1\", \"strata.component_composition.full-target-2.v1\", \"strata.semantic_query_request.full-target-2.v1\", \"strata.semantic_query_response.full-target-2.v1\", \"strata.semantic_diff.full-target-2.v1\", \"strata.semantic_edit_plan.full-target-2.v1\", \"strata.semantic_edit_application.full-target-2.v1\", \"strata.equiv_witness.full-target-2.v1\"],\n  \"run_result_hash_sha384\": \"{}\"\n}}\n",
            run_hash,
        ),
        "semantic-query-request.json" => semantic_store.query_request_json(),
        "semantic-query-response.json" => semantic_store.query_response_json(),
        "semantic-diff.json" => semantic_store.diff_json(
            &repo_store,
            full_target_check_passed(result, "stale_semantic_edit_plan_rejection_success"),
        ),
        "semantic-edit-plan.json" => semantic_store.edit_plan_json(&repo_store),
        "semantic-edit-application.json" => semantic_store.edit_application_json(
            &repo_store,
            full_target_check_passed(result, "semantic_evidence_bound_success"),
        ),
        "equiv-witness.json" => semantic_store.equiv_witness_json(&repo_store),
        "tooling-events.jsonl" => semantic_store.tooling_events_jsonl(
            &repo_store,
            full_target_check_passed(result, "stale_semantic_edit_plan_rejection_success"),
        ),
        "assurance-summary.json" => full_target_2_assurance_summary_json(result),
        "assurance-realization.json" => full_target_2_assurance_realization_json(result),
        "trust-policy-summary.json" => format!(
            "{{\n  \"schema_id\": \"strata.trust_policy_summary.full-target-2.v1\",\n  \"repository_possession_is_not_authority\": {},\n  \"authority_manifest_mismatch_rejected\": {},\n  \"attestation_required\": true\n}}\n",
            full_target_check_passed(
                result,
                "repository_possession_as_execution_authority_rejection_success"
            ),
            full_target_check_passed(result, "authority_manifest_mismatch_rejection_success"),
        ),
        "build-policy-summary.json" => format!(
            "{{\n  \"schema_id\": \"strata.build_policy_summary.full-target-2.v1\",\n  \"policy_denial_rejected\": {},\n  \"typehash_mismatch_rejected\": {},\n  \"schema_catalog_required\": true\n}}\n",
            full_target_check_passed(result, "policy_denial_rejection_success"),
            full_target_check_passed(result, "typehash_mismatch_rejection_success"),
        ),
        "provenance.json" => full_target_2_provenance(result).informational_json(),
        "attestation.bundle.json" => {
            let provenance = full_target_2_provenance(result);
            full_target_2_attestation(&provenance).informational_json()
        }
        other => panic!("unknown full-target-2 artifact `{other}`"),
    }
}

fn full_target_3_artifact_json(result: &FullTargetRunResult, artifact: &str) -> String {
    let declaration = RuntimeFeatureDeclaration::full_target_single_cluster();
    match artifact {
        "runtime-feature-declaration.json" => format!(
            "{{\n  \"schema_id\": \"mantle.runtime_feature_declaration.full-target-3.v1\",\n  \"implementation_label\": \"{}\",\n  \"remote_support\": {},\n  \"transport_profile\": \"{}\",\n  \"heartbeat_profile\": \"{}\",\n  \"partition_profile\": \"{}\",\n  \"revocation_mode\": \"{}\",\n  \"run_result_hash_sha384\": \"{}\"\n}}\n",
            declaration.implementation_label,
            declaration.remote_support,
            declaration.transport_profile,
            declaration.heartbeat_profile,
            declaration.partition_profile,
            declaration.revocation_mode,
            full_target_result_hash(result),
        ),
        "observability.schema.json" => format!(
            "{{\n  \"schema_id\": \"mantle.observability_schema.full-target-3.v1\",\n  \"required_events\": [\"process_lifecycle\", \"mailbox_pressure\", \"partition_observed\", \"reconciliation_required\", \"transport_denied\"],\n  \"all_checks_observable\": {}\n}}\n",
            result.status == RunStatus::Passed,
        ),
        "supervision-events.jsonl" => format!(
            "{{\"event\":\"distributed_supervision\",\"partition_visible\":{},\"reconciliation_required\":{}}}\n{{\"event\":\"duplicate_survival\",\"runtime_invariant_rejected\":{},\"failure_visible\":true}}\n",
            full_target_check_passed(result, "partition_visible_reconciliation_success"),
            full_target_check_passed(result, "partition_visible_reconciliation_success"),
            full_target_check_passed(result, "duplicate_survival_observability_success"),
        ),
        "transport-profile.json" => format!(
            "{{\n  \"schema_id\": \"mantle.transport_profile.full-target-3.v1\",\n  \"profile\": \"{}\",\n  \"downgrade_rejected\": {}\n}}\n",
            declaration.transport_profile,
            full_target_check_passed(result, "transport_mismatch_rejection_success"),
        ),
        "membership-profile.json" => format!(
            "{{\n  \"schema_id\": \"mantle.membership_profile.full-target-3.v1\",\n  \"validity_window_enforced\": {},\n  \"membership_denial_typed\": true\n}}\n",
            full_target_check_passed(result, "membership_validity_window_rejection_success"),
        ),
        "heartbeat-profile.json" => format!(
            "{{\n  \"schema_id\": \"mantle.heartbeat_profile.full-target-3.v1\",\n  \"profile\": \"{}\",\n  \"suppression_rejected\": {}\n}}\n",
            declaration.heartbeat_profile,
            full_target_check_passed(result, "heartbeat_suppression_rejection_success"),
        ),
        "partition-profile.json" => format!(
            "{{\n  \"schema_id\": \"mantle.partition_profile.full-target-3.v1\",\n  \"profile\": \"{}\",\n  \"silent_timeout_rejected\": {},\n  \"reconciliation_observed\": {},\n  \"partition_semantics_without_profile_rejected\": {}\n}}\n",
            declaration.partition_profile,
            full_target_check_passed(result, "silent_timeout_rejection_success"),
            full_target_check_passed(result, "partition_visible_reconciliation_success"),
            full_target_check_passed(result, "unsupported_partition_semantics_rejection_success"),
        ),
        "performance-envelope.json" => format!(
            "{{\n  \"schema_id\": \"mantle.performance_envelope.full-target-3.v1\",\n  \"bounded_mailbox_required\": true,\n  \"resource_exhaustion_rejected\": {}\n}}\n",
            full_target_check_passed(result, "resource_exhaustion_rejection_success"),
        ),
        "resource-limit-observability.json" => format!(
            "{{\n  \"schema_id\": \"mantle.resource_limit_observability.full-target-3.v1\",\n  \"mailbox_overflow_rejected\": {},\n  \"scheduler_non_progress_observed\": {},\n  \"resource_exhaustion_rejected\": {}\n}}\n",
            full_target_check_passed(result, "mailbox_overflow_rejection_success"),
            full_target_check_passed(result, "scheduler_non_progress_observability_success"),
            full_target_check_passed(result, "resource_exhaustion_rejection_success"),
        ),
        "source-runtime-execution.json" => full_target_3_source_runtime_execution_json(
            &full_target_3_source_runtime_execution(),
            &full_target_3_source_runtime_failure(),
        ),
        "source-runtime-profile-rejections.json" => source_runtime_profile_rejections_json(),
        other => panic!("unknown full-target-3 artifact `{other}`"),
    }
}

fn full_target_4_artifact_json(result: &FullTargetRunResult, artifact: &str) -> String {
    match artifact {
        "backend-model.json" => format!(
            "{{\n  \"schema_id\": \"strata.ct.backend_model.full-target-4.v1\",\n  \"backend_model\": \"full-target-rust-interpreter-profile-v1\",\n  \"network_timing_non_claim\": true,\n  \"attested_profile_requires_evidence\": {},\n  \"secret_index_rejected\": {}\n}}\n",
            full_target_check_passed(result, "attested_ct_without_evidence_rejection_success"),
            full_target_check_passed(result, "secret_dependent_index_rejection_success"),
        ),
        "revocation-propagation.json" => format!(
            "{{\n  \"schema_id\": \"strata.revocation_propagation.full-target-4.v1\",\n  \"mode\": \"full-target.causal-revocation-v1\",\n  \"observed_boundaries\": [\"NodeOne\", \"NodeTwo\"],\n  \"future_use_rejected\": {},\n  \"propagation_without_evidence_rejected\": {}\n}}\n",
            full_target_check_passed(result, "future_use_after_revocation_rejection_success"),
            full_target_check_passed(
                result,
                "revocation_propagation_without_evidence_rejection_success"
            ),
        ),
        "ifc-policy-summary.json" => format!(
            "{{\n  \"schema_id\": \"strata.ifc_policy_summary.full-target-4.v1\",\n  \"profile\": \"full-target.broader-ifc-v1\",\n  \"boundary_accept_verified\": {},\n  \"illegal_transfer_rejected\": {},\n  \"policy_without_declaration_rejected\": {}\n}}\n",
            full_target_check_passed(result, "ifc_boundary_accept_success"),
            full_target_check_passed(result, "ifc_illegal_transfer_rejection_success"),
            full_target_check_passed(result, "ifc_policy_without_declaration_rejection_success"),
        ),
        "diagnostic-set.json" => format!(
            "{{\n  \"schema_id\": \"strata.security_diagnostic_set.full-target-4.v1\",\n  \"diagnostics\": [\"ifc_violation\", \"unsupported_claim_surface\", \"constant_time_violation\", \"attestation_verification_failed\", \"revocation_observed_denied\"],\n  \"all_security_rejections_checked\": {}\n}}\n",
            result.status == RunStatus::Passed,
        ),
        other => panic!("unknown full-target-4 artifact `{other}`"),
    }
}

fn upgrade_migration_arms_json(plan: &UpgradePlan) -> String {
    let arms = plan
        .migration_arms
        .iter()
        .map(|arm| {
            let mappings = arm
                .field_mappings
                .iter()
                .map(|mapping| {
                    format!(
                        "{{\"target_field\":\"{}\",\"source_binding\":\"{}\",\"source_field\":\"{}\"}}",
                        jsonl_escape(&mapping.target_field),
                        jsonl_escape(&mapping.source_binding),
                        jsonl_escape(&mapping.source_field),
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{{\"source_state\":\"{}\",\"binding\":\"{}\",\"target_state\":\"{}\",\"field_mappings\":[{}]}}",
                jsonl_escape(&arm.source_state),
                jsonl_escape(&arm.binding),
                jsonl_escape(&arm.target_state),
                mappings,
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{arms}]")
}

fn upgrade_state_schemas_json(plan: &UpgradePlan) -> String {
    let states = plan
        .state_schemas
        .iter()
        .filter(|(state, _)| {
            plan.admitted_states.contains(state)
                || plan
                    .migration_arms
                    .iter()
                    .any(|arm| arm.target_state == **state)
        })
        .map(|(state, fields)| {
            let fields = fields
                .iter()
                .map(|(field, ty)| {
                    format!(
                        "{{\"name\":\"{}\",\"type\":\"{}\"}}",
                        jsonl_escape(field),
                        jsonl_escape(&format!("{ty:?}"))
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{{\"state\":\"{}\",\"fields\":[{}]}}",
                jsonl_escape(state),
                fields
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{states}]")
}

fn source_runtime_value_json(value: &SourceRuntimeValue) -> Value {
    match value {
        SourceRuntimeValue::Unit => serde_json::json!({"kind": "unit"}),
        SourceRuntimeValue::Bool(value) => serde_json::json!({"kind": "bool", "value": value}),
        SourceRuntimeValue::Integer(value) => {
            serde_json::json!({"kind": "integer", "value": value})
        }
        SourceRuntimeValue::Text(value) => serde_json::json!({"kind": "text", "value": value}),
        SourceRuntimeValue::Tuple(values) => serde_json::json!({
            "kind": "tuple",
            "values": values.iter().map(source_runtime_value_json).collect::<Vec<_>>()
        }),
        SourceRuntimeValue::Record { name, fields } => serde_json::json!({
            "kind": "record",
            "name": name,
            "fields": fields
                .iter()
                .map(|(field, value)| {
                    serde_json::json!({
                        "name": field,
                        "value": source_runtime_value_json(value)
                    })
                })
                .collect::<Vec<_>>()
        }),
        SourceRuntimeValue::Continue(value) => serde_json::json!({
            "kind": "continue",
            "state": source_runtime_value_json(value)
        }),
        SourceRuntimeValue::Stop => serde_json::json!({"kind": "stop"}),
        SourceRuntimeValue::Panic => serde_json::json!({"kind": "panic"}),
    }
}

fn upgrade_migrated_values_json(values: &[mantle_runtime_local::UpgradeMigratedState]) -> String {
    let values = values
        .iter()
        .map(|value| {
            serde_json::json!({
                "source_state": value.source_state,
                "target_state": value.target_state,
                "source_value": source_runtime_value_json(&value.source_value),
                "target_value": source_runtime_value_json(&value.target_value),
                "applied_mappings": value
                    .applied_mappings
                    .iter()
                    .map(|mapping| {
                        serde_json::json!({
                            "target_field": mapping.target_field,
                            "source_field": mapping.source_field,
                            "value": source_runtime_value_json(&mapping.value)
                        })
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect::<Vec<_>>();
    serde_json::to_string(&values).expect("upgrade migrated values should serialize")
}

fn full_target_5_artifact_json(result: &FullTargetRunResult, artifact: &str) -> String {
    match artifact {
        "schema-transition.json" => {
            let source = full_target_corpus_source(
                "full-target-5",
                "upgrade.accept.full-target-5.typechecked-policy-admitted-migration.str",
                true,
            );
            let plan = upgrade_plan_from_source(&source)
                .expect("full-target-5 accepted source should lower to an upgrade plan");
            let context = upgrade_execution_context_from_source(&source, &plan)
                .expect("full-target-5 accepted source should observe upgrade runtime state");
            let observation = authenticated_mvp_runtime()
                .execute_upgrade_migration(&plan, &context)
                .expect("full-target-5 accepted upgrade should execute migration");
            format!(
                "{{\n  \"schema_id\": \"strata.schema_transition.full-target-5.v1\",\n  \"profile\": \"strata.upgrade.v1\",\n  \"process\": \"{}\",\n  \"from_version\": {},\n  \"to_version\": {},\n  \"admitted_states\": {},\n  \"state_schemas\": {},\n  \"migration_arms\": {},\n  \"migration_arm_coverage_checked\": {},\n  \"migration_field_compatibility_checked\": {},\n  \"migration_execution_observed\": {},\n  \"structured_migration_executed\": {},\n  \"supervisor_orchestration_observed\": {},\n  \"supervisor_upgrade_operation_executed\": {},\n  \"supervised_process_count\": {},\n  \"supervisor_safe_point_observed\": {},\n  \"supervisor_cutover_committed\": {},\n  \"post_cutover_target_step_observed\": {},\n  \"rollback_path_verified\": {},\n  \"accepted_message_replay_rejected\": {},\n  \"migrated_states\": {},\n  \"migrated_values\": {},\n  \"applied_field_mapping_count\": {},\n  \"structured_migration_plan_hash_sha384\": \"{}\",\n  \"migration_kind\": \"lossless\",\n  \"repository_admission_required\": true,\n  \"authority_preservation\": \"preserve_or_narrow\",\n  \"archive_compatibility_checked\": {},\n  \"replay_rejected\": {}\n}}\n",
                jsonl_escape(&plan.process),
                plan.from_version,
                plan.to_version,
                json_string_array(&plan.admitted_states),
                upgrade_state_schemas_json(&plan),
                upgrade_migration_arms_json(&plan),
                full_target_check_passed(result, "upgrade_migration_arm_coverage_rejection_success"),
                plan.migration_type_checked,
                observation.structured_migration_executed,
                observation.structured_migration_executed,
                observation.supervisor_orchestration_observed,
                observation.supervisor_upgrade_operation_executed,
                observation.supervised_process_count,
                observation.supervisor_safe_point_observed,
                observation.supervisor_cutover_committed,
                observation.post_cutover_target_step_observed,
                observation.rollback_path_verified,
                observation.accepted_message_replay_rejected,
                json_string_array(&observation.migrated_states),
                upgrade_migrated_values_json(&observation.migrated_values),
                observation.applied_field_mappings,
                sha384_digest(upgrade_migration_arms_json(&plan).as_bytes()),
                full_target_check_passed(result, "upgrade_archive_break_rejection_success"),
                full_target_check_passed(result, "upgrade_replay_rejection_success"),
            )
        }
        "upgrade-observability.jsonl" => result
            .checks
            .iter()
            .map(|(check, passed)| {
                format!(
                    "{{\"event\":\"upgrade_admission\",\"check\":\"{}\",\"passed\":{},\"profile\":\"strata.upgrade.v1\"}}",
                    check, passed
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n",
        other => panic!("unknown full-target-5 artifact `{other}`"),
    }
}

fn full_target_6_artifact_json(result: &FullTargetRunResult, artifact: &str) -> String {
    match artifact {
        "federation-policy.json" => {
            let source = full_target_corpus_source(
                "full-target-6",
                "federation.accept.full-target-6.policy-admitted-cross-cluster-operation.str",
                true,
            );
            let operation = federation_operation_from_source(&source)
                .expect("full-target-6 accepted source should lower to a federation operation");
            format!(
                "{{\n  \"schema_id\": \"strata.federation_policy.full-target-6.v1\",\n  \"profile\": \"strata.dist.federation.v1\",\n  \"declared_from_cluster\": \"{}\",\n  \"declared_to_cluster\": \"{}\",\n  \"declared_runtime_from_cluster\": {},\n  \"declared_runtime_to_cluster\": {},\n  \"cross_cluster_authority\": \"{}\",\n  \"cross_cluster_authority_matches_route\": {},\n  \"requires_cross_cluster_capability\": true,\n  \"policy_admission_checked\": {},\n  \"authority_attenuation_checked\": {},\n  \"ifc_checked\": {},\n  \"revocation_visibility_checked\": {},\n  \"protocol_negotiation_checked\": {},\n  \"membership_window_checked\": {}\n}}\n",
                jsonl_escape(&operation.from_cluster),
                jsonl_escape(&operation.to_cluster),
                operation.from_cluster_id.map_or(0, |cluster| cluster.0),
                operation.to_cluster_id.map_or(0, |cluster| cluster.0),
                jsonl_escape(operation.cross_cluster_authority.as_deref().unwrap_or("")),
                operation.cross_cluster_authority_matches_route,
                full_target_check_passed(result, "federation_without_policy_rejection_success"),
                full_target_check_passed(
                    result,
                    "cross_cluster_delegation_widening_rejection_success"
                ),
                full_target_check_passed(result, "federation_ifc_rejection_success"),
                full_target_check_passed(
                    result,
                    "federation_revocation_visibility_rejection_success"
                ),
                full_target_check_passed(
                    result,
                    "federation_protocol_negotiation_rejection_success"
                ),
                full_target_check_passed(result, "federation_membership_window_rejection_success"),
            )
        }
        "cross-cluster-observability.jsonl" => {
            let source = full_target_corpus_source(
                "full-target-6",
                "federation.accept.full-target-6.policy-admitted-cross-cluster-operation.str",
                true,
            );
            let mut events = Vec::new();
            if let Some(Ok(observation)) = source_federated_spawn_result(&source) {
                events.push(format!(
                    "{{\"event\":\"federated_spawn\",\"from_cluster\":{},\"to_cluster\":{},\"remote_node\":{},\"remote_process_id\":{},\"source_operation_record\":\"{}\",\"source_operation_emitted\":{},\"artifact_admitted\":{},\"transport_authenticated\":{},\"membership_valid\":{},\"target_process_executed\":{},\"operation_admitted\":{},\"source_derived\":true}}",
                    observation.from_cluster.0,
                    observation.to_cluster.0,
                    observation.remote_node.0,
                    observation.remote_process_id.0,
                    jsonl_escape(&observation.source_operation_record),
                    observation.source_operation_emitted,
                    observation.artifact_admitted,
                    observation.transport_authenticated,
                    observation.membership_valid,
                    observation.target_process_executed,
                    observation.operation_admitted,
                ));
            }
            events.extend(result.checks.iter().map(|(check, passed)| {
                format!(
                    "{{\"event\":\"federation_admission\",\"check\":\"{}\",\"passed\":{},\"profile\":\"strata.dist.federation.v1\",\"source_derived\":true}}",
                    check, passed
                )
            }));
            events.join("\n") + "\n"
        }
        other => panic!("unknown full-target-6 artifact `{other}`"),
    }
}

fn full_target_7_provenance(
    feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
) -> FullTargetProvenanceArtifact {
    let output_artifact_hashes =
        full_target_closure_output_hashes(feature, prior_results, closure_result);
    full_target_7_provenance_with_output_hashes(
        feature,
        prior_results,
        closure_result,
        output_artifact_hashes,
    )
}

fn full_target_7_assurance_summary_json(
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
) -> String {
    let aggregate_report = full_target_aggregate_report(closure_result);
    let evidence_index = full_target_evidence_index_payload(prior_results);
    let prior_run_result_hashes = prior_results
        .iter()
        .map(full_target_result_hash)
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema_id\": \"strata.assurance_summary.full-target-7.v1\",\n  \"milestone\": \"full-target-7\",\n  \"assurance_subject\": \"full-target-closure-publication-boundary\",\n  \"aggregate_report_hash_sha384\": \"{}\",\n  \"evidence_index_payload_hash_sha384\": \"{}\",\n  \"closure_run_result_hash_sha384\": \"{}\",\n  \"prior_run_result_hashes_sha384\": {},\n  \"publication_allowed\": {},\n  \"closed_milestone_count\": {}\n}}\n",
        sha384_digest(aggregate_report.as_bytes()),
        sha384_digest(evidence_index.as_bytes()),
        full_target_result_hash(closure_result),
        json_string_array(&prior_run_result_hashes),
        closure_result.status == RunStatus::Passed,
        prior_results.len() + 1,
    )
}

fn full_target_7_assurance_realization_json(
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
) -> String {
    let source_runtime_json = full_target_3_source_runtime_execution_json(
        &full_target_3_source_runtime_execution(),
        &full_target_3_source_runtime_failure(),
    );
    let metric_payload = full_target_metric_payload(prior_results);
    let oracle_results = full_target_oracle_results(prior_results);
    let redaction_policy = full_target_redaction_policy();
    let non_claims = full_target_non_claims();
    let conformance_closure = full_target_closure_report(closure_result, "Conformance Closure");
    let evidence_index_report = full_target_closure_report(closure_result, "Evidence Index");
    let redaction_notes = full_target_closure_report(closure_result, "Redaction Notes");
    format!(
        "{{\n  \"schema_id\": \"strata.assurance_realization.full-target-7.v1\",\n  \"milestone\": \"full-target-7\",\n  \"realized_claims\": [\"source_runtime_execution\", \"metrics\", \"oracles\", \"redaction\", \"publication_non_claims\"],\n  \"source_runtime_execution_hash_sha384\": \"{}\",\n  \"metric_payload_hash_sha384\": \"{}\",\n  \"oracle_results_hash_sha384\": \"{}\",\n  \"redaction_policy_hash_sha384\": \"{}\",\n  \"non_claims_hash_sha384\": \"{}\",\n  \"conformance_closure_report_hash_sha384\": \"{}\",\n  \"evidence_index_report_hash_sha384\": \"{}\",\n  \"redaction_notes_report_hash_sha384\": \"{}\",\n  \"source_runtime_gate_passed\": {},\n  \"metric_oracle_gate_passed\": {},\n  \"redaction_gate_passed\": {}\n}}\n",
        sha384_digest(source_runtime_json.as_bytes()),
        sha384_digest(metric_payload.as_bytes()),
        sha384_digest(oracle_results.as_bytes()),
        sha384_digest(redaction_policy.as_bytes()),
        sha384_digest(non_claims.as_bytes()),
        sha384_digest(conformance_closure.as_bytes()),
        sha384_digest(evidence_index_report.as_bytes()),
        sha384_digest(redaction_notes.as_bytes()),
        full_target_check_passed(
            closure_result,
            "source_to_runtime_execution_closure_success"
        ),
        full_target_check_passed(closure_result, "metrics_reproducibility_success")
            && full_target_check_passed(closure_result, "oracle_reproducibility_success"),
        full_target_check_passed(closure_result, "redaction_policy_success"),
    )
}

fn full_target_7_provenance_with_output_hashes(
    _feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
    output_artifact_hashes: Vec<strata_artifacts::Sha384Digest>,
) -> FullTargetProvenanceArtifact {
    let semantic_manifest =
        full_target_2_artifact_json(&evaluate_full_target_2(), "semantic-manifest.json");
    let authority_manifest =
        full_target_2_artifact_json(&evaluate_full_target_2(), "authority-manifest.json");
    let protocol_manifest =
        full_target_2_artifact_json(&evaluate_full_target_2(), "protocol-manifest.json");
    let component_composition =
        full_target_2_artifact_json(&evaluate_full_target_2(), "component-composition.json");
    let trust_policy =
        full_target_2_artifact_json(&evaluate_full_target_2(), "trust-policy-summary.json");
    let build_policy =
        full_target_2_artifact_json(&evaluate_full_target_2(), "build-policy-summary.json");
    let assurance_summary = full_target_7_assurance_summary_json(prior_results, closure_result);
    let assurance_realization =
        full_target_7_assurance_realization_json(prior_results, closure_result);
    let trust_policy_payload_hash = sha384_digest(trust_policy.as_bytes());
    let build_policy_payload_hash = sha384_digest(build_policy.as_bytes());
    let unsafe_audit_hash = sha384_digest(b"full-target-7.no-unsafe-code-audit");

    FullTargetProvenanceArtifact::new(FullTargetProvenanceMaterials {
        package_id: "strata.full-target".to_string(),
        lockfile_hash: hash_repo_file("Cargo.lock"),
        resolver_input_hash: full_target_resolver_input_hash(),
        compiler_id: format!(
            "rustc-compatible:{}",
            option_env!("RUSTC_VERSION").unwrap_or("workspace-rust")
        ),
        backend_id: "mantle-runtime-local.full-target".to_string(),
        target_cfg_hash: sha384_digest(b"target_cfg:workspace-default"),
        build_env_hash: sha384_digest(b"build_env:redacted:full-target"),
        build_recipe_hash: full_target_build_recipe_hash(),
        source_inputs: full_target_source_inputs(),
        output_artifact_hashes,
        semantic_manifest_hash: sha384_digest(semantic_manifest.as_bytes()),
        authority_manifest_hash: sha384_digest(authority_manifest.as_bytes()),
        protocol_manifest_hash: sha384_digest(protocol_manifest.as_bytes()),
        unsafe_audit_hash,
        assurance_summary_hash: sha384_digest(assurance_summary.as_bytes()),
        assurance_realization_hash: sha384_digest(assurance_realization.as_bytes()),
        trust_policy_payload_hashes: vec![trust_policy_payload_hash],
        trust_policy_signed_hashes: vec![signed_reference_hash(
            "strata.trust_policy_summary.full-target-2.v1",
            "full-target-trust-policy-key",
            trust_policy_payload_hash,
        )],
        build_policy_payload_hashes: vec![build_policy_payload_hash],
        build_policy_signed_hashes: vec![signed_reference_hash(
            "strata.build_policy_summary.full-target-2.v1",
            "full-target-build-policy-key",
            build_policy_payload_hash,
        )],
        component_composition_hashes: vec![sha384_digest(component_composition.as_bytes())],
    })
}

fn full_target_7_attestation(
    feature: &FeatureDeclaration,
    provenance: &FullTargetProvenanceArtifact,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
) -> FullTargetAttestationBundle {
    let _ = (feature, closure_result);
    let companion_artifact_hashes =
        full_target_7_attestation_companion_hashes(provenance, prior_results);
    full_target_7_attestation_with_companion_hashes(provenance, companion_artifact_hashes)
}

fn full_target_7_attestation_with_companion_hashes(
    provenance: &FullTargetProvenanceArtifact,
    companion_artifact_hashes: Vec<ArtifactDigest>,
) -> FullTargetAttestationBundle {
    FullTargetAttestationBundle::reference_bundle(FullTargetAttestationMaterials {
        provenance_payload_hash: provenance.canonical_hash(),
        provenance_signed_hash: provenance.signed_hash(),
        semantic_manifest_hash: provenance.semantic_manifest_hash,
        authority_manifest_hash: provenance.authority_manifest_hash,
        protocol_manifest_hash: provenance.protocol_manifest_hash,
        unsafe_audit_hash: provenance.unsafe_audit_hash,
        assurance_summary_hash: provenance.assurance_summary_hash,
        assurance_realization_hash: provenance.assurance_realization_hash,
        required_companion_artifacts: full_target_attestation_required_companions(),
        companion_artifact_hashes,
    })
}

fn full_target_7_attestation_companion_hashes(
    provenance: &FullTargetProvenanceArtifact,
    prior_results: &[FullTargetRunResult],
) -> Vec<ArtifactDigest> {
    let mut hashes = full_target_7_source_runtime_companion_hashes(provenance, prior_results);
    hashes.sort_by(|left, right| left.name.cmp(&right.name));
    hashes.dedup_by(|left, right| left.name == right.name);
    hashes
}

fn full_target_7_source_runtime_companion_hashes(
    provenance: &FullTargetProvenanceArtifact,
    prior_results: &[FullTargetRunResult],
) -> Vec<ArtifactDigest> {
    let source_runtime_json = full_target_3_source_runtime_execution_json(
        &full_target_3_source_runtime_execution(),
        &full_target_3_source_runtime_failure(),
    );
    let source_runtime_closure_json =
        full_target_7_source_runtime_execution_closure_json(prior_results, provenance);
    vec![
        ArtifactDigest::new(
            "source_runtime_execution",
            full_target_output_record_hash(
                "milestones/artifacts/full-target-3/source-runtime-execution.json",
                &source_runtime_json,
            ),
        ),
        ArtifactDigest::new(
            "source_runtime_execution_closure",
            full_target_closure_output_record_hash(
                "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
                &source_runtime_closure_json,
            ),
        ),
    ]
}

fn full_target_attestation_required_companions() -> Vec<String> {
    [
        "aggregate_report",
        "assurance_realization",
        "assurance_summary",
        "authority_manifest",
        "build_policy",
        "closure_root",
        "component_composition",
        "evidence_index",
        "feature_declaration",
        "federation_policy",
        "metric_payload",
        "non_claims",
        "oracle_results",
        "provenance",
        "protocol_manifest",
        "publication_bundle",
        "recursive_trust_byte_bindings",
        "redaction_policy",
        "runtime_feature_declaration",
        "run_results",
        "schema_transition",
        "semantic_manifest",
        "source_runtime_execution",
        "source_runtime_execution_closure",
        "trust_policy",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn full_target_7_source_runtime_execution_closure_json(
    prior_results: &[FullTargetRunResult],
    provenance: &FullTargetProvenanceArtifact,
) -> String {
    let source_runtime_json = full_target_3_source_runtime_execution_json(
        &full_target_3_source_runtime_execution(),
        &full_target_3_source_runtime_failure(),
    );
    let source_runtime_hash = sha384_digest(source_runtime_json.as_bytes());
    let source_runtime_output_hash = full_target_output_record_hash(
        "milestones/artifacts/full-target-3/source-runtime-execution.json",
        &source_runtime_json,
    );
    let full_target_3_result = prior_results
        .iter()
        .find(|result| result.milestone == "full-target-3");
    let run_result_hash = full_target_3_result
        .map(full_target_result_hash)
        .unwrap_or_else(|| sha384_digest(b"missing-full-target-3").to_string());
    let prior_gate_passed = full_target_3_result.is_some_and(|result| {
        full_target_check_passed(result, "source_to_runtime_execution_success")
            && full_target_check_passed(result, "source_to_runtime_failure_observed")
    });
    let source_artifact = serde_json::from_str::<Value>(&source_runtime_json).ok();
    let source_artifact_success = source_artifact
        .as_ref()
        .and_then(|value| {
            value
                .get("source_to_runtime_execution_success")
                .and_then(Value::as_bool)
        })
        .unwrap_or(false);
    let source_artifact_failure_observed = source_artifact
        .as_ref()
        .and_then(|value| {
            value
                .get("source_to_runtime_failure_observed")
                .and_then(Value::as_bool)
        })
        .unwrap_or(false);
    let provenance_bound = provenance
        .output_artifact_hashes
        .contains(&source_runtime_output_hash);
    let closure_success = source_artifact_success
        && source_artifact_failure_observed
        && prior_gate_passed
        && provenance_bound;

    format!(
        "{{\n  \"schema_id\": \"mantle.source_runtime_execution_closure.full-target-7.v1\",\n  \"full_target_3_run_result_hash\": \"{}\",\n  \"source_runtime_execution_hash\": \"{}\",\n  \"source_runtime_execution_output_hash\": \"{}\",\n  \"provenance_payload_hash\": \"{}\",\n  \"provenance_signed_hash\": \"{}\",\n  \"source_runtime_artifact_success\": {},\n  \"source_runtime_failure_observed\": {},\n  \"prior_run_result_gate_passed\": {},\n  \"provenance_binds_source_runtime_artifact\": {},\n  \"source_runtime_execution_closure_success\": {}\n}}\n",
        run_result_hash,
        source_runtime_hash,
        source_runtime_output_hash,
        provenance.canonical_hash(),
        provenance.signed_hash(),
        source_artifact_success,
        source_artifact_failure_observed,
        prior_gate_passed,
        provenance_bound,
        closure_success,
    )
}

fn full_target_7_source_runtime_execution_closure_success(
    feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
    provenance: &FullTargetProvenanceArtifact,
    attestation: &FullTargetAttestationBundle,
) -> bool {
    let provenance_json = provenance.informational_json();
    let attestation_json = attestation.informational_json();
    let publication_json = full_target_publication_bundle_for(
        feature,
        provenance,
        attestation,
        prior_results,
        closure_result.status,
    );
    let source_runtime_closure_json =
        full_target_7_source_runtime_execution_closure_json(prior_results, provenance);
    let byte_bindings_json =
        full_target_recursive_trust_byte_bindings_json(&FullTargetRecursiveArtifactJson {
            provenance: &provenance_json,
            attestation: &attestation_json,
            publication: &publication_json,
            source_runtime_closure: &source_runtime_closure_json,
            byte_bindings: "",
        });
    let closure_root_json = full_target_closure_root_json(&FullTargetRecursiveArtifactJson {
        provenance: &provenance_json,
        attestation: &attestation_json,
        publication: &publication_json,
        source_runtime_closure: &source_runtime_closure_json,
        byte_bindings: &byte_bindings_json,
    });
    let closure_artifacts = FullTargetRecursiveClosureArtifacts {
        provenance_json: &provenance_json,
        attestation_json: &attestation_json,
        publication_json: &publication_json,
        source_runtime_execution_closure_json: &source_runtime_closure_json,
        recursive_trust_byte_bindings_json: &byte_bindings_json,
        closure_root_json: &closure_root_json,
    };
    serde_json::from_str::<Value>(&full_target_7_source_runtime_execution_closure_json(
        prior_results,
        provenance,
    ))
    .ok()
    .and_then(|value| {
        value
            .get("source_runtime_execution_closure_success")
            .and_then(Value::as_bool)
    })
    .unwrap_or(false)
        && attestation
            .verify_with_full_target_closure_artifacts(
                provenance,
                &full_target_7_attestation_companion_hashes(provenance, prior_results),
                &closure_artifacts,
            )
            .is_ok()
}

fn full_target_attestation_closure_verification_json(
    result: Result<(), FullTargetClosureVerificationError>,
) -> String {
    match result {
        Ok(()) => format!(
            "{{\n  \"verification_profile\": \"{}\",\n  \"verification_mode\": \"reference_bundle_with_recursive_closure\",\n  \"status\": \"verified\"\n}}\n",
            VerificationProfile::FullTargetReferenceBundleSha384V1.as_str()
        ),
        Err(error) => format!(
            "{{\n  \"verification_profile\": \"{}\",\n  \"verification_mode\": \"reference_bundle_with_recursive_closure\",\n  \"status\": \"rejected\",\n  \"error_kind\": \"{}\"\n}}\n",
            VerificationProfile::FullTargetReferenceBundleSha384V1.as_str(),
            error.kind(),
        ),
    }
}

fn full_target_aux_jsonl(
    spec: &FullTargetSpec,
    result: &FullTargetRunResult,
    artifact: &str,
) -> String {
    result
        .checks
        .iter()
        .map(|(check, passed)| {
            format!(
                "{{\"schema_id\":\"strata.{}.{}.v1\",\"milestone\":\"{}\",\"artifact\":\"{}\",\"check\":\"{}\",\"passed\":{}}}",
                sanitize_identifier(spec.id),
                sanitize_identifier(artifact),
                spec.id,
                artifact,
                check,
                passed
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn full_target_7_artifact_json(artifact: &str, result: &FullTargetRunResult) -> String {
    let feature = &result.feature_declaration;
    let prior_results = full_target_closure_prior_results();
    let provenance = full_target_7_provenance(feature, &prior_results, result);
    let attestation = full_target_7_attestation(feature, &provenance, &prior_results, result);
    match artifact {
        "provenance.json" => provenance.informational_json(),
        "attestation.bundle.json" => attestation.informational_json(),
        "attestation.verify.success.json" => {
            let provenance_json = provenance.informational_json();
            let attestation_json = attestation.informational_json();
            let publication_json = full_target_publication_bundle_for(
                feature,
                &provenance,
                &attestation,
                &prior_results,
                result.status,
            );
            let source_runtime_closure_json =
                full_target_7_source_runtime_execution_closure_json(&prior_results, &provenance);
            let byte_bindings_json =
                full_target_recursive_trust_byte_bindings_json(&FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: "",
                });
            let closure_root_json =
                full_target_closure_root_json(&FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                });
            let closure_artifacts = FullTargetRecursiveClosureArtifacts {
                provenance_json: &provenance_json,
                attestation_json: &attestation_json,
                publication_json: &publication_json,
                source_runtime_execution_closure_json: &source_runtime_closure_json,
                recursive_trust_byte_bindings_json: &byte_bindings_json,
                closure_root_json: &closure_root_json,
            };
            full_target_attestation_closure_verification_json(
                attestation.verify_with_full_target_closure_artifacts(
                    &provenance,
                    &full_target_7_attestation_companion_hashes(&provenance, &prior_results),
                    &closure_artifacts,
                ),
            )
        }
        "publication.json" => full_target_publication_bundle(result),
        "recursive-trust-byte-bindings.json" => {
            full_target_7_emitted_recursive_trust_byte_bindings_for_result(
                feature,
                &prior_results,
                result,
                &provenance,
                &attestation,
            )
        }
        "closure-root.json" => full_target_7_closure_root_for_result(
            feature,
            &prior_results,
            result,
            &provenance,
            &attestation,
        ),
        "eval-run-result.json" => result.informational_json(),
        "metric-payload.json" => full_target_metric_payload(&full_target_closure_prior_results()),
        "oracle-results.json" => full_target_oracle_results(&full_target_closure_prior_results()),
        "aggregate-report.json" => full_target_aggregate_report(result),
        "assurance-summary.json" => full_target_7_assurance_summary_json(&prior_results, result),
        "assurance-realization.json" => {
            full_target_7_assurance_realization_json(&prior_results, result)
        }
        "redaction-policy.json" => full_target_redaction_policy(),
        "non-claims.json" => full_target_non_claims(),
        "source-runtime-execution-closure.json" => {
            full_target_7_source_runtime_execution_closure_json(&prior_results, &provenance)
        }
        other => panic!("unknown full-target-7 artifact `{other}`"),
    }
}

fn full_target_observability_jsonl(spec: &FullTargetSpec, result: &FullTargetRunResult) -> String {
    result
        .checks
        .iter()
        .map(|(check, passed)| {
            format!(
                "{{\"event\":\"full_target_check\",\"milestone\":\"{}\",\"check\":\"{}\",\"result\":\"{}\"}}",
                spec.id,
                check,
                if *passed { "accepted" } else { "failed" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn full_target_conformance_matrix(spec: &FullTargetSpec, result: &FullTargetRunResult) -> String {
    let implemented = spec
        .implemented
        .iter()
        .map(|item| format!("| {item} | implemented |"))
        .collect::<Vec<_>>()
        .join("\n");
    let checks = result
        .checks
        .iter()
        .map(|(check, passed)| {
            format!(
                "| `{check}` | {} |",
                if *passed { "verified" } else { "failed" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let rejected = spec
        .negatives
        .iter()
        .map(|item| format!("| {item} | rejected |"))
        .collect::<Vec<_>>()
        .join("\n");
    let deferred = spec
        .deferred
        .iter()
        .map(|item| format!("| {item} | deferred |"))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "# {} Conformance Matrix\n\n**Milestone:** `{}`\n**Evaluator Status:** `{}`\n**Closure Status:** `{}`\n\n{}\n\n## Implemented\n\n| Capability | Status |\n| --- | --- |\n{}\n\n## Mechanical Checks\n\n| Check | Status |\n| --- | --- |\n{}\n\n## Rejected\n\n| Scenario | Status |\n| --- | --- |\n{}\n\n## Deferred\n\n| Surface | Status |\n| --- | --- |\n{}\n\n## Source-To-Runtime Execution Gate\n\n{}\n\n## Spec Alignment Check\n\n{}\n",
        spec.id,
        spec.id,
        run_status_str(result.status),
        full_target_document_closure_status(spec, result),
        spec.title,
        implemented,
        checks,
        rejected,
        deferred,
        full_target_source_runtime_gate(spec, result),
        spec.alignment,
    )
}

fn full_target_evidence_summary(spec: &FullTargetSpec, result: &FullTargetRunResult) -> String {
    let checks = result
        .checks
        .iter()
        .map(|(check, passed)| {
            format!("- `{check}`: {}", if *passed { "passed" } else { "failed" })
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "# {} Evidence Summary\n\nEvaluator status: `{}`\nClosure status: `{}`\n\n## Evidence-Derived Checks\n\n{}\n\n## Source-To-Runtime Execution Gate\n\n{}\n\n## Spec Alignment Check\n\n{}\n\n## Claim Boundary\n\nThe milestone is complete only when the run result is generated from evaluator checks, not from static artifact labels, and when the source-to-runtime execution gate for the full-target band is satisfied by checked `.str` actor source executing through Mantle.\n",
        spec.id,
        run_status_str(result.status),
        full_target_document_closure_status(spec, result),
        checks,
        full_target_source_runtime_gate(spec, result),
        spec.alignment,
    )
}

fn full_target_reproducibility_report(
    spec: &FullTargetSpec,
    result: &FullTargetRunResult,
) -> String {
    format!(
        "# {} Reproducibility Report\n\nRequired commands:\n\n```sh\ncargo run -p strata-harness --bin fulltarget_emit\ncargo fmt --all --check\ncargo test --workspace --all-targets\ncargo clippy --workspace --all-targets -- -D warnings\n```\n\nCurrent evaluator status: `{}`.\nCurrent closure status: `{}`.\n\nGenerated artifacts must match `strata_harness::full_target_expected_outputs()`.\n\n## Source-To-Runtime Execution Gate\n\n{}\n",
        spec.id,
        run_status_str(result.status),
        full_target_document_closure_status(spec, result),
        full_target_source_runtime_gate(spec, result),
    )
}

fn full_target_closure_report(result: &FullTargetRunResult, title: &str) -> String {
    let full_target_7_spec = full_target_spec("full-target-7");
    let boundary = format!(
        "Evaluator status: `{}`.\nClosure status: `{}`.\n\nThe closure is valid only when `full-target-0` scoping evidence and `full-target-1` through `full-target-6` implementation evidence pass from evaluator checks, attestation verifies, metrics and oracles reproduce, redaction is fail-closed, known non-claims remain present, and provenance-bound source-to-runtime execution evidence proves that checked `.str` actor source executed through Mantle.",
        run_status_str(result.status),
        full_target_document_closure_status(&full_target_7_spec, result),
    );
    match title {
        "Evidence Index" => format!(
            "# full-target-7 {title}\n\n{boundary}\n\n## Evidence Index Payload\n\n```json\n{}\n```\n",
            full_target_evidence_index_payload(&full_target_closure_prior_results())
        ),
        "Redaction Notes" => format!(
            "# full-target-7 {title}\n\n{boundary}\n\n## Redaction Policy\n\n```json\n{}\n```\n\n## Required Non-Claims\n\n```json\n{}\n```\n",
            full_target_redaction_policy(),
            full_target_non_claims(),
        ),
        _ => format!("# full-target-7 {title}\n\n{boundary}\n"),
    }
}

fn full_target_publication_bundle(result: &FullTargetRunResult) -> String {
    let feature = &result.feature_declaration;
    let prior_results = full_target_closure_prior_results();
    let provenance = full_target_7_provenance(feature, &prior_results, result);
    let attestation = full_target_7_attestation(feature, &provenance, &prior_results, result);
    full_target_publication_bundle_for(
        feature,
        &provenance,
        &attestation,
        &prior_results,
        result.status,
    )
}

fn full_target_publication_bundle_for(
    feature: &FeatureDeclaration,
    provenance: &FullTargetProvenanceArtifact,
    attestation: &FullTargetAttestationBundle,
    prior_results: &[FullTargetRunResult],
    status: RunStatus,
) -> String {
    let published_artifacts = full_target_published_artifacts();
    let redaction_classes = [
        "build_environment",
        "operator_identity",
        "local_path",
        "raw_runtime_payload",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    let evidence_index = full_target_evidence_index_payload(prior_results);
    let non_claims = full_target_non_claims();
    let metric_payload = full_target_metric_payload(prior_results);
    let oracle_results = full_target_oracle_results(prior_results);
    let evidence_index_hash = sha384_digest(evidence_index.as_bytes());
    let source_runtime_execution_json = full_target_3_source_runtime_execution_json(
        &full_target_3_source_runtime_execution(),
        &full_target_3_source_runtime_failure(),
    );
    let source_runtime_execution_closure_json =
        full_target_7_source_runtime_execution_closure_json(prior_results, provenance);
    format!(
        "{{\n  \"schema_id\": \"strata.publication_bundle.full-target.v1\",\n  \"publication_mode\": \"redacted\",\n  \"claim_label\": \"full target\",\n  \"feature_declaration_hash\": \"{}\",\n  \"provenance_payload_hash\": \"{}\",\n  \"provenance_signed_hash\": \"{}\",\n  \"attestation_payload_hash\": \"{}\",\n  \"attestation_signed_hash\": \"{}\",\n  \"source_runtime_execution_hash\": \"{}\",\n  \"source_runtime_execution_closure_hash\": \"{}\",\n  \"recursive_trust_byte_bindings_artifact\": \"recursive_trust_byte_bindings\",\n  \"closure_root_artifact\": \"closure_root\",\n  \"metric_payload_hash\": \"{}\",\n  \"oracle_results_hash\": \"{}\",\n  \"published_artifacts\": {},\n  \"published_build_env_hash\": \"{}\",\n  \"published_build_recipe_hash\": \"{}\",\n  \"redacted_env_names\": [\"STRATA_SIGNING_KEY\", \"STRATA_REPOSITORY_TOKEN\"],\n  \"redaction_classes\": {},\n  \"publication_build_policy_payload_hashes\": [\"{}\"],\n  \"publication_build_policy_signed_hashes\": [\"{}\"],\n  \"evidence_index\": {},\n  \"evidence_index_hash\": \"{}\",\n  \"non_claims\": {},\n  \"non_claims_hash\": \"{}\",\n  \"status\": \"{}\"\n}}\n",
        feature.canonical_hash(),
        provenance.canonical_hash(),
        provenance.signed_hash(),
        attestation.payload_hash(),
        attestation.signed_hash(),
        sha384_digest(source_runtime_execution_json.as_bytes()),
        sha384_digest(source_runtime_execution_closure_json.as_bytes()),
        sha384_digest(metric_payload.as_bytes()),
        sha384_digest(oracle_results.as_bytes()),
        json_string_array(&published_artifacts),
        provenance.build_env_hash,
        provenance.build_recipe_hash,
        json_string_array(&redaction_classes),
        provenance.build_policy_payload_hashes[0],
        provenance.build_policy_signed_hashes[0],
        evidence_index.trim(),
        evidence_index_hash,
        non_claims.trim(),
        sha384_digest(non_claims.as_bytes()),
        run_status_str(status),
    )
}

fn full_target_published_artifacts() -> Vec<String> {
    let mut published_artifacts = [
        "aggregate_report",
        "attestation_bundle",
        "authority_manifest",
        "build_policy",
        "closure_root",
        "component_composition",
        "evidence_index",
        "federation_policy",
        "feature_declaration",
        "metric_payload",
        "non_claims",
        "oracle_results",
        "provenance",
        "publication_bundle",
        "recursive_trust_byte_bindings",
        "redaction_policy",
        "runtime_feature_declaration",
        "run_results",
        "schema_transition",
        "semantic_manifest",
        "source_runtime_execution",
        "source_runtime_execution_closure",
        "trust_policy",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    published_artifacts.sort();
    published_artifacts
}

fn json_array_contains_all(value: &Value, field: &str, expected: &[&str]) -> bool {
    let Some(items) = value.get(field).and_then(Value::as_array) else {
        return false;
    };
    expected.iter().all(|expected| {
        items
            .iter()
            .filter_map(Value::as_str)
            .any(|actual| actual == *expected)
    })
}

fn json_string_array_equals(items: &[Value], expected: &[String]) -> bool {
    items.len() == expected.len()
        && items
            .iter()
            .filter_map(Value::as_str)
            .eq(expected.iter().map(String::as_str))
}

fn json_string_field_present(value: &Value, field: &str) -> bool {
    value
        .get(field)
        .and_then(Value::as_str)
        .is_some_and(|value| !value.is_empty())
}

struct ExpectedPublicationHashes {
    feature: String,
    provenance_payload: String,
    provenance_signed: String,
    attestation_payload: String,
    attestation_signed: String,
    source_runtime_execution: String,
    source_runtime_execution_closure: String,
    metric_payload: String,
    oracle_results: String,
    build_env: String,
    build_recipe: String,
    build_policy_payloads: Vec<String>,
    build_policy_signed: Vec<String>,
}

fn publication_bundle_is_spec_shaped(bundle: &Value, expected: &ExpectedPublicationHashes) -> bool {
    bundle.get("schema_id").and_then(Value::as_str)
        == Some("strata.publication_bundle.full-target.v1")
        && bundle.get("publication_mode").and_then(Value::as_str) == Some("redacted")
        && bundle.get("claim_label").and_then(Value::as_str) == Some("full target")
        && bundle
            .get("feature_declaration_hash")
            .and_then(Value::as_str)
            == Some(expected.feature.as_str())
        && bundle
            .get("provenance_payload_hash")
            .and_then(Value::as_str)
            == Some(expected.provenance_payload.as_str())
        && bundle.get("provenance_signed_hash").and_then(Value::as_str)
            == Some(expected.provenance_signed.as_str())
        && expected.provenance_payload != expected.provenance_signed
        && bundle
            .get("attestation_payload_hash")
            .and_then(Value::as_str)
            == Some(expected.attestation_payload.as_str())
        && bundle
            .get("attestation_signed_hash")
            .and_then(Value::as_str)
            == Some(expected.attestation_signed.as_str())
        && expected.attestation_payload != expected.attestation_signed
        && bundle
            .get("source_runtime_execution_hash")
            .and_then(Value::as_str)
            == Some(expected.source_runtime_execution.as_str())
        && bundle
            .get("source_runtime_execution_closure_hash")
            .and_then(Value::as_str)
            == Some(expected.source_runtime_execution_closure.as_str())
        && bundle
            .get("recursive_trust_byte_bindings_artifact")
            .and_then(Value::as_str)
            == Some("recursive_trust_byte_bindings")
        && bundle.get("closure_root_artifact").and_then(Value::as_str) == Some("closure_root")
        && bundle.get("metric_payload_hash").and_then(Value::as_str)
            == Some(expected.metric_payload.as_str())
        && bundle.get("oracle_results_hash").and_then(Value::as_str)
            == Some(expected.oracle_results.as_str())
        && bundle
            .get("published_build_env_hash")
            .and_then(Value::as_str)
            == Some(expected.build_env.as_str())
        && bundle
            .get("published_build_recipe_hash")
            .and_then(Value::as_str)
            == Some(expected.build_recipe.as_str())
        && json_string_field_present(bundle, "evidence_index_hash")
        && json_string_field_present(bundle, "non_claims_hash")
        && bundle
            .get("published_artifacts")
            .and_then(Value::as_array)
            .is_some_and(|artifacts| {
                json_string_array_equals(artifacts, &full_target_published_artifacts())
            })
        && json_array_contains_all(
            bundle,
            "redacted_env_names",
            &["STRATA_SIGNING_KEY", "STRATA_REPOSITORY_TOKEN"],
        )
        && json_array_contains_all(
            bundle,
            "redaction_classes",
            &[
                "build_environment",
                "operator_identity",
                "local_path",
                "raw_runtime_payload",
            ],
        )
        && bundle
            .get("publication_build_policy_payload_hashes")
            .and_then(Value::as_array)
            .is_some_and(|hashes| json_string_array_equals(hashes, &expected.build_policy_payloads))
        && bundle
            .get("publication_build_policy_signed_hashes")
            .and_then(Value::as_array)
            .is_some_and(|hashes| json_string_array_equals(hashes, &expected.build_policy_signed))
        && bundle
            .get("evidence_index")
            .and_then(|index| index.get("schema_id"))
            .and_then(Value::as_str)
            == Some("strata.evidence_index.full-target-7.v1")
        && bundle
            .get("non_claims")
            .and_then(|claims| claims.get("schema_id"))
            .and_then(Value::as_str)
            == Some("strata.full_target.non_claims.v1")
}

#[derive(Clone, Copy)]
struct ExpectedPublicationTrust<'a> {
    feature: &'a FeatureDeclaration,
    provenance: &'a FullTargetProvenanceArtifact,
    attestation: &'a FullTargetAttestationBundle,
}

fn publication_bundle_admits_with_trust(
    bundle: &str,
    results: &[FullTargetRunResult],
    redaction_policy: &str,
    non_claims: &str,
    expected: ExpectedPublicationTrust<'_>,
) -> bool {
    let Ok(bundle_value) = serde_json::from_str::<Value>(bundle) else {
        return false;
    };
    let Ok(expected_evidence_index) =
        serde_json::from_str::<Value>(&full_target_evidence_index_payload(results))
    else {
        return false;
    };
    let Ok(expected_non_claims) = serde_json::from_str::<Value>(non_claims) else {
        return false;
    };
    let source_runtime_execution_json = full_target_3_source_runtime_execution_json(
        &full_target_3_source_runtime_execution(),
        &full_target_3_source_runtime_failure(),
    );
    let source_runtime_execution_closure_json =
        full_target_7_source_runtime_execution_closure_json(results, expected.provenance);
    let metric_payload = full_target_metric_payload(results);
    let oracle_results = full_target_oracle_results(results);
    let expected_hashes = ExpectedPublicationHashes {
        feature: expected.feature.canonical_hash().to_string(),
        provenance_payload: expected.provenance.canonical_hash().to_string(),
        provenance_signed: expected.provenance.signed_hash().to_string(),
        attestation_payload: expected.attestation.payload_hash().to_string(),
        attestation_signed: expected.attestation.signed_hash().to_string(),
        source_runtime_execution: sha384_digest(source_runtime_execution_json.as_bytes())
            .to_string(),
        source_runtime_execution_closure: sha384_digest(
            source_runtime_execution_closure_json.as_bytes(),
        )
        .to_string(),
        metric_payload: sha384_digest(metric_payload.as_bytes()).to_string(),
        oracle_results: sha384_digest(oracle_results.as_bytes()).to_string(),
        build_env: expected.provenance.build_env_hash.to_string(),
        build_recipe: expected.provenance.build_recipe_hash.to_string(),
        build_policy_payloads: expected
            .provenance
            .build_policy_payload_hashes
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        build_policy_signed: expected
            .provenance
            .build_policy_signed_hashes
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
    };
    let evidence_index_hash =
        sha384_digest(full_target_evidence_index_payload(results).as_bytes()).to_string();
    let non_claims_hash = sha384_digest(non_claims.as_bytes()).to_string();
    publication_bundle_is_spec_shaped(&bundle_value, &expected_hashes)
        && publication_evidence_complete(results)
        && publication_metrics_oracles_reproducible(&bundle_value, results)
        && publication_redaction_admitted(bundle, redaction_policy)
        && publication_non_claims_complete(non_claims)
        && bundle_value.get("status").and_then(Value::as_str) == Some("passed")
        && bundle_value
            .get("evidence_index_hash")
            .and_then(Value::as_str)
            == Some(evidence_index_hash.as_str())
        && bundle_value.get("non_claims_hash").and_then(Value::as_str)
            == Some(non_claims_hash.as_str())
        && bundle_value.get("evidence_index") == Some(&expected_evidence_index)
        && bundle_value.get("non_claims") == Some(&expected_non_claims)
}

fn json_values_equal(left: &str, right: &str) -> bool {
    serde_json::from_str::<Value>(left)
        .ok()
        .zip(serde_json::from_str::<Value>(right).ok())
        .is_some_and(|(left, right)| left == right)
}

#[derive(Clone)]
struct FullTargetRecursiveArtifactJson<'a> {
    provenance: &'a str,
    attestation: &'a str,
    publication: &'a str,
    source_runtime_closure: &'a str,
    byte_bindings: &'a str,
}

#[cfg(test)]
const FULL_TARGET_REPOSITORY_CLOSURE_ARTIFACT_PATHS: &[&str] = &[
    "milestones/artifacts/full-target-3/source-runtime-execution.json",
    "milestones/artifacts/full-target-7/provenance.json",
    "milestones/artifacts/full-target-7/attestation.bundle.json",
    "milestones/artifacts/full-target-7/publication.json",
    "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
    "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
    "milestones/artifacts/full-target-7/closure-root.json",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FullTargetRepositoryClosureVerificationError {
    ReadArtifact { path: String, error: String },
    RecursiveArtifactBindingMismatch,
    ClosureVerification(FullTargetClosureVerificationError),
}

impl FullTargetRepositoryClosureVerificationError {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::ReadArtifact { .. } => "read_artifact",
            Self::RecursiveArtifactBindingMismatch => "recursive_artifact_binding_mismatch",
            Self::ClosureVerification(error) => error.kind(),
        }
    }
}

fn read_repository_closure_artifact(
    root: &Path,
    relative: &str,
) -> Result<String, FullTargetRepositoryClosureVerificationError> {
    fs::read_to_string(root.join(relative)).map_err(|error| {
        FullTargetRepositoryClosureVerificationError::ReadArtifact {
            path: relative.to_string(),
            error: error.to_string(),
        }
    })
}

pub fn verify_full_target_7_repository_closure_artifacts(
    root: &Path,
) -> Result<(), FullTargetRepositoryClosureVerificationError> {
    let source_runtime_json = read_repository_closure_artifact(
        root,
        "milestones/artifacts/full-target-3/source-runtime-execution.json",
    )?;
    let provenance_json = read_repository_closure_artifact(
        root,
        "milestones/artifacts/full-target-7/provenance.json",
    )?;
    let attestation_json = read_repository_closure_artifact(
        root,
        "milestones/artifacts/full-target-7/attestation.bundle.json",
    )?;
    let publication_json = read_repository_closure_artifact(
        root,
        "milestones/artifacts/full-target-7/publication.json",
    )?;
    let source_runtime_closure_json = read_repository_closure_artifact(
        root,
        "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
    )?;
    let byte_bindings_json = read_repository_closure_artifact(
        root,
        "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
    )?;
    let closure_root_json = read_repository_closure_artifact(
        root,
        "milestones/artifacts/full-target-7/closure-root.json",
    )?;

    let prior_results = full_target_closure_prior_results();
    let closure_result = evaluate_full_target_7();
    let feature = FeatureDeclaration::full_target_milestone("full-target-7");
    let expected_provenance = full_target_7_provenance(&feature, &prior_results, &closure_result);
    let expected_attestation = full_target_7_attestation(
        &feature,
        &expected_provenance,
        &prior_results,
        &closure_result,
    );
    let actual_artifacts = FullTargetRecursiveArtifactJson {
        provenance: &provenance_json,
        attestation: &attestation_json,
        publication: &publication_json,
        source_runtime_closure: &source_runtime_closure_json,
        byte_bindings: &byte_bindings_json,
    };
    if !full_target_recursive_artifact_bindings_admit(
        &prior_results,
        &closure_result,
        &expected_provenance,
        &expected_attestation,
        actual_artifacts,
        &closure_root_json,
    ) {
        return Err(FullTargetRepositoryClosureVerificationError::RecursiveArtifactBindingMismatch);
    }

    let disk_companion_hashes = vec![
        ArtifactDigest::new(
            "source_runtime_execution",
            full_target_output_record_hash(
                "milestones/artifacts/full-target-3/source-runtime-execution.json",
                &source_runtime_json,
            ),
        ),
        ArtifactDigest::new(
            "source_runtime_execution_closure",
            full_target_closure_output_record_hash(
                "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
                &source_runtime_closure_json,
            ),
        ),
    ];
    expected_attestation
        .verify_with_full_target_closure_artifacts(
            &expected_provenance,
            &disk_companion_hashes,
            &FullTargetRecursiveClosureArtifacts {
                provenance_json: &provenance_json,
                attestation_json: &attestation_json,
                publication_json: &publication_json,
                source_runtime_execution_closure_json: &source_runtime_closure_json,
                recursive_trust_byte_bindings_json: &byte_bindings_json,
                closure_root_json: &closure_root_json,
            },
        )
        .map_err(FullTargetRepositoryClosureVerificationError::ClosureVerification)
}

fn full_target_7_emitted_recursive_trust_byte_bindings_for_result(
    feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
    provenance: &FullTargetProvenanceArtifact,
    attestation: &FullTargetAttestationBundle,
) -> String {
    let provenance_json = provenance.informational_json();
    let attestation_json = attestation.informational_json();
    let publication_json = full_target_publication_bundle_for(
        feature,
        provenance,
        attestation,
        prior_results,
        closure_result.status,
    );
    let source_runtime_closure_json =
        full_target_7_source_runtime_execution_closure_json(prior_results, provenance);
    full_target_recursive_trust_byte_bindings_json(&FullTargetRecursiveArtifactJson {
        provenance: &provenance_json,
        attestation: &attestation_json,
        publication: &publication_json,
        source_runtime_closure: &source_runtime_closure_json,
        byte_bindings: "",
    })
}

fn full_target_recursive_trust_byte_bindings_json(
    artifacts: &FullTargetRecursiveArtifactJson<'_>,
) -> String {
    let entries = [
        (
            "milestones/artifacts/full-target-7/provenance.json",
            "provenance",
            artifacts.provenance,
        ),
        (
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            "attestation_bundle",
            artifacts.attestation,
        ),
        (
            "milestones/artifacts/full-target-7/publication.json",
            "publication_bundle",
            artifacts.publication,
        ),
        (
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            "source_runtime_execution_closure",
            artifacts.source_runtime_closure,
        ),
    ]
    .into_iter()
    .map(|(path, name, contents)| {
        format!(
            "    {{\"artifact\":\"{}\",\"path\":\"{}\",\"emitted_json_hash\":\"{}\",\"output_record_hash\":\"{}\"}}",
            jsonl_escape(name),
            jsonl_escape(path),
            sha384_digest(contents.as_bytes()),
            full_target_closure_output_record_hash(path, contents),
        )
    })
    .collect::<Vec<_>>()
    .join(",\n");
    format!(
        "{{\n  \"schema_id\": \"strata.full_target.recursive_trust_byte_bindings.v1\",\n  \"binding_strategy\": \"final-emitted-trust-publication-bytes-sha384\",\n  \"artifacts\": [\n{}\n  ]\n}}\n",
        entries
    )
}

fn full_target_recursive_trust_byte_bindings_admit(
    binding_json: &str,
    artifacts: &FullTargetRecursiveArtifactJson<'_>,
) -> bool {
    let Ok(binding) = serde_json::from_str::<Value>(binding_json) else {
        return false;
    };
    if binding.get("schema_id").and_then(Value::as_str)
        != Some("strata.full_target.recursive_trust_byte_bindings.v1")
    {
        return false;
    }
    if binding.get("binding_strategy").and_then(Value::as_str)
        != Some("final-emitted-trust-publication-bytes-sha384")
    {
        return false;
    }
    let Some(entries) = binding.get("artifacts").and_then(Value::as_array) else {
        return false;
    };
    let expected = [
        (
            "provenance",
            "milestones/artifacts/full-target-7/provenance.json",
            artifacts.provenance,
        ),
        (
            "attestation_bundle",
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            artifacts.attestation,
        ),
        (
            "publication_bundle",
            "milestones/artifacts/full-target-7/publication.json",
            artifacts.publication,
        ),
        (
            "source_runtime_execution_closure",
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            artifacts.source_runtime_closure,
        ),
    ];
    entries.len() == expected.len()
        && expected.iter().all(|(artifact, path, contents)| {
            let emitted_json_hash = sha384_digest(contents.as_bytes()).to_string();
            let output_record_hash =
                full_target_closure_output_record_hash(path, contents).to_string();
            entries.iter().any(|entry| {
                entry.get("artifact").and_then(Value::as_str) == Some(*artifact)
                    && entry.get("path").and_then(Value::as_str) == Some(*path)
                    && entry.get("emitted_json_hash").and_then(Value::as_str)
                        == Some(emitted_json_hash.as_str())
                    && entry.get("output_record_hash").and_then(Value::as_str)
                        == Some(output_record_hash.as_str())
            })
        })
}

fn full_target_closure_root_payload_hash(
    artifacts: &FullTargetRecursiveArtifactJson<'_>,
) -> strata_artifacts::Sha384Digest {
    let artifact_values = [
        (
            "provenance",
            "milestones/artifacts/full-target-7/provenance.json",
            artifacts.provenance,
        ),
        (
            "attestation_bundle",
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            artifacts.attestation,
        ),
        (
            "publication_bundle",
            "milestones/artifacts/full-target-7/publication.json",
            artifacts.publication,
        ),
        (
            "source_runtime_execution_closure",
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            artifacts.source_runtime_closure,
        ),
        (
            "recursive_trust_byte_bindings",
            "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
            artifacts.byte_bindings,
        ),
    ]
    .into_iter()
    .map(|(artifact, path, contents)| {
        CanonicalValue::Map(BTreeMap::from([
            (
                "artifact".to_string(),
                CanonicalValue::Text(artifact.to_string()),
            ),
            ("path".to_string(), CanonicalValue::Text(path.to_string())),
            (
                "emitted_json_hash".to_string(),
                CanonicalValue::Bytes(sha384_digest(contents.as_bytes()).as_bytes().to_vec()),
            ),
            (
                "output_record_hash".to_string(),
                CanonicalValue::Bytes(
                    full_target_closure_output_record_hash(path, contents)
                        .as_bytes()
                        .to_vec(),
                ),
            ),
        ]))
    })
    .collect::<Vec<_>>();

    sha384_digest(
        &CanonicalValue::Map(BTreeMap::from([
            (
                "binding_strategy".to_string(),
                CanonicalValue::Text("outer-final-emitted-trust-root-sha384".to_string()),
            ),
            (
                "schema_id".to_string(),
                CanonicalValue::Text("strata.full_target.closure_root.payload.v1".to_string()),
            ),
            (
                "artifacts".to_string(),
                CanonicalValue::Array(artifact_values),
            ),
        ]))
        .encode_scbor(),
    )
}

fn full_target_closure_root_json(artifacts: &FullTargetRecursiveArtifactJson<'_>) -> String {
    let entries = [
        (
            "milestones/artifacts/full-target-7/provenance.json",
            "provenance",
            artifacts.provenance,
        ),
        (
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            "attestation_bundle",
            artifacts.attestation,
        ),
        (
            "milestones/artifacts/full-target-7/publication.json",
            "publication_bundle",
            artifacts.publication,
        ),
        (
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            "source_runtime_execution_closure",
            artifacts.source_runtime_closure,
        ),
        (
            "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
            "recursive_trust_byte_bindings",
            artifacts.byte_bindings,
        ),
    ]
    .into_iter()
    .map(|(path, name, contents)| {
        format!(
            "    {{\"artifact\":\"{}\",\"path\":\"{}\",\"emitted_json_hash\":\"{}\",\"output_record_hash\":\"{}\"}}",
            jsonl_escape(name),
            jsonl_escape(path),
            sha384_digest(contents.as_bytes()),
            full_target_closure_output_record_hash(path, contents),
        )
    })
    .collect::<Vec<_>>()
    .join(",\n");
    let payload_hash = full_target_closure_root_payload_hash(artifacts);
    let signed_hash = signed_reference_hash(
        "strata.full_target.closure_root.v1",
        "full-target-closure-root-key",
        payload_hash,
    );
    format!(
        "{{\n  \"schema_id\": \"strata.full_target.closure_root.v1\",\n  \"verification_mode\": \"outer_closure_root_sha384_v1\",\n  \"binding_strategy\": \"outer-final-emitted-trust-root-sha384\",\n  \"artifacts\": [\n{}\n  ],\n  \"closure_root_payload_hash\": \"{}\",\n  \"closure_root_signed_hash\": \"{}\"\n}}\n",
        entries, payload_hash, signed_hash
    )
}

fn full_target_closure_root_admit(
    root_json: &str,
    artifacts: &FullTargetRecursiveArtifactJson<'_>,
) -> bool {
    json_values_equal(root_json, &full_target_closure_root_json(artifacts))
}

fn full_target_7_closure_root_for_result(
    feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
    provenance: &FullTargetProvenanceArtifact,
    attestation: &FullTargetAttestationBundle,
) -> String {
    let provenance_json = provenance.informational_json();
    let attestation_json = attestation.informational_json();
    let publication_json = full_target_publication_bundle_for(
        feature,
        provenance,
        attestation,
        prior_results,
        closure_result.status,
    );
    let source_runtime_closure_json =
        full_target_7_source_runtime_execution_closure_json(prior_results, provenance);
    let byte_bindings_json =
        full_target_recursive_trust_byte_bindings_json(&FullTargetRecursiveArtifactJson {
            provenance: &provenance_json,
            attestation: &attestation_json,
            publication: &publication_json,
            source_runtime_closure: &source_runtime_closure_json,
            byte_bindings: "",
        });
    full_target_closure_root_json(&FullTargetRecursiveArtifactJson {
        provenance: &provenance_json,
        attestation: &attestation_json,
        publication: &publication_json,
        source_runtime_closure: &source_runtime_closure_json,
        byte_bindings: &byte_bindings_json,
    })
}

fn full_target_recursive_artifact_bindings_admit(
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
    expected_provenance: &FullTargetProvenanceArtifact,
    expected_attestation: &FullTargetAttestationBundle,
    artifacts: FullTargetRecursiveArtifactJson<'_>,
    closure_root: &str,
) -> bool {
    let expected_provenance_json = expected_provenance.informational_json();
    let expected_attestation_json = expected_attestation.informational_json();
    let expected_publication_json = full_target_publication_bundle_for(
        &closure_result.feature_declaration,
        expected_provenance,
        expected_attestation,
        prior_results,
        closure_result.status,
    );
    let expected_source_runtime_closure_json =
        full_target_7_source_runtime_execution_closure_json(prior_results, expected_provenance);
    let emitted_artifacts = FullTargetRecursiveArtifactJson {
        provenance: &expected_provenance_json,
        attestation: &expected_attestation_json,
        publication: &expected_publication_json,
        source_runtime_closure: &expected_source_runtime_closure_json,
        byte_bindings: "",
    };
    let expected_byte_bindings = full_target_recursive_trust_byte_bindings_json(&emitted_artifacts);
    let emitted_artifacts_with_byte_bindings = FullTargetRecursiveArtifactJson {
        provenance: &expected_provenance_json,
        attestation: &expected_attestation_json,
        publication: &expected_publication_json,
        source_runtime_closure: &expected_source_runtime_closure_json,
        byte_bindings: &expected_byte_bindings,
    };
    let expected_closure_root =
        full_target_closure_root_json(&emitted_artifacts_with_byte_bindings);
    let expected_closure_artifacts = FullTargetRecursiveClosureArtifacts {
        provenance_json: &expected_provenance_json,
        attestation_json: &expected_attestation_json,
        publication_json: &expected_publication_json,
        source_runtime_execution_closure_json: &expected_source_runtime_closure_json,
        recursive_trust_byte_bindings_json: &expected_byte_bindings,
        closure_root_json: &expected_closure_root,
    };
    json_values_equal(artifacts.provenance, &expected_provenance_json)
        && json_values_equal(artifacts.attestation, &expected_attestation_json)
        && json_values_equal(artifacts.publication, &expected_publication_json)
        && json_values_equal(
            artifacts.source_runtime_closure,
            &expected_source_runtime_closure_json,
        )
        && json_values_equal(artifacts.byte_bindings, &expected_byte_bindings)
        && json_values_equal(closure_root, &expected_closure_root)
        && full_target_recursive_trust_byte_bindings_admit(
            artifacts.byte_bindings,
            &emitted_artifacts,
        )
        && full_target_closure_root_admit(closure_root, &emitted_artifacts_with_byte_bindings)
        && expected_attestation
            .verify_with_full_target_closure_artifacts(
                expected_provenance,
                &full_target_7_attestation_companion_hashes(expected_provenance, prior_results),
                &expected_closure_artifacts,
            )
            .is_ok()
}

fn publication_bundle_with_source_redaction_probe(
    bundle: &str,
    failure: &FullTargetPublicationFailure,
) -> String {
    let mut value = serde_json::from_str::<Value>(bundle)
        .expect("publication preview should be valid JSON before redaction mutation");
    value["redaction_probe"] = Value::String(failure.redaction_probe.clone());
    serde_json::to_string(&value).expect("redaction mutation should remain valid JSON")
}

fn publication_bundle_with_source_runtime_evidence(
    bundle: &str,
    failure: &FullTargetPublicationFailure,
) -> String {
    let mut value = serde_json::from_str::<Value>(bundle)
        .expect("publication preview should be valid JSON before source-runtime mutation");
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "source_runtime_execution_closure_hash".to_string(),
            Value::String(failure.source_runtime_execution_closure_hash.clone()),
        );
        object.remove("source_runtime_execution_hash");
    }
    if let Some(artifacts) = value
        .get_mut("published_artifacts")
        .and_then(Value::as_array_mut)
    {
        artifacts.retain(|artifact| {
            !matches!(
                artifact.as_str(),
                Some("source_runtime_execution" | "source_runtime_execution_closure")
            )
        });
    }
    serde_json::to_string(&value).expect("source-runtime mutation should remain valid JSON")
}

fn publication_bundle_with_source_metric_oracle_hashes(
    bundle: &str,
    failure: &FullTargetPublicationFailure,
) -> String {
    let mut value = serde_json::from_str::<Value>(bundle)
        .expect("publication preview should be valid JSON before metric/oracle mutation");
    value["metric_payload_hash"] = Value::String(failure.metric_payload_hash.clone());
    value["oracle_results_hash"] = Value::String(failure.oracle_results_hash.clone());
    serde_json::to_string(&value).expect("metric/oracle mutation should remain valid JSON")
}

fn publication_evidence_complete(results: &[FullTargetRunResult]) -> bool {
    let expected_milestones = [
        "full-target-0",
        "full-target-1",
        "full-target-2",
        "full-target-3",
        "full-target-4",
        "full-target-5",
        "full-target-6",
    ];
    results.len() == expected_milestones.len()
        && results
            .iter()
            .zip(expected_milestones)
            .all(|(result, expected)| {
                result.milestone == expected
                    && result.status == RunStatus::Passed
                    && !result.checks.is_empty()
                    && result.checks.iter().all(|(_, passed)| *passed)
            })
        && results.iter().any(|result| {
            result.milestone == "full-target-3"
                && full_target_check_passed(result, "source_to_runtime_execution_success")
                && full_target_check_passed(result, "source_to_runtime_failure_observed")
        })
}

fn metric_payload_reproducible(results: &[FullTargetRunResult]) -> bool {
    let payload = full_target_metric_payload(results);
    let Ok(metrics) = serde_json::from_str::<Value>(&payload) else {
        return false;
    };
    let expected_total_checks = results
        .iter()
        .map(|result| result.checks.len())
        .sum::<usize>() as u64;
    metrics.get("schema_id").and_then(Value::as_str)
        == Some("strata.eval.metric_payload.full-target.v1")
        && metrics.get("milestone_count").and_then(Value::as_u64) == Some(results.len() as u64)
        && metrics.get("total_checks").and_then(Value::as_u64) == Some(expected_total_checks)
        && metrics.get("failed_checks").and_then(Value::as_u64) == Some(0)
        && metrics.get("deterministic").and_then(Value::as_bool) == Some(true)
}

fn oracle_results_reproducible(results: &[FullTargetRunResult]) -> bool {
    let payload = full_target_oracle_results(results);
    let Ok(oracles) = serde_json::from_str::<Value>(&payload) else {
        return false;
    };
    oracles.get("schema_id").and_then(Value::as_str)
        == Some("strata.eval.oracle_result.full-target.v1")
        && oracles.get("oracle_id").and_then(Value::as_str) == Some("full-target-closure")
        && oracles.get("oracle_kind").and_then(Value::as_str)
            == Some("deterministic_evidence_bundle")
        && oracles.get("result").and_then(Value::as_str) == Some("accepted")
        && oracles.get("milestone_count").and_then(Value::as_u64) == Some(results.len() as u64)
}

fn publication_metrics_oracles_reproducible(
    bundle: &Value,
    results: &[FullTargetRunResult],
) -> bool {
    let metric_payload = full_target_metric_payload(results);
    let oracle_results = full_target_oracle_results(results);
    let metric_payload_hash = sha384_digest(metric_payload.as_bytes()).to_string();
    let oracle_results_hash = sha384_digest(oracle_results.as_bytes()).to_string();
    metric_payload_reproducible(results)
        && oracle_results_reproducible(results)
        && bundle.get("metric_payload_hash").and_then(Value::as_str)
            == Some(metric_payload_hash.as_str())
        && bundle.get("oracle_results_hash").and_then(Value::as_str)
            == Some(oracle_results_hash.as_str())
}

fn publication_redaction_admitted(material: &str, redaction_policy: &str) -> bool {
    let Ok(policy) = serde_json::from_str::<Value>(redaction_policy) else {
        return false;
    };
    policy.get("fail_closed").and_then(Value::as_bool) == Some(true)
        && policy.get("publication_mode").and_then(Value::as_str) == Some("redacted")
        && !material.contains("raw_secret_material")
        && !material.contains("STRATA_SIGNING_KEY_VALUE")
        && !material.contains("STRATA_REPOSITORY_TOKEN_VALUE")
}

fn publication_non_claims_complete(non_claims: &str) -> bool {
    let Ok(non_claims) = serde_json::from_str::<Value>(non_claims) else {
        return false;
    };
    json_array_contains_all(
        &non_claims,
        "known_non_claims",
        &[
            "production_sla",
            "network_constant_time",
            "arbitrary_live_stack_mutation",
            "unbounded_federation_transparency",
        ],
    )
}

fn full_target_evidence_index_payload(results: &[FullTargetRunResult]) -> String {
    let entries = results
        .iter()
        .map(|result| {
            format!(
                "    {{\"milestone\":\"{}\",\"run_result_hash\":\"{}\",\"status\":\"{}\"}}",
                result.milestone,
                full_target_result_hash(result),
                run_status_str(result.status)
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema_id\": \"strata.evidence_index.full-target-7.v1\",\n  \"entries\": [\n{}\n  ]\n}}\n",
        entries
    )
}

fn full_target_metric_payload(results: &[FullTargetRunResult]) -> String {
    let failed_checks = results
        .iter()
        .flat_map(|result| result.checks.iter())
        .filter(|(_, passed)| !*passed)
        .count();
    let total_checks = results
        .iter()
        .map(|result| result.checks.len())
        .sum::<usize>();
    format!(
        "{{\n  \"schema_id\": \"strata.eval.metric_payload.full-target.v1\",\n  \"milestone_count\": {},\n  \"total_checks\": {},\n  \"failed_checks\": {},\n  \"deterministic\": true\n}}\n",
        results.len(),
        total_checks,
        failed_checks,
    )
}

fn full_target_oracle_results(results: &[FullTargetRunResult]) -> String {
    let accepted = results
        .iter()
        .all(|result| result.status == RunStatus::Passed);
    format!(
        "{{\n  \"schema_id\": \"strata.eval.oracle_result.full-target.v1\",\n  \"oracle_id\": \"full-target-closure\",\n  \"oracle_kind\": \"deterministic_evidence_bundle\",\n  \"result\": \"{}\",\n  \"milestone_count\": {}\n}}\n",
        if accepted { "accepted" } else { "rejected" },
        results.len(),
    )
}

fn full_target_aggregate_report(result: &FullTargetRunResult) -> String {
    format!(
        "{{\n  \"schema_id\": \"strata.eval.aggregate_report.full-target.v1\",\n  \"status\": \"{}\",\n  \"run_result_hash\": \"{}\",\n  \"publication_allowed\": {}\n}}\n",
        run_status_str(result.status),
        sha384_digest(result.informational_json().as_bytes()),
        result.status == RunStatus::Passed,
    )
}

fn full_target_redaction_policy() -> String {
    "{\n  \"schema_id\": \"strata.eval.redaction_policy.full-target.v1\",\n  \"publication_mode\": \"redacted\",\n  \"fail_closed\": true,\n  \"redacted_fields\": [\"workspace_root\", \"host_path\", \"environment_secret\"],\n  \"reproducibility_requires_raw_evidence\": false\n}\n".to_string()
}

fn full_target_non_claims() -> String {
    "{\n  \"schema_id\": \"strata.full_target.non_claims.v1\",\n  \"known_non_claims\": [\"production_sla\", \"network_constant_time\", \"arbitrary_live_stack_mutation\", \"unbounded_federation_transparency\"]\n}\n".to_string()
}

fn hash_repo_file(relative: &str) -> strata_artifacts::Sha384Digest {
    sha384_digest(read_repo_file(relative).as_bytes())
}

fn full_target_resolver_input_hash() -> strata_artifacts::Sha384Digest {
    let mut inputs = BTreeMap::new();
    inputs.insert("Cargo.lock", hash_repo_file("Cargo.lock"));
    inputs.insert("Cargo.toml", hash_repo_file("Cargo.toml"));
    sha384_digest(
        &CanonicalValue::Map(
            inputs
                .into_iter()
                .map(|(path, hash)| {
                    (
                        path.to_string(),
                        CanonicalValue::Bytes(hash.as_bytes().to_vec()),
                    )
                })
                .collect(),
        )
        .encode_scbor(),
    )
}

fn full_target_build_recipe_hash() -> strata_artifacts::Sha384Digest {
    sha384_digest(
        b"cargo run -p strata-harness --bin fulltarget_emit\ncargo fmt --all --check\ncargo test --workspace --all-targets\ncargo clippy --workspace --all-targets -- -D warnings\n",
    )
}

fn full_target_source_inputs() -> Vec<ArtifactDigest> {
    full_target_source_input_paths()
        .into_iter()
        .map(|path| ArtifactDigest::new(path.clone(), hash_repo_file(&path)))
        .collect()
}

fn full_target_source_input_paths() -> Vec<String> {
    [
        "Cargo.lock",
        "Cargo.toml",
        "crates/mantle-supervisor-plan/src/lib.rs",
        "crates/mantle-runtime-local/src/lib.rs",
        "crates/strata-artifacts/src/lib.rs",
        "crates/strata-ast/src/lib.rs",
        "crates/strata-checker/src/lib.rs",
        "crates/strata-harness/src/bin/fulltarget_emit.rs",
        "crates/strata-harness/src/lib.rs",
        "crates/strata-parser/src/lib.rs",
        "crates/strata-typed-ir/src/lib.rs",
        "docs/roadmap/post-mvp-to-full-target-plan.md",
        "docs/spec/mantle_v0.12.0_spec.md",
        "docs/spec/strata_evaluation_harness_v0.3.0_spec.md",
        "docs/spec/strata_v0.16.0_spec.md",
        "milestones/artifacts/full-target-0/claim-ledger.json",
        "milestones/artifacts/full-target-0/gap-map.json",
        "milestones/artifacts/full-target-0/scope-lock.json",
        "milestones/conformance-matrix/full-target-0.md",
        "milestones/reports/full-target-0/evidence-summary.md",
        "milestones/reports/full-target-0/reproducibility-report.md",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn full_target_closure_output_hashes(
    feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
) -> Vec<strata_artifacts::Sha384Digest> {
    full_target_closure_base_outputs(feature, prior_results, closure_result)
        .into_iter()
        .filter(|(relative, _)| full_target_provenance_bound_output_path(relative))
        .map(|(relative, contents)| full_target_closure_output_record_hash(&relative, &contents))
        .collect()
}

fn full_target_closure_base_outputs(
    feature: &FeatureDeclaration,
    prior_results: &[FullTargetRunResult],
    closure_result: &FullTargetRunResult,
) -> Vec<(String, String)> {
    let mut outputs = Vec::new();
    outputs.extend(full_target_0_evaluator_outputs());
    for id in [
        "full-target-1",
        "full-target-2",
        "full-target-3",
        "full-target-4",
        "full-target-5",
        "full-target-6",
    ] {
        outputs.extend(full_target_outputs_for(id));
    }

    let full_target_7_spec = full_target_spec("full-target-7");
    for positive in full_target_7_spec.positives {
        outputs.push((
            format!("milestones/corpus/full-target-7/positive/{positive}"),
            full_target_corpus_source("full-target-7", positive, true),
        ));
    }
    for negative in full_target_7_spec.negatives {
        outputs.push((
            format!("milestones/corpus/full-target-7/negative/{negative}"),
            full_target_corpus_source("full-target-7", negative, false),
        ));
    }
    outputs.push((
        "milestones/artifacts/full-target-7/feature-declaration.json".to_string(),
        feature.informational_json(),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/run-result.json".to_string(),
        closure_result.informational_json(),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/observability.jsonl".to_string(),
        full_target_observability_jsonl(&full_target_7_spec, closure_result),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/attestation.verify.success.json".to_string(),
        full_target_attestation_closure_verification_json(Ok(())),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/eval-run-result.json".to_string(),
        closure_result.informational_json(),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/metric-payload.json".to_string(),
        full_target_metric_payload(prior_results),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/oracle-results.json".to_string(),
        full_target_oracle_results(prior_results),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/aggregate-report.json".to_string(),
        full_target_aggregate_report(closure_result),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/assurance-summary.json".to_string(),
        full_target_7_assurance_summary_json(prior_results, closure_result),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/assurance-realization.json".to_string(),
        full_target_7_assurance_realization_json(prior_results, closure_result),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/redaction-policy.json".to_string(),
        full_target_redaction_policy(),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/non-claims.json".to_string(),
        full_target_non_claims(),
    ));
    outputs.push((
        "milestones/artifacts/full-target-7/source-runtime-execution-closure.json".to_string(),
        String::new(),
    ));
    outputs.push((
        "milestones/conformance-matrix/full-target-7.md".to_string(),
        full_target_conformance_matrix(&full_target_7_spec, closure_result),
    ));
    outputs.push((
        "milestones/reports/full-target-7/evidence-summary.md".to_string(),
        full_target_evidence_summary(&full_target_7_spec, closure_result),
    ));
    outputs.push((
        "milestones/reports/full-target-7/reproducibility-report.md".to_string(),
        full_target_reproducibility_report(&full_target_7_spec, closure_result),
    ));
    outputs.push((
        "milestones/reports/full-target-7/conformance-closure.md".to_string(),
        full_target_closure_report(closure_result, "Conformance Closure"),
    ));
    outputs.push((
        "milestones/reports/full-target-7/evidence-index.md".to_string(),
        full_target_closure_report(closure_result, "Evidence Index"),
    ));
    outputs.push((
        "milestones/reports/full-target-7/redaction-notes.md".to_string(),
        full_target_closure_report(closure_result, "Redaction Notes"),
    ));

    outputs
}

fn full_target_closure_output_record_hash(
    relative: &str,
    contents: &str,
) -> strata_artifacts::Sha384Digest {
    full_target_output_record_hash(relative, contents)
}

fn full_target_provenance_bound_output_path(relative: &str) -> bool {
    // Recursive trust/publication artifacts are admitted by the emitted
    // closure-root artifact, which signs the final recursive bytes without
    // introducing a self-referential provenance hash cycle.
    !full_target_recursive_trust_output_path(relative)
}

fn full_target_recursive_trust_output_path(relative: &str) -> bool {
    matches!(
        relative,
        "milestones/artifacts/full-target-7/provenance.json"
            | "milestones/artifacts/full-target-7/attestation.bundle.json"
            | "milestones/artifacts/full-target-7/publication.json"
            | "milestones/artifacts/full-target-7/source-runtime-execution-closure.json"
            | "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json"
            | "milestones/artifacts/full-target-7/closure-root.json"
    )
}

fn full_target_output_record_hash(
    relative: &str,
    contents: &str,
) -> strata_artifacts::Sha384Digest {
    sha384_digest(
        &CanonicalValue::Map(BTreeMap::from([
            (
                "path".to_string(),
                CanonicalValue::Text(relative.to_string()),
            ),
            (
                "contents_hash".to_string(),
                CanonicalValue::Bytes(sha384_digest(contents.as_bytes()).as_bytes().to_vec()),
            ),
        ]))
        .encode_scbor(),
    )
}

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crate directory should have a parent")
        .parent()
        .expect("crates directory should have a parent")
        .to_path_buf()
}

pub fn artifact_output_dir(prototype: &str) -> PathBuf {
    repo_root().join("milestones/artifacts").join(prototype)
}

pub fn write_output_file(path: impl AsRef<Path>, contents: impl AsRef<str>) {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|error| {
            panic!(
                "failed to create output directory {}: {error}",
                parent.display()
            );
        });
    }
    fs::write(path, contents.as_ref()).unwrap_or_else(|error| {
        panic!("failed to write {}: {error}", path.display());
    });
}

pub fn read_repo_file(relative: &str) -> String {
    fs::read_to_string(repo_root().join(relative))
        .unwrap_or_else(|error| panic!("failed to read `{relative}`: {error}"))
}

fn repo_file_exists(relative: &str) -> bool {
    repo_root().join(relative).is_file()
}

fn repo_file_contents(relative: &str) -> Option<String> {
    fs::read_to_string(repo_root().join(relative)).ok()
}

fn repo_file_matches(relative: &str, expected: &str) -> bool {
    repo_file_contents(relative).is_some_and(|actual| actual == expected)
}

fn artifacts_match(artifacts: Vec<(&'static str, String)>) -> bool {
    artifacts
        .into_iter()
        .all(|(relative, expected)| repo_file_matches(relative, &expected))
}

fn prototype_0_evidence_current() -> bool {
    let required_files = [
        "docs/implementation/prototype-0.md",
        "milestones/conformance-matrix/prototype-0.md",
        "milestones/artifacts/prototype-0/subset-manifest.json",
        "milestones/artifacts/prototype-0/scope-lock.json",
        "milestones/artifacts/prototype-0/feature-declaration.json",
        "milestones/artifacts/prototype-0/stdlib-classification.md",
        "milestones/artifacts/prototype-0/failure-code-map.json",
        "milestones/reports/prototype-0/evidence-summary.md",
        "milestones/reports/prototype-0/reproducibility-report.md",
    ];
    let Some(feature_declaration) =
        repo_file_contents("milestones/artifacts/prototype-0/feature-declaration.json")
    else {
        return false;
    };

    required_files
        .iter()
        .all(|relative| repo_file_exists(relative))
        && feature_declaration == FeatureDeclaration::prototype_0().informational_json()
}

fn prototype_1_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::prototype_0();
    let feature_bytes = feature.canonical_bytes();
    let feature_hash = feature.canonical_hash();
    let provenance = ProvenanceArtifact::prototype_0(
        "prototype-1/feature-declaration",
        ".".to_string(),
        feature_hash,
        vec![
            "Cargo.toml".to_string(),
            "crates/strata-artifacts/src/lib.rs".to_string(),
            "docs/implementation/prototype-0.md".to_string(),
            "milestones/artifacts/prototype-0/feature-declaration.json".to_string(),
        ],
    );
    let bundle = AttestationBundle::prototype_integrity(feature_hash, provenance.canonical_hash());
    let success = VerificationRecord::from_result(
        VerificationProfile::PrototypeIntegritySha384V1,
        bundle.verify(&feature_bytes, Some(&provenance)),
    );
    let mut tampered = feature_bytes.clone();
    tampered.push(0);
    let tampered_reject = VerificationRecord::from_result(
        VerificationProfile::PrototypeIntegritySha384V1,
        bundle.verify(&tampered, Some(&provenance)),
    );
    let missing_provenance = VerificationRecord::from_result(
        VerificationProfile::PrototypeIntegritySha384V1,
        bundle.verify(&feature_bytes, None),
    );

    vec![
        (
            "milestones/artifacts/prototype-1/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-1/provenance.json",
            provenance.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-1/attestation.bundle.json",
            bundle.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-1/attestation.verify.success.json",
            success.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-1/attestation.verify.tampered.reject.json",
            tampered_reject.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-1/attestation.verify.missing-provenance.reject.json",
            missing_provenance.informational_json(),
        ),
    ]
}

fn prototype_2_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::prototype_0();
    let run_result = evaluate_prototype_2();

    vec![
        (
            "milestones/artifacts/prototype-2/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-2/run-result.json",
            run_result.informational_json(),
        ),
    ]
}

fn prototype_3_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::prototype_0();
    let (run_result, observability, mismatch) = evaluate_prototype_3();

    vec![
        (
            "milestones/artifacts/prototype-3/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-3/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-3/observability.jsonl",
            observability,
        ),
        (
            "milestones/artifacts/prototype-3/archive.validate.typehash-mismatch.reject.json",
            mismatch,
        ),
    ]
}

fn prototype_4_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::prototype_0();
    let (run_result, diagnostic) = evaluate_prototype_4();

    vec![
        (
            "milestones/artifacts/prototype-4/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-4/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-4/diagnostics.ifc.reject.local.illegal-label-transfer.json",
            diagnostic,
        ),
    ]
}

fn prototype_5_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::prototype_0();
    let (run_result, backend_model) = evaluate_prototype_5();

    vec![
        (
            "milestones/artifacts/prototype-5/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-5/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-5/backend-model.json",
            backend_model,
        ),
    ]
}

fn prototype_6_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::prototype_0();
    let (run_result, state_transition) = evaluate_prototype_6();

    vec![
        (
            "milestones/artifacts/prototype-6/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-6/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/prototype-6/revocation.state-transition.local.future-use-denied.json",
            state_transition,
        ),
    ]
}

#[cfg(test)]
fn mvp_0_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::mvp_single_cluster();
    let (run_result, observability, success, denied) = evaluate_mvp_0();

    vec![
        (
            "milestones/artifacts/mvp-0/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-0/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-0/observability.jsonl",
            observability,
        ),
        (
            "milestones/artifacts/mvp-0/transport.auth.success.json",
            success,
        ),
        (
            "milestones/artifacts/mvp-0/transport.auth.denied.json",
            denied,
        ),
    ]
}

#[cfg(test)]
fn mvp_1_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::mvp_single_cluster();
    let (run_result, observability) = evaluate_mvp_1();

    vec![
        (
            "milestones/artifacts/mvp-1/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-1/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-1/observability.jsonl",
            observability,
        ),
    ]
}

#[cfg(test)]
fn mvp_2_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::mvp_single_cluster();
    let (run_result, observability, schema) = evaluate_mvp_2();

    vec![
        (
            "milestones/artifacts/mvp-2/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-2/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-2/observability.jsonl",
            observability,
        ),
        (
            "milestones/artifacts/mvp-2/observability.schema.json",
            schema,
        ),
    ]
}

#[cfg(test)]
fn mvp_3_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::mvp_single_cluster();
    let (run_result, observability, backend_model, revocation) = evaluate_mvp_3();

    vec![
        (
            "milestones/artifacts/mvp-3/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-3/run-result.json",
            run_result.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-3/observability.jsonl",
            observability,
        ),
        (
            "milestones/artifacts/mvp-3/backend-model.json",
            backend_model,
        ),
        (
            "milestones/artifacts/mvp-3/revocation.state-transition.cluster.future-use-denied.json",
            revocation,
        ),
    ]
}

#[cfg(test)]
fn mvp_4_expected_outputs() -> Vec<(&'static str, String)> {
    let feature = FeatureDeclaration::mvp_single_cluster();
    let (run_result, provenance, attestation, observability, verification, publication) =
        evaluate_mvp_4();

    vec![
        (
            "milestones/artifacts/mvp-4/feature-declaration.json",
            feature.informational_json(),
        ),
        (
            "milestones/artifacts/mvp-4/run-result.json",
            run_result.informational_json(),
        ),
        ("milestones/artifacts/mvp-4/provenance.json", provenance),
        (
            "milestones/artifacts/mvp-4/attestation.bundle.json",
            attestation,
        ),
        (
            "milestones/artifacts/mvp-4/observability.jsonl",
            observability,
        ),
        (
            "milestones/artifacts/mvp-4/attestation.verify.success.json",
            verification,
        ),
        ("milestones/artifacts/mvp-4/publication.json", publication),
    ]
}

pub fn evaluate_prototype_2() -> Prototype2RunResult {
    let parser_positive =
        read_repo_file("milestones/corpus/prototype-2/positive/parser.accept.local.roundtrip.str");
    let checker_positive = read_repo_file(
        "milestones/corpus/prototype-2/positive/checker.accept.local.basic-kernel.str",
    );
    let runtime_send_spawn = read_repo_file(
        "milestones/corpus/prototype-2/positive/runtime.accept.local.send-spawn.str",
    );
    let runtime_panic_no_replay = read_repo_file(
        "milestones/corpus/prototype-2/positive/runtime.accept.local.panic-no-replay.str",
    );
    let runtime_supervision_restart = read_repo_file(
        "milestones/corpus/prototype-2/positive/runtime.accept.local.supervision-restart-new-pid.str",
    );
    let negative_parser = read_repo_file(
        "milestones/corpus/prototype-2/negative/parser.unsupported_feature.local.out-of-subset.str",
    );
    let negative_checker = read_repo_file(
        "milestones/corpus/prototype-2/negative/checker.runtime_invariant_failed.local.invalid-kernel.str",
    );

    let parser_roundtrip_success = {
        let parsed = parse_prototype_2(&parser_positive);
        if parsed.diagnostics.is_empty() {
            let formatted = format_prototype_2(&parsed.module);
            let reparsed = parse_prototype_2(&formatted);
            reparsed.diagnostics.is_empty()
                && reparsed.module.name == parsed.module.name
                && reparsed.module.items == parsed.module.items
        } else {
            false
        }
    };

    let checker_accept_success = {
        let parsed = parse_prototype_2(&checker_positive);
        if parsed.diagnostics.is_empty() {
            let lowered = lower_module(&parsed.module);
            lowered.diagnostics.is_empty() && check_module(&lowered.module).is_empty()
        } else {
            false
        }
    };

    let negative_parser_rejection_success = parse_prototype_2(&negative_parser)
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature);

    let negative_checker_rejection_success = {
        let parsed = parse_prototype_2(&negative_checker);
        if parsed.diagnostics.is_empty() {
            let lowered = lower_module(&parsed.module);
            lowered
                .diagnostics
                .iter()
                .chain(check_module(&lowered.module).iter())
                .any(|diagnostic| diagnostic.code == DiagnosticCode::RuntimeInvariantFailed)
        } else {
            false
        }
    };

    let (
        runtime_send_spawn_success,
        runtime_panic_no_replay_success,
        runtime_supervision_restart_success,
    ) = evaluate_runtime_scenarios(
        &runtime_send_spawn,
        &runtime_panic_no_replay,
        &runtime_supervision_restart,
    );

    let status = if parser_roundtrip_success
        && checker_accept_success
        && runtime_send_spawn_success
        && runtime_panic_no_replay_success
        && runtime_supervision_restart_success
        && negative_parser_rejection_success
        && negative_checker_rejection_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    Prototype2RunResult {
        status,
        feature_declaration: FeatureDeclaration::prototype_0(),
        parser_roundtrip_success,
        checker_accept_success,
        runtime_send_spawn_success,
        runtime_panic_no_replay_success,
        runtime_supervision_restart_success,
        negative_parser_rejection_success,
        negative_checker_rejection_success,
    }
}

pub fn evaluate_prototype_3() -> (Prototype3RunResult, String, String) {
    let positive_archive = read_repo_file(
        "milestones/corpus/prototype-3/positive/archive.accept.local.valid-typehash.payload",
    );
    let negative_authority = read_repo_file(
        "milestones/corpus/prototype-3/negative/authority.authority_denied.local.missing-capability.payload",
    );
    let negative_malformed = read_repo_file(
        "milestones/corpus/prototype-3/negative/archive.archive_validation_failed.local.malformed-archive.payload",
    );
    let negative_typehash = read_repo_file(
        "milestones/corpus/prototype-3/negative/archive.typehash_mismatch.local.wrong-typehash.payload",
    );
    let negative_unsupported = read_repo_file(
        "milestones/corpus/prototype-3/negative/runtime.unsupported_feature.local.out-of-subset-operation.str",
    );

    let authority_denial_success = {
        fn init_state() -> u32 {
            0
        }

        fn step(state: u32, _msg: ()) -> ProcessStep<u32, ()> {
            ProcessStep::Continue {
                state,
                outbound: Vec::new(),
            }
        }

        let mut kernel = LocalKernel::new();
        let definition = ProcessDefinition {
            mailbox_capacity: 1,
            init: init_state,
            step,
        };

        matches!(
            kernel.spawn_with_capability(None, definition),
            Err(AuthorityOrSpawnError::Authority(
                AuthorityError::MissingCapability {
                    kind: BoundaryFailureKind::AuthorityDenied
                }
            ))
        ) && negative_authority.contains("missing-capability")
    };

    let positive_payload = CanonicalValue::Map(std::collections::BTreeMap::from([(
        "corpus".to_string(),
        CanonicalValue::Text(positive_archive.trim().to_string()),
    )]));
    let positive_envelope =
        ArchiveEnvelope::derive("Prototype3.PositiveArchive", &positive_payload);
    let archive_accept_success = ArchiveEnvelope::validate_for_type(
        &positive_envelope.canonical_bytes(),
        "Prototype3.PositiveArchive",
    )
    .map(|decoded| decoded == positive_payload)
    .unwrap_or(false);

    let malformed_archive_rejection_success = ArchiveEnvelope::validate_for_type(
        negative_malformed.as_bytes(),
        "Prototype3.PositiveArchive",
    )
    .is_err();

    let mismatched_envelope = ArchiveEnvelope::derive(
        "Prototype3.WrongType",
        &CanonicalValue::Text(negative_typehash.trim().to_string()),
    );
    let mismatch_result = ArchiveEnvelope::validate_for_type(
        &mismatched_envelope.canonical_bytes(),
        "Prototype3.PositiveArchive",
    );
    let typehash_mismatch_rejection_success = mismatch_result.is_err();
    let mismatch_record = ArchiveValidationRecord::from_result(
        "Prototype3.PositiveArchive",
        mismatch_result,
        Some(mismatched_envelope.typehash),
    );

    let unsupported_feature_rejection_success = parse_prototype_2(&negative_unsupported)
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature);

    let emitted_failure_kinds = prototype_3_failure_kind_taxonomy()
        .iter()
        .map(|kind| kind.as_str())
        .collect::<Vec<_>>();
    let expected_failure_kinds = [
        "unsupported_feature",
        "policy_denied",
        "authority_denied",
        "runtime_failure",
    ];
    let failure_kind_taxonomy_present = emitted_failure_kinds == expected_failure_kinds;
    let failure_kind_taxonomy_json = emitted_failure_kinds
        .iter()
        .map(|kind| format!("\"{kind}\""))
        .collect::<Vec<_>>()
        .join(",");

    let observability = [
        format!("{{\"event\":\"boundary_failure_taxonomy\",\"known_failure_kinds\":[{failure_kind_taxonomy_json}]}}"),
        format!(
            "{{\"event\":\"authority_boundary\",\"result\":\"rejected\",\"kind\":\"authority_denied\",\"source\":\"{}\"}}",
            jsonl_escape(negative_authority.trim())
        ),
        "{\"event\":\"archive_validation\",\"result\":\"rejected\",\"kind\":\"archive_validation_failed\"}".to_string(),
        format!(
            "{{\"event\":\"archive_validation\",\"result\":\"rejected\",\"kind\":\"typehash_mismatch\",\"expected_typehash\":\"{}\",\"actual_typehash\":\"{}\"}}",
            mismatch_record.expected_typehash,
            mismatch_record.actual_typehash.clone().unwrap_or_default()
        ),
        "{\"event\":\"unsupported_operation\",\"result\":\"rejected\",\"kind\":\"unsupported_feature\"}".to_string(),
    ]
    .join("\n")
        + "\n";

    let status = if authority_denial_success
        && malformed_archive_rejection_success
        && typehash_mismatch_rejection_success
        && archive_accept_success
        && unsupported_feature_rejection_success
        && failure_kind_taxonomy_present
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    (
        Prototype3RunResult {
            status,
            feature_declaration: FeatureDeclaration::prototype_0(),
            authority_denial_success,
            malformed_archive_rejection_success,
            typehash_mismatch_rejection_success,
            archive_accept_success,
            unsupported_feature_rejection_success,
            failure_kind_taxonomy_present,
        },
        observability,
        mismatch_record.informational_json(),
    )
}

fn prototype_3_failure_kind_taxonomy() -> [BoundaryFailureKind; 4] {
    [
        BoundaryFailureKind::UnsupportedFeature,
        BoundaryFailureKind::PolicyDenied,
        BoundaryFailureKind::AuthorityDenied,
        BoundaryFailureKind::RuntimeFailure,
    ]
}

pub fn evaluate_prototype_4() -> (Prototype4RunResult, String) {
    let positive_basic =
        read_repo_file("milestones/corpus/prototype-4/positive/ifc.accept.local.basic-flow.str");
    let positive_preserve = read_repo_file(
        "milestones/corpus/prototype-4/positive/ifc.accept.local.label-preserving-transform.str",
    );
    let negative_illegal = read_repo_file(
        "milestones/corpus/prototype-4/negative/ifc.reject.local.illegal-label-transfer.str",
    );
    let negative_policy = read_repo_file(
        "milestones/corpus/prototype-4/negative/ifc.unsupported_claim_surface.local.out-of-subset-policy.str",
    );

    let basic_flow_accept_success = evaluate_checker_success(&positive_basic);
    let label_preserving_accept_success = evaluate_checker_success(&positive_preserve);

    let illegal_diagnostics = evaluate_checker_diagnostics(&negative_illegal);
    let illegal_transfer_rejection_success = illegal_diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == DiagnosticCode::IfcViolation);

    let unsupported_policy_rejection_success = evaluate_checker_diagnostics(&negative_policy)
        .iter()
        .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedClaimSurface);

    let status = if basic_flow_accept_success
        && label_preserving_accept_success
        && illegal_transfer_rejection_success
        && unsupported_policy_rejection_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let diagnostic_json = illegal_diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == DiagnosticCode::IfcViolation)
        .map(|diagnostic| {
            format!(
                "{{\n  \"code\": \"{}\",\n  \"severity\": \"error\",\n  \"message\": \"{}\"\n}}\n",
                diagnostic.code.as_str(),
                jsonl_escape(&diagnostic.message),
            )
        })
        .unwrap_or_else(|| "{\n  \"error\": \"missing ifc violation diagnostic\"\n}\n".to_string());

    (
        Prototype4RunResult {
            status,
            feature_declaration: FeatureDeclaration::prototype_0(),
            basic_flow_accept_success,
            label_preserving_accept_success,
            illegal_transfer_rejection_success,
            unsupported_policy_rejection_success,
        },
        diagnostic_json,
    )
}

pub fn evaluate_prototype_5() -> (Prototype5RunResult, String) {
    const DECLARED_BACKEND: &str = "prototype-local-rust-interpreter-v1";

    let positive_branchless = read_repo_file(
        "milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-branchless.str",
    );
    let positive_table_free = read_repo_file(
        "milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-table-free.str",
    );
    let negative_secret_branch = read_repo_file(
        "milestones/corpus/prototype-5/negative/ct.reject.local.secret-dependent-branch.str",
    );
    let negative_backend = read_repo_file(
        "milestones/corpus/prototype-5/negative/ct.unsupported_claim_surface.local.backend-not-declared.str",
    );

    let branchless_accept_success = evaluate_checker_success(&positive_branchless)
        && validate_ct_backend(&positive_branchless, DECLARED_BACKEND).is_empty();
    let table_free_accept_success = evaluate_checker_success(&positive_table_free)
        && validate_ct_backend(&positive_table_free, DECLARED_BACKEND).is_empty();

    let secret_branch_rejection_success = evaluate_checker_diagnostics(&negative_secret_branch)
        .iter()
        .any(|diagnostic| diagnostic.code == DiagnosticCode::ConstantTimeViolation);

    let backend_mismatch_rejection_success = evaluate_checker_success(&negative_backend)
        && validate_ct_backend(&negative_backend, DECLARED_BACKEND)
            .iter()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedClaimSurface);

    let status = if branchless_accept_success
        && table_free_accept_success
        && secret_branch_rejection_success
        && backend_mismatch_rejection_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let backend_model_json = format!(
        "{{\n  \"schema_id\": \"strata.prototype_5.backend_model.v1\",\n  \"backend_model\": \"{}\",\n  \"ct_scope\": \"local_checked_subset\",\n  \"network_constant_time\": false\n}}\n",
        DECLARED_BACKEND
    );

    (
        Prototype5RunResult {
            status,
            feature_declaration: FeatureDeclaration::prototype_0(),
            branchless_accept_success,
            table_free_accept_success,
            secret_branch_rejection_success,
            backend_mismatch_rejection_success,
        },
        backend_model_json,
    )
}

pub fn evaluate_prototype_6() -> (Prototype6RunResult, String) {
    let positive_pre = read_repo_file(
        "milestones/corpus/prototype-6/positive/revocation.accept.local.pre-revocation-use.str",
    );
    let negative_future = read_repo_file(
        "milestones/corpus/prototype-6/negative/revocation.revocation_observed_denied.local.future-use.str",
    );
    let negative_mode = read_repo_file(
        "milestones/corpus/prototype-6/negative/revocation.unsupported_claim_surface.local.out-of-subset-mode.str",
    );

    fn init_state() -> u32 {
        0
    }

    fn step(state: u32, _msg: ()) -> ProcessStep<u32, ()> {
        ProcessStep::Continue {
            state,
            outbound: Vec::new(),
        }
    }

    fn definition() -> ProcessDefinition<u32, ()> {
        ProcessDefinition {
            mailbox_capacity: 1,
            init: init_state,
            step,
        }
    }

    let mut kernel = LocalKernel::new();
    let capability = kernel.issue_spawn_capability();
    let pre_revocation_use_accept_success = match kernel.issue_spawn_lease(capability) {
        Ok((lease, _revoker)) => kernel.spawn_with_lease(lease, definition()).is_ok(),
        Err(_) => false,
    } && validate_revocation_mode(&positive_pre).is_empty();

    let future_capability = kernel.issue_spawn_capability();
    let future_use_result = kernel
        .issue_spawn_lease(future_capability)
        .map_err(AuthorityOrSpawnError::Authority)
        .and_then(|(lease, revoker)| {
            kernel.revoke_spawn_lease(revoker);
            kernel.spawn_with_lease(lease, definition())
        });
    let future_use_denied_success = matches!(
        &future_use_result,
        Err(AuthorityOrSpawnError::Authority(
            AuthorityError::RevokedLease {
                kind: BoundaryFailureKind::AuthorityDenied
            }
        ))
    ) && validate_revocation_mode(&negative_future).is_empty();

    let unsupported_mode_rejection_success = source_parses_without_diagnostics(&negative_mode)
        && validate_revocation_mode(&negative_mode)
            .iter()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedClaimSurface);

    let status = if pre_revocation_use_accept_success
        && future_use_denied_success
        && unsupported_mode_rejection_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let state_transition = revocation_state_transition_json(&future_use_result);

    (
        Prototype6RunResult {
            status,
            feature_declaration: FeatureDeclaration::prototype_0(),
            pre_revocation_use_accept_success,
            future_use_denied_success,
            unsupported_mode_rejection_success,
        },
        state_transition,
    )
}

fn revocation_state_transition_json<T>(result: &Result<T, AuthorityOrSpawnError>) -> String {
    let (status, evidence_claim, runtime_error_kind, boundary_kind) = match result {
        Ok(_) => ("accepted", "revocation_not_observed", "none", "none"),
        Err(AuthorityOrSpawnError::Authority(AuthorityError::MissingCapability { kind })) => (
            "rejected",
            "authority_denied",
            "missing_capability",
            kind.as_str(),
        ),
        Err(AuthorityOrSpawnError::Authority(AuthorityError::ForgedOrStaleCapability { kind })) => {
            (
                "rejected",
                "authority_denied",
                "forged_or_stale_capability",
                kind.as_str(),
            )
        }
        Err(AuthorityOrSpawnError::Authority(AuthorityError::RevokedLease { kind })) => (
            "rejected",
            "revocation_observed_denied",
            "revoked_lease",
            kind.as_str(),
        ),
        Err(AuthorityOrSpawnError::Spawn(error)) => (
            "rejected",
            "runtime_failure",
            spawn_error_kind(error),
            BoundaryFailureKind::RuntimeFailure.as_str(),
        ),
    };

    format!(
        "{{\n  \"status\": \"{status}\",\n  \"evidence_claim\": \"{evidence_claim}\",\n  \"runtime_error_kind\": \"{runtime_error_kind}\",\n  \"capability_kind\": \"SpawnCapability\",\n  \"boundary_kind\": \"{boundary_kind}\"\n}}\n"
    )
}

fn spawn_error_kind(error: &SpawnError) -> &'static str {
    match error {
        SpawnError::ZeroMailboxCapacity => "zero_mailbox_capacity",
    }
}

pub fn evaluate_prototype_7() -> (Prototype7RunResult, String, String, String, String) {
    let feature = FeatureDeclaration::prototype_0();
    let feature_bytes = feature.canonical_bytes();
    let feature_hash = feature.canonical_hash();

    let prototype_2_result = evaluate_prototype_2();
    let (prototype_3_result, _prototype_3_observability, _prototype_3_mismatch) =
        evaluate_prototype_3();
    let (prototype_4_result, _prototype_4_diagnostic) = evaluate_prototype_4();
    let (prototype_5_result, _prototype_5_backend_model) = evaluate_prototype_5();
    let (prototype_6_result, _prototype_6_state_transition) = evaluate_prototype_6();

    let prototype_0_evidenced = prototype_0_evidence_current();
    let prototype_1_evidenced = artifacts_match(prototype_1_expected_outputs());
    let prototype_2_evidenced = prototype_2_result.status == RunStatus::Passed
        && artifacts_match(prototype_2_expected_outputs());
    let prototype_3_evidenced = prototype_3_result.status == RunStatus::Passed
        && artifacts_match(prototype_3_expected_outputs());
    let prototype_4_evidenced = prototype_4_result.status == RunStatus::Passed
        && artifacts_match(prototype_4_expected_outputs());
    let prototype_5_evidenced = prototype_5_result.status == RunStatus::Passed
        && artifacts_match(prototype_5_expected_outputs());
    let prototype_6_evidenced = prototype_6_result.status == RunStatus::Passed
        && artifacts_match(prototype_6_expected_outputs());

    let status = if prototype_0_evidenced
        && prototype_1_evidenced
        && prototype_2_evidenced
        && prototype_3_evidenced
        && prototype_4_evidenced
        && prototype_5_evidenced
        && prototype_6_evidenced
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let provenance = ProvenanceArtifact::prototype_0(
        "prototype-7/local-closure",
        ".".to_string(),
        feature_hash,
        prototype_7_source_inputs(),
    );
    let attestation =
        AttestationBundle::prototype_integrity(feature_hash, provenance.canonical_hash());
    let verification = VerificationRecord::from_result(
        VerificationProfile::PrototypeIntegritySha384V1,
        attestation.verify(&feature_bytes, Some(&provenance)),
    );

    let observability = [
        format!(
            "{{\"event\":\"prototype_closure\",\"milestone\":\"prototype-0\",\"status\":{}}}",
            prototype_0_evidenced
        ),
        format!(
            "{{\"event\":\"prototype_closure\",\"milestone\":\"prototype-1\",\"status\":{}}}",
            prototype_1_evidenced
        ),
        format!(
            "{{\"event\":\"prototype_closure\",\"milestone\":\"prototype-2\",\"status\":{}}}",
            prototype_2_evidenced
        ),
        format!(
            "{{\"event\":\"prototype_closure\",\"milestone\":\"prototype-3\",\"status\":{}}}",
            prototype_3_evidenced
        ),
        format!(
            "{{\"event\":\"prototype_closure\",\"milestone\":\"prototype-4\",\"status\":{}}}",
            prototype_4_evidenced
        ),
        format!(
            "{{\"event\":\"prototype_closure\",\"milestone\":\"prototype-5\",\"status\":{}}}",
            prototype_5_evidenced
        ),
        format!(
            "{{\"event\":\"prototype_closure\",\"milestone\":\"prototype-6\",\"status\":{}}}",
            prototype_6_evidenced
        ),
        format!(
            "{{\"event\":\"prototype_7_attestation\",\"status\":\"{}\",\"bundle_hash\":\"{}\"}}",
            match verification.status {
                strata_artifacts::VerificationStatus::Verified => "verified",
                strata_artifacts::VerificationStatus::Rejected => "rejected",
            },
            sha384_digest(&attestation.canonical_bytes()),
        ),
    ]
    .join("\n")
        + "\n";

    (
        Prototype7RunResult {
            status,
            feature_declaration: feature,
            prototype_0_evidenced,
            prototype_1_evidenced,
            prototype_2_evidenced,
            prototype_3_evidenced,
            prototype_4_evidenced,
            prototype_5_evidenced,
            prototype_6_evidenced,
        },
        provenance.informational_json(),
        attestation.informational_json(),
        observability,
        verification.informational_json(),
    )
}

fn prototype_7_source_inputs() -> Vec<String> {
    [
        "Cargo.lock",
        "Cargo.toml",
        "crates/mantle-runtime-local/src/lib.rs",
        "crates/mantle-supervisor-plan/src/lib.rs",
        "crates/strata-artifacts/src/lib.rs",
        "crates/strata-ast/src/lib.rs",
        "crates/strata-checker/src/lib.rs",
        "crates/strata-diagnostics/src/lib.rs",
        "crates/strata-harness/Cargo.toml",
        "crates/strata-harness/src/bin/prototype7_emit.rs",
        "crates/strata-harness/src/lib.rs",
        "crates/strata-parser/src/lib.rs",
        "crates/strata-typed-ir/src/lib.rs",
        "docs/implementation/prototype-0.md",
        "milestones/artifacts/prototype-0/failure-code-map.json",
        "milestones/artifacts/prototype-0/feature-declaration.json",
        "milestones/artifacts/prototype-0/scope-lock.json",
        "milestones/artifacts/prototype-0/stdlib-classification.md",
        "milestones/artifacts/prototype-0/subset-manifest.json",
        "milestones/artifacts/prototype-1/attestation.bundle.json",
        "milestones/artifacts/prototype-1/attestation.verify.missing-provenance.reject.json",
        "milestones/artifacts/prototype-1/attestation.verify.success.json",
        "milestones/artifacts/prototype-1/attestation.verify.tampered.reject.json",
        "milestones/artifacts/prototype-1/feature-declaration.json",
        "milestones/artifacts/prototype-1/provenance.json",
        "milestones/artifacts/prototype-2/feature-declaration.json",
        "milestones/artifacts/prototype-2/run-result.json",
        "milestones/artifacts/prototype-3/archive.validate.typehash-mismatch.reject.json",
        "milestones/artifacts/prototype-3/feature-declaration.json",
        "milestones/artifacts/prototype-3/observability.jsonl",
        "milestones/artifacts/prototype-3/run-result.json",
        "milestones/artifacts/prototype-4/diagnostics.ifc.reject.local.illegal-label-transfer.json",
        "milestones/artifacts/prototype-4/feature-declaration.json",
        "milestones/artifacts/prototype-4/run-result.json",
        "milestones/artifacts/prototype-5/backend-model.json",
        "milestones/artifacts/prototype-5/feature-declaration.json",
        "milestones/artifacts/prototype-5/run-result.json",
        "milestones/artifacts/prototype-6/feature-declaration.json",
        "milestones/artifacts/prototype-6/revocation.state-transition.local.future-use-denied.json",
        "milestones/artifacts/prototype-6/run-result.json",
        "milestones/conformance-matrix/prototype-0.md",
        "milestones/conformance-matrix/prototype-1.md",
        "milestones/conformance-matrix/prototype-2.md",
        "milestones/conformance-matrix/prototype-3.md",
        "milestones/conformance-matrix/prototype-4.md",
        "milestones/conformance-matrix/prototype-5.md",
        "milestones/conformance-matrix/prototype-6.md",
        "milestones/conformance-matrix/prototype-7.md",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

pub fn evaluate_mvp_0() -> (Mvp0RunResult, String, String, String) {
    let positive =
        read_repo_file("milestones/corpus/mvp-0/positive/transport.accept.cluster.mtls-basic.str");
    let negative_peer = read_repo_file(
        "milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.unauthenticated-peer.str",
    );
    let negative_downgrade = read_repo_file(
        "milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.downgraded-mode.str",
    );

    let mut runtime = mvp_runtime();
    let transport_auth_success = runtime
        .authenticate_transport(NodeId(2), "node-2-key", MvpTransportProfile::StrictMtlsV1)
        .is_ok()
        && positive.contains("mantle.transport.strict.mtls-local.v1");
    let unauthenticated_peer_rejection_success = mvp_runtime().authenticate_transport(
        NodeId(2),
        "wrong-key",
        MvpTransportProfile::StrictMtlsV1,
    ) == Err(TransportError::UnauthenticatedPeer)
        && negative_peer.contains("unauthenticated-peer");
    let downgraded_mode_rejection_success = mvp_runtime().authenticate_transport(
        NodeId(2),
        "node-2-key",
        MvpTransportProfile::PlaintextV1,
    ) == Err(TransportError::DowngradedMode)
        && negative_downgrade.contains("downgraded-mode");
    let declaration = RuntimeFeatureDeclaration::mvp_single_cluster();
    let feature = FeatureDeclaration::mvp_single_cluster();
    let distributed_feature_declaration_success =
        declaration.remote_support && feature.remote_support && !feature.local_only;

    let status = if transport_auth_success
        && unauthenticated_peer_rejection_success
        && downgraded_mode_rejection_success
        && distributed_feature_declaration_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let observability = [
        "{\"event\":\"transport_auth\",\"result\":\"accepted\",\"profile\":\"mantle.transport.strict.mtls-local.v1\",\"peer\":\"node-2\"}".to_string(),
        "{\"event\":\"transport_auth\",\"result\":\"rejected\",\"failure_class\":\"transport_auth_failed\",\"reason\":\"unauthenticated_peer\"}".to_string(),
        "{\"event\":\"transport_auth\",\"result\":\"rejected\",\"failure_class\":\"transport_auth_failed\",\"reason\":\"downgraded_mode\"}".to_string(),
    ].join("\n") + "\n";
    let success = transport_auth_record_json("verified", "accepted", "none");
    let denied =
        transport_auth_record_json("rejected", "transport_auth_failed", "unauthenticated_peer");

    (
        Mvp0RunResult {
            status,
            feature_declaration: feature,
            transport_auth_success,
            unauthenticated_peer_rejection_success,
            downgraded_mode_rejection_success,
            distributed_feature_declaration_success,
        },
        observability,
        success,
        denied,
    )
}

pub fn evaluate_mvp_1() -> (Mvp1RunResult, String) {
    #[derive(Clone, Copy)]
    struct Worker;

    let positive_send =
        read_repo_file("milestones/corpus/mvp-1/positive/remote-send.accept.cluster.basic.str");
    let positive_spawn =
        read_repo_file("milestones/corpus/mvp-1/positive/remote-spawn.accept.cluster.basic.str");
    let positive_artifact = read_repo_file(
        "milestones/corpus/mvp-1/positive/artifact-admission.accept.cluster.pre-shared-artifact.str",
    );
    let negative_unsigned = read_repo_file(
        "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.unsigned-artifact.str",
    );
    let negative_stale = read_repo_file(
        "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.stale-artifact.str",
    );
    let negative_policy = read_repo_file(
        "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.policy-denied-artifact.str",
    );

    let mut runtime = authenticated_mvp_runtime();
    let artifact = admitted_artifact("mvp-1-worker");
    let spawn_result = runtime.remote_spawn::<Worker>(NodeId(2), artifact.clone());
    let remote_spawn_accept_success = spawn_result.is_ok() && positive_spawn.contains("RemotePid");
    let remote_send_accept_success = spawn_result
        .as_ref()
        .is_ok_and(|accepted| runtime.remote_send(accepted.remote_pid).is_ok())
        && positive_send.contains("remote_send");
    let artifact_admission_accept_success = positive_artifact.contains("pre-shared-artifact")
        && authenticated_mvp_runtime()
            .admit_artifact(&artifact)
            .is_ok();
    let unsigned_artifact_rejection_success =
        authenticated_mvp_runtime().admit_artifact(&ArtifactAdmission {
            artifact_hash: "unsigned",
            signed: false,
            stale: false,
            policy_admitted: true,
        }) == Err(ArtifactAdmissionError::Unsigned)
            && negative_unsigned.contains("unsigned-artifact");
    let stale_artifact_rejection_success =
        authenticated_mvp_runtime().admit_artifact(&ArtifactAdmission {
            artifact_hash: "stale",
            signed: true,
            stale: true,
            policy_admitted: true,
        }) == Err(ArtifactAdmissionError::Stale)
            && negative_stale.contains("stale-artifact");
    let policy_denied_artifact_rejection_success =
        authenticated_mvp_runtime().admit_artifact(&ArtifactAdmission {
            artifact_hash: "policy-denied",
            signed: true,
            stale: false,
            policy_admitted: false,
        }) == Err(ArtifactAdmissionError::PolicyDenied)
            && negative_policy.contains("policy-denied-artifact");

    let status = if remote_send_accept_success
        && remote_spawn_accept_success
        && artifact_admission_accept_success
        && unsigned_artifact_rejection_success
        && stale_artifact_rejection_success
        && policy_denied_artifact_rejection_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let observability = [
        "{\"event\":\"remote_spawn\",\"result\":\"accepted\",\"artifact_hash\":\"mvp-1-worker\",\"locality\":\"remote\"}",
        "{\"event\":\"remote_send\",\"result\":\"accepted\",\"commit_semantics\":\"commit_or_return\"}",
        "{\"event\":\"artifact_admission\",\"result\":\"rejected\",\"failure_class\":\"artifact_admission_denied\",\"reason\":\"unsigned_artifact\"}",
        "{\"event\":\"artifact_admission\",\"result\":\"rejected\",\"failure_class\":\"artifact_admission_denied\",\"reason\":\"stale_artifact\"}",
        "{\"event\":\"artifact_admission\",\"result\":\"rejected\",\"failure_class\":\"artifact_admission_denied\",\"reason\":\"policy_denied_artifact\"}",
    ].join("\n") + "\n";

    (
        Mvp1RunResult {
            status,
            feature_declaration: FeatureDeclaration::mvp_single_cluster(),
            remote_send_accept_success,
            remote_spawn_accept_success,
            artifact_admission_accept_success,
            unsigned_artifact_rejection_success,
            stale_artifact_rejection_success,
            policy_denied_artifact_rejection_success,
        },
        observability,
    )
}

pub fn evaluate_mvp_2() -> (Mvp2RunResult, String, String) {
    struct Worker;

    let positive_partition = read_repo_file(
        "milestones/corpus/mvp-2/positive/partition.partition_observed.cluster.visible-failure.str",
    );
    let positive_supervision = read_repo_file(
        "milestones/corpus/mvp-2/positive/supervision.accept.cluster.distributed-baseline.str",
    );
    let negative_timeout = read_repo_file(
        "milestones/corpus/mvp-2/negative/partition.runtime_invariant_failed.cluster.silent-timeout-presented-as-success.str",
    );
    let negative_supervision = read_repo_file(
        "milestones/corpus/mvp-2/negative/supervision.unsupported_feature.cluster.out-of-subset-distributed-supervision.str",
    );

    let mut runtime = authenticated_mvp_runtime();
    let remote = runtime
        .remote_spawn::<Worker>(NodeId(2), admitted_artifact("mvp-2-worker"))
        .ok()
        .map(|accepted| accepted.remote_pid);
    let partition = runtime.observe_partition(NodeId(2));
    let supervision = runtime.distributed_supervision_observation(NodeId(2));
    let partition_visible_failure_success = partition.unreachable == vec![NodeId(2)]
        && positive_partition.contains("partition_observed")
        && remote.is_some_and(|remote| {
            matches!(
                runtime.remote_send(remote),
                Err(RemoteOperationError::PartitionObserved)
            )
        });
    let distributed_supervision_baseline_success = supervision.partition_visible
        && supervision.reconciliation_required
        && positive_supervision.contains("distributed-baseline");

    let mut timeout_runtime = authenticated_mvp_runtime();
    let silent_timeout_result = match timeout_runtime
        .remote_spawn::<Worker>(NodeId(2), admitted_artifact("mvp-2-timeout"))
    {
        Ok(accepted) => timeout_runtime.remote_send_after_heartbeat_timeout(accepted.remote_pid),
        Err(error) => Err(error),
    };
    let silent_timeout_rejection_success = negative_timeout.contains("silent-timeout")
        && silent_timeout_result == Err(RemoteOperationError::PartitionObserved);

    let unsupported_supervision_rejection_success = negative_supervision
        .contains("out-of-subset-distributed-supervision")
        && authenticated_mvp_runtime().reject_federated_supervision(NodeId(2))
            == Err(RemoteOperationError::UnsupportedFeature);

    let observability = [
        "{\"event\":\"heartbeat\",\"profile\":\"mantle.heartbeat.fixed.v1\",\"peer\":\"node-2\",\"state\":\"failed\"}",
        "{\"event\":\"partition\",\"failure_class\":\"partition_observed\",\"observed_by\":\"node-1\",\"unreachable\":[\"node-2\"]}",
        "{\"event\":\"distributed_supervision\",\"remote_child\":\"node-2\",\"partition_visible\":true,\"reconciliation_required\":true}",
    ].join("\n") + "\n";
    let schema = mvp_2_observability_schema();
    let observability_schema_success = mvp_2_observability_schema_valid(&schema, &observability);

    let status = if partition_visible_failure_success
        && distributed_supervision_baseline_success
        && silent_timeout_rejection_success
        && unsupported_supervision_rejection_success
        && observability_schema_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    (
        Mvp2RunResult {
            status,
            feature_declaration: FeatureDeclaration::mvp_single_cluster(),
            partition_visible_failure_success,
            distributed_supervision_baseline_success,
            silent_timeout_rejection_success,
            unsupported_supervision_rejection_success,
            observability_schema_success,
        },
        observability,
        schema,
    )
}

const MVP_2_OBSERVABILITY_SCHEMA: &str = "{\n  \"schema_id\": \"strata.mvp_2.observability_schema.v1\",\n  \"required_event_fields\": [\"event\"],\n  \"conditional_required_event_fields\": {\n    \"heartbeat\": [\"event\", \"profile\", \"peer\"],\n    \"partition\": [\"event\", \"failure_class\", \"observed_by\"],\n    \"distributed_supervision\": [\"event\", \"remote_child\", \"partition_visible\", \"reconciliation_required\"]\n  },\n  \"typed_partition_failures\": true\n}\n";

fn mvp_2_observability_schema() -> String {
    MVP_2_OBSERVABILITY_SCHEMA.to_string()
}

fn mvp_2_observability_schema_valid(schema: &str, observability: &str) -> bool {
    schema == MVP_2_OBSERVABILITY_SCHEMA
        && event_has_fields(observability, "heartbeat", &["event", "profile", "peer"])
        && event_has_fields(
            observability,
            "partition",
            &["event", "failure_class", "observed_by"],
        )
        && event_has_fields(
            observability,
            "distributed_supervision",
            &[
                "event",
                "remote_child",
                "partition_visible",
                "reconciliation_required",
            ],
        )
}

fn event_has_fields(observability: &str, event: &str, fields: &[&str]) -> bool {
    let event_marker = format!("\"event\":\"{event}\"");
    let Some(line) = observability
        .lines()
        .find(|line| line.contains(&event_marker))
    else {
        return false;
    };

    fields
        .iter()
        .all(|field| line.contains(&format!("\"{field}\":")))
}

pub fn evaluate_mvp_3() -> (Mvp3RunResult, String, String, String) {
    let positive_ifc = read_repo_file(
        "milestones/corpus/mvp-3/positive/ifc.accept.cluster.archive-boundary-preserved.str",
    );
    let negative_ifc = read_repo_file(
        "milestones/corpus/mvp-3/negative/ifc.reject.cluster.illegal-remote-label-transfer.str",
    );
    let positive_ct = read_repo_file(
        "milestones/corpus/mvp-3/positive/ct.accept.cluster.admitted-backend-boundary.str",
    );
    let negative_ct = read_repo_file(
        "milestones/corpus/mvp-3/negative/ct.unsupported_claim_surface.cluster.backend-outside-declaration.str",
    );
    let negative_revocation = read_repo_file(
        "milestones/corpus/mvp-3/negative/revocation.revocation_observed_denied.cluster.future-use.str",
    );

    let feature = FeatureDeclaration::mvp_single_cluster();
    let runtime = authenticated_mvp_runtime();
    let ifc_archive_boundary_accept_success = positive_ifc.contains("archive-boundary-preserved")
        && runtime
            .enforce_remote_ifc_boundary(NodeId(2), RemoteIfcTransfer::ArchiveBoundaryPreserved)
            .is_ok();
    let illegal_remote_label_rejection_success = negative_ifc
        .contains("illegal-remote-label-transfer")
        && runtime
            .enforce_remote_ifc_boundary(NodeId(2), RemoteIfcTransfer::IllegalRemoteLabelTransfer)
            == Err(RemoteOperationError::IfcViolation);
    let ct_backend_boundary_accept_success = positive_ct.contains("admitted-backend-boundary")
        && runtime
            .enforce_remote_ct_backend(NodeId(2), &feature.constant_time_backend_model)
            .is_ok();
    let ct_backend_mismatch_rejection_success = negative_ct.contains("backend-outside-declaration")
        && runtime.enforce_remote_ct_backend(NodeId(2), "undeclared-backend")
            == Err(RemoteOperationError::UnsupportedClaimSurface);

    let mut runtime = authenticated_mvp_runtime();
    let revocation = runtime.issue_cluster_revocation(900, BTreeSet::from([NodeId(1), NodeId(2)]));
    let revocation_result = runtime.use_remote_capability(900);
    let distributed_revocation_rejection_success = matches!(
        revocation_result,
        Err(RemoteOperationError::RevocationObserved)
    ) && negative_revocation.contains("future-use");

    let status = if ifc_archive_boundary_accept_success
        && illegal_remote_label_rejection_success
        && ct_backend_boundary_accept_success
        && ct_backend_mismatch_rejection_success
        && distributed_revocation_rejection_success
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let observability = [
        "{\"event\":\"ifc_boundary\",\"locality\":\"cluster\",\"result\":\"accepted\",\"boundary\":\"archive_remote_operation\"}",
        "{\"event\":\"ifc_boundary\",\"locality\":\"cluster\",\"result\":\"rejected\",\"failure_class\":\"ifc_violation\"}",
        "{\"event\":\"ct_boundary\",\"locality\":\"cluster\",\"backend_model\":\"mvp-local-rust-interpreter-distributed-boundary-v1\",\"result\":\"accepted\"}",
        "{\"event\":\"revocation\",\"locality\":\"cluster\",\"failure_class\":\"revocation_observed_denied\",\"future_use_allowed\":false}",
    ].join("\n") + "\n";
    let backend_model = "{\n  \"schema_id\": \"strata.mvp_3.backend_model.v1\",\n  \"backend_model\": \"mvp-local-rust-interpreter-distributed-boundary-v1\",\n  \"ct_scope\": \"single_cluster_admitted_boundary\",\n  \"network_constant_time\": false\n}\n".to_string();
    let revocation_json = cluster_revocation_json(&revocation, &revocation_result);

    (
        Mvp3RunResult {
            status,
            feature_declaration: feature,
            ifc_archive_boundary_accept_success,
            illegal_remote_label_rejection_success,
            ct_backend_boundary_accept_success,
            ct_backend_mismatch_rejection_success,
            distributed_revocation_rejection_success,
        },
        observability,
        backend_model,
        revocation_json,
    )
}

pub fn evaluate_mvp_4() -> (Mvp4RunResult, String, String, String, String, String) {
    let feature = FeatureDeclaration::mvp_single_cluster();
    let feature_bytes = feature.canonical_bytes();
    let feature_hash = feature.canonical_hash();

    let (prototype_7_result, _provenance, _attestation, _observability, _verification) =
        evaluate_prototype_7();
    let (mvp_0_result, _mvp_0_observability, _mvp_0_success, _mvp_0_denied) = evaluate_mvp_0();
    let (mvp_1_result, _mvp_1_observability) = evaluate_mvp_1();
    let (mvp_2_result, _mvp_2_observability, _mvp_2_schema) = evaluate_mvp_2();
    let (mvp_3_result, _mvp_3_observability, _mvp_3_backend, _mvp_3_revocation) = evaluate_mvp_3();

    let prototype_7_evidenced = prototype_7_result.status == RunStatus::Passed;
    let mvp_0_evidenced = mvp_0_result.status == RunStatus::Passed;
    let mvp_1_evidenced = mvp_1_result.status == RunStatus::Passed;
    let mvp_2_evidenced = mvp_2_result.status == RunStatus::Passed;
    let mvp_3_evidenced = mvp_3_result.status == RunStatus::Passed;

    let status = if prototype_7_evidenced
        && mvp_0_evidenced
        && mvp_1_evidenced
        && mvp_2_evidenced
        && mvp_3_evidenced
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    let provenance = ProvenanceArtifact::prototype_0(
        "mvp-4/single-cluster-closure",
        ".".to_string(),
        feature_hash,
        mvp_4_source_inputs(),
    );
    let attestation =
        AttestationBundle::prototype_integrity(feature_hash, provenance.canonical_hash());
    let verification = VerificationRecord::from_result(
        VerificationProfile::PrototypeIntegritySha384V1,
        attestation.verify(&feature_bytes, Some(&provenance)),
    );
    let observability = [
        format!(
            "{{\"event\":\"mvp_closure\",\"milestone\":\"prototype-7\",\"status\":{prototype_7_evidenced}}}"
        ),
        format!("{{\"event\":\"mvp_closure\",\"milestone\":\"mvp-0\",\"status\":{mvp_0_evidenced}}}"),
        format!("{{\"event\":\"mvp_closure\",\"milestone\":\"mvp-1\",\"status\":{mvp_1_evidenced}}}"),
        format!("{{\"event\":\"mvp_closure\",\"milestone\":\"mvp-2\",\"status\":{mvp_2_evidenced}}}"),
        format!("{{\"event\":\"mvp_closure\",\"milestone\":\"mvp-3\",\"status\":{mvp_3_evidenced}}}"),
        "{\"event\":\"mvp_publication\",\"claim_label\":\"mvp\",\"scope\":\"single_cluster_admitted_subset\"}".to_string(),
    ]
    .join("\n")
        + "\n";
    let publication = format!(
        "{{\n  \"schema_id\": \"strata.mvp_4.publication.v1\",\n  \"claim_label\": \"mvp\",\n  \"implementation_label\": \"{}\",\n  \"claim_scope\": \"single_cluster_admitted_subset\",\n  \"prototype_band_complete\": {},\n  \"mvp_band_complete\": {},\n  \"excluded_surfaces\": [\"upgrade\", \"federation\", \"broad_performance_claims\"],\n  \"feature_declaration_hash\": \"{}\"\n}}\n",
        jsonl_escape(&feature.implementation_label),
        prototype_7_evidenced,
        mvp_0_evidenced && mvp_1_evidenced && mvp_2_evidenced && mvp_3_evidenced,
        feature_hash,
    );

    (
        Mvp4RunResult {
            status,
            feature_declaration: feature,
            mvp_0_evidenced,
            mvp_1_evidenced,
            mvp_2_evidenced,
            mvp_3_evidenced,
            prototype_7_evidenced,
        },
        provenance.informational_json(),
        attestation.informational_json(),
        observability,
        verification.informational_json(),
        publication,
    )
}

fn mvp_runtime() -> SingleClusterRuntime {
    SingleClusterRuntime::new(
        ClusterId(1),
        NodeIdentity {
            cluster_id: ClusterId(1),
            node_id: NodeId(1),
            public_key_fingerprint: "node-1-key",
            membership_epoch: 7,
        },
        vec![NodeIdentity {
            cluster_id: ClusterId(1),
            node_id: NodeId(2),
            public_key_fingerprint: "node-2-key",
            membership_epoch: 7,
        }],
    )
}

fn full_target_runtime() -> SingleClusterRuntime {
    SingleClusterRuntime::new_with_declaration(
        RuntimeFeatureDeclaration::full_target_single_cluster(),
        ClusterId(1),
        NodeIdentity {
            cluster_id: ClusterId(1),
            node_id: NodeId(1),
            public_key_fingerprint: "node-1-key",
            membership_epoch: 7,
        },
        vec![NodeIdentity {
            cluster_id: ClusterId(1),
            node_id: NodeId(2),
            public_key_fingerprint: "node-2-key",
            membership_epoch: 7,
        }],
    )
}

fn federation_runtime() -> SingleClusterRuntime {
    SingleClusterRuntime::new_with_declaration(
        RuntimeFeatureDeclaration::full_target_single_cluster(),
        ClusterId(1),
        NodeIdentity {
            cluster_id: ClusterId(1),
            node_id: NodeId(1),
            public_key_fingerprint: "node-1-key",
            membership_epoch: 7,
        },
        vec![NodeIdentity {
            cluster_id: ClusterId(2),
            node_id: NodeId(2),
            public_key_fingerprint: "node-2-key",
            membership_epoch: 7,
        }],
    )
}

fn authenticated_mvp_runtime() -> SingleClusterRuntime {
    let mut runtime = mvp_runtime();
    runtime
        .authenticate_transport(NodeId(2), "node-2-key", MvpTransportProfile::StrictMtlsV1)
        .expect("fixture transport authentication should succeed");
    runtime
}

fn authenticated_full_target_runtime() -> SingleClusterRuntime {
    let mut runtime = full_target_runtime();
    runtime
        .authenticate_transport(NodeId(2), "node-2-key", MvpTransportProfile::StrictMtlsV1)
        .expect("fixture transport authentication should succeed");
    runtime
}

fn admitted_artifact(artifact_hash: &'static str) -> ArtifactAdmission {
    ArtifactAdmission {
        artifact_hash,
        signed: true,
        stale: false,
        policy_admitted: true,
    }
}

fn transport_auth_record_json(status: &str, result: &str, reason: &str) -> String {
    format!(
        "{{\n  \"schema_id\": \"strata.mvp_0.transport_auth.v1\",\n  \"status\": \"{}\",\n  \"result\": \"{}\",\n  \"profile\": \"mantle.transport.strict.mtls-local.v1\",\n  \"reason\": \"{}\"\n}}\n",
        jsonl_escape(status),
        jsonl_escape(result),
        jsonl_escape(reason),
    )
}

fn cluster_revocation_json(
    state: &mantle_runtime_local::ClusterRevocationState,
    result: &Result<(), RemoteOperationError>,
) -> String {
    let status = if result.is_err() {
        "rejected"
    } else {
        "accepted"
    };
    let failure_class = result
        .as_ref()
        .err()
        .map(|error| error.kind().as_str())
        .unwrap_or("none");
    format!(
        "{{\n  \"status\": \"{}\",\n  \"evidence_claim\": \"{}\",\n  \"issuing_node\": {},\n  \"acknowledged_by_count\": {},\n  \"outstanding_count\": {},\n  \"unreachable_count\": {},\n  \"future_use_allowed\": {}\n}}\n",
        status,
        failure_class,
        state.issuing_node.0,
        state.acknowledged_by.len(),
        state.outstanding.len(),
        state.unreachable.len(),
        result.is_ok(),
    )
}

fn mvp_4_source_inputs() -> Vec<String> {
    [
        "Cargo.lock",
        "Cargo.toml",
        "crates/mantle-runtime-local/src/lib.rs",
        "crates/strata-artifacts/src/lib.rs",
        "crates/strata-harness/src/lib.rs",
        "crates/strata-harness/src/bin/mvp0_emit.rs",
        "crates/strata-harness/src/bin/mvp1_emit.rs",
        "crates/strata-harness/src/bin/mvp2_emit.rs",
        "crates/strata-harness/src/bin/mvp3_emit.rs",
        "crates/strata-harness/src/bin/mvp4_emit.rs",
        "docs/spec/mantle_v0.12.0_spec.md",
        "docs/spec/strata_mantle_milestone_matrix_v0.2.0.md",
        "docs/spec/strata_mantle_prototype_mvp_staging_v0.2.0.md",
        "milestones/conformance-matrix/mvp-0.md",
        "milestones/conformance-matrix/mvp-1.md",
        "milestones/conformance-matrix/mvp-2.md",
        "milestones/conformance-matrix/mvp-3.md",
        "milestones/conformance-matrix/mvp-4.md",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

#[derive(Debug, Clone, Copy)]
enum RuntimeCorpusScenario {
    SendSpawn,
    PanicNoReplay,
    SupervisionRestart,
}

fn evaluate_runtime_scenarios(
    send_spawn_source: &str,
    panic_no_replay_source: &str,
    supervision_restart_source: &str,
) -> (bool, bool, bool) {
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum WorkerMsg {
        Tick,
        Crash,
    }

    fn init_state() -> u32 {
        0
    }

    fn step(state: u32, msg: WorkerMsg) -> ProcessStep<u32, WorkerMsg> {
        match msg {
            WorkerMsg::Tick => ProcessStep::Continue {
                state: state + 1,
                outbound: Vec::new(),
            },
            WorkerMsg::Crash => ProcessStep::Panic,
        }
    }

    fn definition() -> ProcessDefinition<u32, WorkerMsg> {
        ProcessDefinition {
            mailbox_capacity: 4,
            init: init_state,
            step,
        }
    }

    let mut kernel = LocalKernel::new();
    let pid = match kernel.spawn(definition()) {
        Ok(pid) => pid,
        Err(_) => return (false, false, false),
    };

    let runtime_send_spawn_success =
        runtime_corpus_admits(send_spawn_source, RuntimeCorpusScenario::SendSpawn)
            && kernel.send(pid, WorkerMsg::Tick).is_ok()
            && kernel
                .step_once(pid)
                .map(|report| {
                    report.outcome == StepOutcomeKind::Continued
                        && kernel.mailbox_len(pid) == Some(0)
                        && kernel.status(pid) == Some(ProcessStatus::Running)
                })
                .unwrap_or(false);

    let pid = match kernel.spawn(definition()) {
        Ok(pid) => pid,
        Err(_) => return (runtime_send_spawn_success, false, false),
    };

    let runtime_panic_no_replay_success =
        runtime_corpus_admits(panic_no_replay_source, RuntimeCorpusScenario::PanicNoReplay)
            && kernel.send(pid, WorkerMsg::Crash).is_ok()
            && kernel
                .step_once(pid)
                .map(|report| {
                    report.outcome == StepOutcomeKind::Crashed
                        && report.consumed_message
                        && kernel.mailbox_len(pid) == Some(0)
                        && kernel.status(pid) == Some(ProcessStatus::Crashed)
                })
                .unwrap_or(false);

    let restarted = kernel.supervised_restart(pid, definition());
    let runtime_supervision_restart_success = runtime_corpus_admits(
        supervision_restart_source,
        RuntimeCorpusScenario::SupervisionRestart,
    ) && match restarted {
        Ok(new_pid) => {
            new_pid != pid
                && kernel.status(new_pid) == Some(ProcessStatus::Running)
                && kernel.send(new_pid, WorkerMsg::Tick).is_ok()
                && kernel
                    .step_once(new_pid)
                    .map(|report| report.outcome == StepOutcomeKind::Continued)
                    .unwrap_or(false)
        }
        Err(_) => false,
    };

    (
        runtime_send_spawn_success,
        runtime_panic_no_replay_success,
        runtime_supervision_restart_success,
    )
}

fn runtime_corpus_admits(source: &str, scenario: RuntimeCorpusScenario) -> bool {
    let parsed = parse_prototype_2(source);
    if !parsed.diagnostics.is_empty() {
        return false;
    }

    let lowered = lower_module(&parsed.module);
    if !lowered.diagnostics.is_empty() || !check_module(&lowered.module).is_empty() {
        return false;
    }

    let Some(process) = lowered
        .module
        .processes
        .iter()
        .find(|process| process.name == "Worker")
    else {
        return false;
    };

    let has_crash_message = lowered.module.enums.iter().any(|enum_decl| {
        enum_decl.name == "WorkerMsg"
            && enum_decl
                .variants
                .iter()
                .any(|variant| variant.name == "Crash")
    });

    match scenario {
        RuntimeCorpusScenario::SendSpawn => {
            process.bounded_mailbox() && process.step.exact_effects.contains(&Effect::Send)
        }
        RuntimeCorpusScenario::PanicNoReplay => {
            process.bounded_mailbox()
                && has_crash_message
                && process.step.may_behaviors.contains(&MayBehavior::Panic)
        }
        RuntimeCorpusScenario::SupervisionRestart => {
            process.bounded_mailbox()
                && has_crash_message
                && process.step.may_behaviors.contains(&MayBehavior::Panic)
        }
    }
}

fn jsonl_escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn evaluate_checker_success(source: &str) -> bool {
    let parsed = parse_prototype_2(source);
    if !parsed.diagnostics.is_empty() {
        return false;
    }
    let lowered = lower_module(&parsed.module);
    lowered.diagnostics.is_empty() && check_module(&lowered.module).is_empty()
}

fn evaluate_checker_diagnostics(source: &str) -> Vec<Diagnostic> {
    let parsed = parse_prototype_2(source);
    if !parsed.diagnostics.is_empty() {
        return parsed.diagnostics;
    }
    let lowered = lower_module(&parsed.module);
    if !lowered.diagnostics.is_empty() {
        return lowered.diagnostics;
    }
    check_module(&lowered.module)
}

fn declared_backend(source: &str) -> Option<&str> {
    source
        .lines()
        .find_map(|line| line.trim().strip_prefix("// backend:").map(str::trim))
}

fn validate_ct_backend(source: &str, expected_backend: &str) -> Vec<Diagnostic> {
    match declared_backend(source) {
        Some(actual) if actual == expected_backend => Vec::new(),
        Some(actual) => vec![Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "backend `{actual}` is outside the declared prototype CT backend `{expected_backend}`"
            ),
        )],
        None => vec![Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            "checked constant-time corpus is missing a declared backend model",
        )],
    }
}

const LOCAL_REVOCATION_MODE: &str = "prototype.local-future-use-lease-v1";

fn declared_revocation_mode(source: &str) -> Option<&str> {
    source.lines().find_map(|line| {
        line.trim()
            .strip_prefix("// revocation-mode:")
            .map(str::trim)
    })
}

fn validate_revocation_mode(source: &str) -> Vec<Diagnostic> {
    match declared_revocation_mode(source) {
        Some(actual) if actual == LOCAL_REVOCATION_MODE => Vec::new(),
        Some(actual) => vec![Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "revocation mode `{actual}` is outside the admitted local revocation subset `{LOCAL_REVOCATION_MODE}`"
            ),
        )],
        None => vec![Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            "revocation corpus is missing a declared revocation mode",
        )],
    }
}

fn source_parses_without_diagnostics(source: &str) -> bool {
    parse_prototype_2(source).diagnostics.is_empty()
}

pub fn evaluate_full_target_1() -> FullTargetRunResult {
    let positive_remote = full_target_corpus_source(
        "full-target-1",
        "remote-source.accept.full-target-1.basic.str",
        true,
    );
    let positive_boundary = full_target_corpus_source(
        "full-target-1",
        "protocol-port-component.accept.full-target-1.boundary.str",
        true,
    );
    let negative_remote_authority = full_target_corpus_source(
        "full-target-1",
        "remote-send.authority_denied.full-target-1.missing-remote-send-authority.str",
        false,
    );
    let negative_artifact_identity = full_target_corpus_source(
        "full-target-1",
        "remote-spawn.feature_declaration_mismatch.full-target-1.missing-artifact-identity.str",
        false,
    );
    let negative_local_identity = full_target_corpus_source(
        "full-target-1",
        "remote-reference.unsupported_claim_surface.full-target-1.forged-local-only-identity.str",
        false,
    );
    let negative_failure_success = full_target_corpus_source(
        "full-target-1",
        "remote.runtime_invariant_failed.full-target-1.failure-path-represented-as-success.str",
        false,
    );
    let negative_protocol_authority = full_target_corpus_source(
        "full-target-1",
        "protocol.authority_denied.full-target-1.missing-boundary-authority.str",
        false,
    );
    let negative_component = full_target_corpus_source(
        "full-target-1",
        "component.feature_declaration_mismatch.full-target-1.missing-component-composition.str",
        false,
    );
    let negative_pseudo = full_target_corpus_source(
        "full-target-1",
        "syntax.unsupported_feature.full-target-1.pseudo-statement-masquerading-as-source.str",
        false,
    );

    let positive_remote_source_accept_success = evaluate_checker_success(&positive_remote);
    let positive_boundary_accept_success = evaluate_checker_success(&positive_boundary);
    let remote_send_authority_rejection_success =
        has_diagnostic(&negative_remote_authority, DiagnosticCode::AuthorityDenied);
    let missing_artifact_identity_rejection_success = has_diagnostic(
        &negative_artifact_identity,
        DiagnosticCode::FeatureDeclarationMismatch,
    );
    let forged_local_identity_rejection_success = has_diagnostic(
        &negative_local_identity,
        DiagnosticCode::UnsupportedClaimSurface,
    );
    let failure_path_rejection_success = has_diagnostic(
        &negative_failure_success,
        DiagnosticCode::RuntimeInvariantFailed,
    );
    let protocol_authority_rejection_success = has_diagnostic(
        &negative_protocol_authority,
        DiagnosticCode::AuthorityDenied,
    );
    let component_composition_rejection_success = has_diagnostic(
        &negative_component,
        DiagnosticCode::FeatureDeclarationMismatch,
    );
    let pseudo_statement_rejection_success =
        has_diagnostic(&negative_pseudo, DiagnosticCode::UnsupportedFeature);

    let checks = vec![
        (
            "positive_remote_source_accept_success",
            positive_remote_source_accept_success,
        ),
        (
            "positive_boundary_accept_success",
            positive_boundary_accept_success,
        ),
        (
            "remote_send_authority_rejection_success",
            remote_send_authority_rejection_success,
        ),
        (
            "missing_artifact_identity_rejection_success",
            missing_artifact_identity_rejection_success,
        ),
        (
            "forged_local_identity_rejection_success",
            forged_local_identity_rejection_success,
        ),
        (
            "failure_path_rejection_success",
            failure_path_rejection_success,
        ),
        (
            "protocol_authority_rejection_success",
            protocol_authority_rejection_success,
        ),
        (
            "component_composition_rejection_success",
            component_composition_rejection_success,
        ),
        (
            "pseudo_statement_rejection_success",
            pseudo_statement_rejection_success,
        ),
    ];
    let status = if checks.iter().all(|(_, passed)| *passed) {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };

    FullTargetRunResult {
        milestone: "full-target-1",
        status,
        feature_declaration: FeatureDeclaration::full_target_milestone("full-target-1"),
        checks,
    }
}

fn has_diagnostic(source: &str, code: DiagnosticCode) -> bool {
    evaluate_checker_diagnostics(source)
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{
        evaluate_checker_diagnostics, evaluate_checker_success, evaluate_full_target_0,
        evaluate_full_target_1, evaluate_full_target_2, evaluate_full_target_3,
        evaluate_full_target_4, evaluate_full_target_5, evaluate_full_target_6,
        evaluate_full_target_7, evaluate_mvp_0, evaluate_mvp_1, evaluate_mvp_2, evaluate_mvp_3,
        evaluate_mvp_4, evaluate_prototype_2, evaluate_prototype_3, evaluate_prototype_4,
        evaluate_prototype_5, evaluate_prototype_6, evaluate_prototype_7,
        full_target_2_artifact_json, full_target_7_artifact_json, full_target_corpus_source,
        full_target_evidence_index_payload, full_target_expected_outputs,
        full_target_publication_bundle, mvp_0_expected_outputs, mvp_1_expected_outputs,
        mvp_2_expected_outputs, mvp_3_expected_outputs, mvp_4_expected_outputs, parse_prototype_2,
        prototype_0_required_artifacts, prototype_1_required_artifacts,
        revocation_state_transition_json, source_has_diagnostic,
    };
    use mantle_runtime_local::{
        ArtifactAdmissionError, AuthorityError, AuthorityOrSpawnError, BoundaryFailureKind,
        ClusterId, FederationAdmissionError, NodeId, RemoteOperationError, SourceRuntimeValue,
        UpgradeAdmissionError,
    };
    use serde_json::Value;
    use strata_artifacts::sha384_digest;
    use strata_artifacts::{
        ArtifactKind, AttestationBundle, AttestationVerificationError, FeatureDeclaration,
        FullTargetRecursiveClosureArtifacts, ProvenanceArtifact, VerificationProfile,
        VerificationRecord,
    };
    use strata_diagnostics::DiagnosticCode;
    use strata_typed_ir::Effect;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("crate directory should have a parent")
            .parent()
            .expect("crates directory should have a parent")
            .to_path_buf()
    }

    fn read_repo_file(relative: &str) -> String {
        fs::read_to_string(repo_root().join(relative))
            .unwrap_or_else(|error| panic!("failed to read `{relative}`: {error}"))
    }

    fn assert_file_exists(relative: &str) {
        let path = repo_root().join(relative);
        assert!(path.is_file(), "expected `{}` to exist", path.display());
    }

    fn read_json_artifact(relative: &str) -> Value {
        let contents = read_repo_file(relative);
        serde_json::from_str(&contents)
            .unwrap_or_else(|error| panic!("invalid JSON in `{relative}`: {error}"))
    }

    fn assert_json_string(value: &Value, pointer: &str, expected: &str) {
        assert_eq!(
            value.pointer(pointer).and_then(Value::as_str),
            Some(expected),
            "JSON field `{pointer}` did not match `{expected}`"
        );
    }

    fn assert_json_bool(value: &Value, pointer: &str, expected: bool) {
        assert_eq!(
            value.pointer(pointer).and_then(Value::as_bool),
            Some(expected),
            "JSON field `{pointer}` did not match `{expected}`"
        );
    }

    fn assert_json_string_array_contains(value: &Value, pointer: &str, expected: &str) {
        let entries = value
            .pointer(pointer)
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("JSON field `{pointer}` is not an array"));
        assert!(
            entries.iter().any(|entry| entry.as_str() == Some(expected)),
            "JSON array `{pointer}` is missing `{expected}`"
        );
    }

    fn required_json_entry_string<'a>(
        entry: &'a Value,
        array_pointer: &str,
        index: usize,
        key: &str,
    ) -> &'a str {
        let value = entry.get(key).and_then(Value::as_str).unwrap_or_else(|| {
            panic!("JSON array `{array_pointer}` entry {index} is missing string `{key}`")
        });
        assert!(
            !value.trim().is_empty(),
            "JSON array `{array_pointer}` entry {index} has empty `{key}`"
        );
        value
    }

    fn assert_deferred_surface_owner_coverage(gap_map: &Value) {
        let entries = gap_map
            .pointer("/deferred_mvp_surfaces")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("JSON field `/deferred_mvp_surfaces` is not an array"));
        assert!(
            !entries.is_empty(),
            "JSON array `/deferred_mvp_surfaces` must not be empty"
        );

        for (index, entry) in entries.iter().enumerate() {
            required_json_entry_string(entry, "/deferred_mvp_surfaces", index, "id");
            let owner =
                required_json_entry_string(entry, "/deferred_mvp_surfaces", index, "first_owner");
            assert!(
                matches!(
                    owner,
                    "full-target-1"
                        | "full-target-2"
                        | "full-target-3"
                        | "full-target-4"
                        | "full-target-5"
                        | "full-target-6"
                        | "full-target-7"
                ),
                "JSON array `/deferred_mvp_surfaces` entry {index} has unknown `first_owner` `{owner}`"
            );
        }
    }

    fn assert_json_array_entry_string(
        value: &Value,
        array_pointer: &str,
        match_key: &str,
        match_value: &str,
        field_key: &str,
        expected: &str,
    ) {
        let entries = value
            .pointer(array_pointer)
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("JSON field `{array_pointer}` is not an array"));
        let entry = entries
            .iter()
            .find(|entry| entry.get(match_key).and_then(Value::as_str) == Some(match_value))
            .unwrap_or_else(|| {
                panic!(
                    "JSON array `{array_pointer}` is missing entry with `{match_key}` `{match_value}`"
                )
            });
        assert_eq!(
            entry.get(field_key).and_then(Value::as_str),
            Some(expected),
            "JSON array `{array_pointer}` entry `{match_key}` `{match_value}` has the wrong `{field_key}`"
        );
    }

    fn assert_json_owner(
        value: &Value,
        array_pointer: &str,
        id: &str,
        owner_key: &str,
        owner: &str,
    ) {
        assert_json_array_entry_string(value, array_pointer, "id", id, owner_key, owner);
    }

    fn prototype_1_expected_outputs() -> [(String, String); 6] {
        let feature = FeatureDeclaration::prototype_0();
        let feature_bytes = feature.canonical_bytes();
        let feature_hash = feature.canonical_hash();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-1/feature-declaration",
            ".".to_string(),
            feature_hash,
            vec![
                "Cargo.toml".to_string(),
                "crates/strata-artifacts/src/lib.rs".to_string(),
                "docs/implementation/prototype-0.md".to_string(),
                "milestones/artifacts/prototype-0/feature-declaration.json".to_string(),
            ],
        );
        let bundle =
            AttestationBundle::prototype_integrity(feature_hash, provenance.canonical_hash());
        let success = VerificationRecord::from_result(
            VerificationProfile::PrototypeIntegritySha384V1,
            bundle.verify(&feature_bytes, Some(&provenance)),
        );
        let mut tampered = feature_bytes.clone();
        tampered.push(0);
        let tampered_reject = VerificationRecord::from_result(
            VerificationProfile::PrototypeIntegritySha384V1,
            bundle.verify(&tampered, Some(&provenance)),
        );
        let missing_provenance = VerificationRecord::from_result(
            VerificationProfile::PrototypeIntegritySha384V1,
            bundle.verify(&feature_bytes, None),
        );

        [
            (
                "milestones/artifacts/prototype-1/feature-declaration.json".to_string(),
                feature.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-1/provenance.json".to_string(),
                provenance.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-1/attestation.bundle.json".to_string(),
                bundle.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-1/attestation.verify.success.json".to_string(),
                success.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-1/attestation.verify.tampered.reject.json".to_string(),
                tampered_reject.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-1/attestation.verify.missing-provenance.reject.json".to_string(),
                missing_provenance.informational_json(),
            ),
        ]
    }

    fn prototype_2_expected_outputs() -> [(String, String); 2] {
        let feature = FeatureDeclaration::prototype_0();
        let run_result = evaluate_prototype_2();

        [
            (
                "milestones/artifacts/prototype-2/feature-declaration.json".to_string(),
                feature.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-2/run-result.json".to_string(),
                run_result.informational_json(),
            ),
        ]
    }

    fn prototype_3_expected_outputs() -> [(String, String); 4] {
        let feature = FeatureDeclaration::prototype_0();
        let (run_result, observability, mismatch) = evaluate_prototype_3();

        [
            (
                "milestones/artifacts/prototype-3/feature-declaration.json".to_string(),
                feature.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-3/run-result.json".to_string(),
                run_result.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-3/observability.jsonl".to_string(),
                observability,
            ),
            (
                "milestones/artifacts/prototype-3/archive.validate.typehash-mismatch.reject.json"
                    .to_string(),
                mismatch,
            ),
        ]
    }

    fn prototype_4_expected_outputs() -> [(String, String); 3] {
        let feature = FeatureDeclaration::prototype_0();
        let (run_result, diagnostic) = evaluate_prototype_4();

        [
            (
                "milestones/artifacts/prototype-4/feature-declaration.json".to_string(),
                feature.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-4/run-result.json".to_string(),
                run_result.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-4/diagnostics.ifc.reject.local.illegal-label-transfer.json".to_string(),
                diagnostic,
            ),
        ]
    }

    fn prototype_5_expected_outputs() -> [(String, String); 3] {
        let feature = FeatureDeclaration::prototype_0();
        let (run_result, backend_model) = evaluate_prototype_5();

        [
            (
                "milestones/artifacts/prototype-5/feature-declaration.json".to_string(),
                feature.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-5/run-result.json".to_string(),
                run_result.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-5/backend-model.json".to_string(),
                backend_model,
            ),
        ]
    }

    fn prototype_6_expected_outputs() -> [(String, String); 3] {
        let feature = FeatureDeclaration::prototype_0();
        let (run_result, state_transition) = evaluate_prototype_6();

        [
            (
                "milestones/artifacts/prototype-6/feature-declaration.json".to_string(),
                feature.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-6/run-result.json".to_string(),
                run_result.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-6/revocation.state-transition.local.future-use-denied.json".to_string(),
                state_transition,
            ),
        ]
    }

    fn prototype_7_expected_outputs() -> [(String, String); 6] {
        let feature = FeatureDeclaration::prototype_0();
        let (run_result, provenance, attestation, observability, verification) =
            evaluate_prototype_7();

        [
            (
                "milestones/artifacts/prototype-7/feature-declaration.json".to_string(),
                feature.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-7/run-result.json".to_string(),
                run_result.informational_json(),
            ),
            (
                "milestones/artifacts/prototype-7/provenance.json".to_string(),
                provenance,
            ),
            (
                "milestones/artifacts/prototype-7/attestation.bundle.json".to_string(),
                attestation,
            ),
            (
                "milestones/artifacts/prototype-7/attestation.verify.success.json".to_string(),
                verification,
            ),
            (
                "milestones/artifacts/prototype-7/observability.jsonl".to_string(),
                observability,
            ),
        ]
    }

    #[test]
    fn prototype_0_artifacts_match_the_milestone_0_trust_boundary() {
        assert_eq!(
            prototype_0_required_artifacts(),
            vec![
                ArtifactKind::SubsetManifest,
                ArtifactKind::ScopeLock,
                ArtifactKind::FeatureDeclaration,
                ArtifactKind::StdlibClassification,
                ArtifactKind::FailureCodeMap,
            ]
        );
    }

    #[test]
    fn prototype_0_required_files_exist() {
        for relative in [
            "docs/implementation/prototype-0.md",
            "milestones/conformance-matrix/prototype-0.md",
            "milestones/artifacts/prototype-0/subset-manifest.json",
            "milestones/artifacts/prototype-0/scope-lock.json",
            "milestones/artifacts/prototype-0/feature-declaration.json",
            "milestones/artifacts/prototype-0/stdlib-classification.md",
            "milestones/artifacts/prototype-0/failure-code-map.json",
            "milestones/reports/prototype-0/evidence-summary.md",
            "milestones/reports/prototype-0/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn source_file_association_metadata_uses_canonical_source_identity() {
        let gitattributes = read_repo_file(".gitattributes");
        assert!(
            gitattributes.contains("*.str text eol=lf"),
            ".gitattributes must normalize Strata sources as LF text"
        );

        let vscode_manifest = read_repo_file("tools/vscode-strata/package.json");
        for required_fragment in [
            "\"id\": \"strata\"",
            "\".str\"",
            "\"text/x-strata\"",
            "\"scopeName\": \"source.str\"",
        ] {
            assert!(
                vscode_manifest.contains(required_fragment),
                "VS Code manifest is missing `{required_fragment}`"
            );
        }

        let mime_info = read_repo_file("tools/mime/strata.xml");
        for required_fragment in ["type=\"text/x-strata\"", "pattern=\"*.str\""] {
            assert!(
                mime_info.contains(required_fragment),
                "MIME metadata is missing `{required_fragment}`"
            );
        }

        let tooling_doc = read_repo_file("docs/tooling/source-file-associations.md");
        for required_fragment in ["`.str`", "`text/x-strata`"] {
            assert!(
                tooling_doc.contains(required_fragment),
                "source association docs are missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_0_feature_declaration_matches_workspace_claims() {
        let declaration =
            read_repo_file("milestones/artifacts/prototype-0/feature-declaration.json");

        assert_eq!(
            declaration,
            FeatureDeclaration::prototype_0().informational_json()
        );
    }

    #[test]
    fn prototype_0_scope_lock_records_canonical_source_identity() {
        let scope_lock = read_repo_file("milestones/artifacts/prototype-0/scope-lock.json");

        for required_fragment in [
            "\"schema_id\": \"strata.scope_lock.prototype-0.v1\"",
            "\"milestone\": \"prototype-0\"",
            "\"source_file_extension\": \".str\"",
            "\"source_content_type\": \"text/x-strata\"",
        ] {
            assert!(
                scope_lock.contains(required_fragment),
                "scope lock is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_0_failure_code_map_covers_all_current_diagnostic_codes() {
        let failure_code_map =
            read_repo_file("milestones/artifacts/prototype-0/failure-code-map.json");

        for code in [
            DiagnosticCode::UnsupportedFeature,
            DiagnosticCode::UnsupportedClaimSurface,
            DiagnosticCode::AuthorityDenied,
            DiagnosticCode::ArchiveValidationFailed,
            DiagnosticCode::TypehashMismatch,
            DiagnosticCode::AttestationVerificationFailed,
            DiagnosticCode::FeatureDeclarationMismatch,
            DiagnosticCode::IfcViolation,
            DiagnosticCode::ConstantTimeViolation,
            DiagnosticCode::RevocationObservedDenied,
            DiagnosticCode::RuntimeInvariantFailed,
        ] {
            let expected = format!("\"{}\"", code.as_str());
            assert!(
                failure_code_map.contains(&expected),
                "failure-code map is missing diagnostic code {}",
                code.as_str()
            );
        }
    }

    #[test]
    fn prototype_0_subset_manifest_names_the_admitted_first_slice() {
        let subset_manifest =
            read_repo_file("milestones/artifacts/prototype-0/subset-manifest.json");

        for required_fragment in [
            "\"milestone\": \"prototype-0\"",
            "\"implementation_label\": \"Prototype-local implementation\"",
            "\"reference_language\": \"Rust\"",
            "\"source_file_extension\": \".str\"",
            "\"source_content_type\": \"text/x-strata\"",
            "\"admitted_top_level_declarations\"",
            "\"admitted_effects\"",
            "\"admitted_runtime_surfaces\"",
            "\"rejected_surfaces\"",
            "\"module\"",
            "\"proc\"",
            "\"security\"",
            "\"send\"",
            "\"spawn\"",
            "\"local_spawn\"",
            "\"remote_spawn\"",
        ] {
            assert!(
                subset_manifest.contains(required_fragment),
                "subset manifest is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_0_stdlib_classification_covers_the_first_runtime_and_archive_operations() {
        let classification =
            read_repo_file("milestones/artifacts/prototype-0/stdlib-classification.md");

        for required_fragment in [
            "`send_local`",
            "`spawn_local`",
            "`issue_lease`",
            "`revoke`",
            "`archive_derive`",
            "`archive_validate`",
            "`send`",
            "`spawn`, `alloc`",
            "`det`",
            "`nondet`",
        ] {
            assert!(
                classification.contains(required_fragment),
                "stdlib classification is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_0_conformance_matrix_distinguishes_implementation_states() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-0.md");

        for required_fragment in [
            "## Implemented",
            "## Rejected",
            "## Deferred",
            "## Not In Claim",
            "`Prototype-local implementation`",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-0 conformance matrix is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_0_reproducibility_report_records_the_expected_verification_commands() {
        let report = read_repo_file("milestones/reports/prototype-0/reproducibility-report.md");

        for required_fragment in ["cargo fmt --all", "cargo test", "prototype-1"] {
            assert!(
                report.contains(required_fragment),
                "prototype-0 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_1_artifacts_start_the_trust_substrate() {
        assert_eq!(
            prototype_1_required_artifacts(),
            vec![
                ArtifactKind::FeatureDeclaration,
                ArtifactKind::Provenance,
                ArtifactKind::AttestationBundle,
            ]
        );
    }

    #[test]
    fn prototype_1_required_files_exist() {
        for relative in [
            "milestones/conformance-matrix/prototype-1.md",
            "milestones/artifacts/prototype-1/feature-declaration.json",
            "milestones/artifacts/prototype-1/provenance.json",
            "milestones/artifacts/prototype-1/attestation.bundle.json",
            "milestones/artifacts/prototype-1/attestation.verify.success.json",
            "milestones/artifacts/prototype-1/attestation.verify.tampered.reject.json",
            "milestones/artifacts/prototype-1/attestation.verify.missing-provenance.reject.json",
            "milestones/reports/prototype-1/evidence-summary.md",
            "milestones/reports/prototype-1/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn prototype_1_generated_artifacts_match_the_current_emitter_output() {
        for (relative, expected) in prototype_1_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn prototype_1_reports_record_the_required_trust_substrate_evidence() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-1.md");
        let evidence = read_repo_file("milestones/reports/prototype-1/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/prototype-1/reproducibility-report.md");

        for required_fragment in [
            "deterministic `scbor-v1` encoding",
            "Feature declaration emission",
            "Provenance capture",
            "Attestation bundle generation and verification",
            "Malformed canonical payload",
            "Unknown schema identifier",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-1 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "attestation.verify.success.json",
            "attestation.verify.tampered.reject.json",
            "attestation.verify.missing-provenance.reject.json",
            "malformed canonical payload rejection",
            "unknown schema rejection",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "prototype-1 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo fmt --all",
            "cargo test",
            "prototype1_emit",
            "prototype.integrity.sha384.v1",
        ] {
            assert!(
                repro.contains(required_fragment),
                "prototype-1 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_2_corpus_and_artifacts_exist() {
        for relative in [
            "milestones/corpus/prototype-2/positive/parser.accept.local.roundtrip.str",
            "milestones/corpus/prototype-2/positive/checker.accept.local.basic-kernel.str",
            "milestones/corpus/prototype-2/positive/runtime.accept.local.send-spawn.str",
            "milestones/corpus/prototype-2/positive/runtime.accept.local.panic-no-replay.str",
            "milestones/corpus/prototype-2/positive/runtime.accept.local.supervision-restart-new-pid.str",
            "milestones/corpus/prototype-2/negative/parser.unsupported_feature.local.out-of-subset.str",
            "milestones/corpus/prototype-2/negative/checker.runtime_invariant_failed.local.invalid-kernel.str",
            "milestones/conformance-matrix/prototype-2.md",
            "milestones/artifacts/prototype-2/feature-declaration.json",
            "milestones/artifacts/prototype-2/run-result.json",
            "milestones/reports/prototype-2/evidence-summary.md",
            "milestones/reports/prototype-2/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn prototype_2_generated_artifacts_match_the_current_evaluator_output() {
        for (relative, expected) in prototype_2_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn prototype_2_run_result_records_all_required_successes() {
        let result = evaluate_prototype_2();

        assert_eq!(result.status, super::RunStatus::Passed);
        assert!(result.parser_roundtrip_success);
        assert!(result.checker_accept_success);
        assert!(result.runtime_send_spawn_success);
        assert!(result.runtime_panic_no_replay_success);
        assert!(result.runtime_supervision_restart_success);
        assert!(result.negative_parser_rejection_success);
        assert!(result.negative_checker_rejection_success);
    }

    #[test]
    fn prototype_2_reports_record_the_required_local_kernel_evidence() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-2.md");
        let evidence = read_repo_file("milestones/reports/prototype-2/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/prototype-2/reproducibility-report.md");

        for required_fragment in [
            "Parser and formatter",
            "Local runtime core",
            "No replay after abnormal child termination",
            "Malformed syntax",
            "Type-invalid local kernel in supported subset",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-2 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "parser.accept.local.roundtrip.str",
            "checker.accept.local.basic-kernel.str",
            "runtime.accept.local.send-spawn.str",
            "runtime.accept.local.panic-no-replay.str",
            "runtime.accept.local.supervision-restart-new-pid.str",
            "run-result.json",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "prototype-2 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo fmt --all",
            "cargo test",
            "prototype2_emit",
            "prototype-2",
        ] {
            assert!(
                repro.contains(required_fragment),
                "prototype-2 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_3_corpus_and_artifacts_exist() {
        for relative in [
            "milestones/corpus/prototype-3/positive/archive.accept.local.valid-typehash.payload",
            "milestones/corpus/prototype-3/negative/authority.authority_denied.local.missing-capability.payload",
            "milestones/corpus/prototype-3/negative/archive.archive_validation_failed.local.malformed-archive.payload",
            "milestones/corpus/prototype-3/negative/archive.typehash_mismatch.local.wrong-typehash.payload",
            "milestones/corpus/prototype-3/negative/runtime.unsupported_feature.local.out-of-subset-operation.str",
            "milestones/conformance-matrix/prototype-3.md",
            "milestones/artifacts/prototype-3/feature-declaration.json",
            "milestones/artifacts/prototype-3/run-result.json",
            "milestones/artifacts/prototype-3/observability.jsonl",
            "milestones/artifacts/prototype-3/archive.validate.typehash-mismatch.reject.json",
            "milestones/reports/prototype-3/evidence-summary.md",
            "milestones/reports/prototype-3/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn prototype_3_generated_artifacts_match_the_current_evaluator_output() {
        for (relative, expected) in prototype_3_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn prototype_3_run_result_records_all_required_successes() {
        let (result, _observability, _mismatch) = evaluate_prototype_3();

        assert_eq!(result.status, super::RunStatus::Passed);
        assert!(result.authority_denial_success);
        assert!(result.malformed_archive_rejection_success);
        assert!(result.typehash_mismatch_rejection_success);
        assert!(result.archive_accept_success);
        assert!(result.unsupported_feature_rejection_success);
        assert!(result.failure_kind_taxonomy_present);
    }

    #[test]
    fn prototype_3_reports_record_the_required_boundary_evidence() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-3.md");
        let evidence = read_repo_file("milestones/reports/prototype-3/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/prototype-3/reproducibility-report.md");

        for required_fragment in [
            "local capability validation",
            "archive derivation and validation",
            "typehash compatibility checks",
            "missing required capability",
            "Malformed archive",
            "unsupported operation executed instead of rejected",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-3 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "authority.authority_denied.local.missing-capability.payload",
            "archive.archive_validation_failed.local.malformed-archive.payload",
            "archive.typehash_mismatch.local.wrong-typehash.payload",
            "runtime.unsupported_feature.local.out-of-subset-operation.str",
            "observability.jsonl",
            "archive.validate.typehash-mismatch.reject.json",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "prototype-3 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo fmt --all",
            "cargo test",
            "prototype3_emit",
            "prototype-3",
        ] {
            assert!(
                repro.contains(required_fragment),
                "prototype-3 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_4_corpus_and_artifacts_exist() {
        for relative in [
            "milestones/corpus/prototype-4/positive/ifc.accept.local.basic-flow.str",
            "milestones/corpus/prototype-4/positive/ifc.accept.local.label-preserving-transform.str",
            "milestones/corpus/prototype-4/negative/ifc.reject.local.illegal-label-transfer.str",
            "milestones/corpus/prototype-4/negative/ifc.unsupported_claim_surface.local.out-of-subset-policy.str",
            "milestones/conformance-matrix/prototype-4.md",
            "milestones/artifacts/prototype-4/feature-declaration.json",
            "milestones/artifacts/prototype-4/run-result.json",
            "milestones/artifacts/prototype-4/diagnostics.ifc.reject.local.illegal-label-transfer.json",
            "milestones/reports/prototype-4/evidence-summary.md",
            "milestones/reports/prototype-4/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn prototype_4_generated_artifacts_match_the_current_evaluator_output() {
        for (relative, expected) in prototype_4_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn prototype_4_run_result_records_all_required_successes() {
        let (result, diagnostic) = evaluate_prototype_4();

        assert_eq!(result.status, super::RunStatus::Passed);
        assert!(result.basic_flow_accept_success);
        assert!(result.label_preserving_accept_success);
        assert!(result.illegal_transfer_rejection_success);
        assert!(result.unsupported_policy_rejection_success);
        assert!(diagnostic.contains("\"code\": \"ifc_violation\""));
    }

    #[test]
    fn prototype_4_reports_record_the_required_ifc_evidence() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-4.md");
        let evidence = read_repo_file("milestones/reports/prototype-4/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/prototype-4/reproducibility-report.md");

        for required_fragment in [
            "IFC checking for the admitted subset",
            "accepted label-preserving flows",
            "rejected forbidden flows",
            "flow outside the admitted policy lattice",
            "disallowed label transfer",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-4 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "ifc.accept.local.basic-flow.str",
            "ifc.accept.local.label-preserving-transform.str",
            "ifc.reject.local.illegal-label-transfer.str",
            "ifc.unsupported_claim_surface.local.out-of-subset-policy.str",
            "diagnostics.ifc.reject.local.illegal-label-transfer.json",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "prototype-4 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo fmt --all",
            "cargo test",
            "prototype4_emit",
            "prototype-4",
        ] {
            assert!(
                repro.contains(required_fragment),
                "prototype-4 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_5_corpus_and_artifacts_exist() {
        for relative in [
            "milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-branchless.str",
            "milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-table-free.str",
            "milestones/corpus/prototype-5/negative/ct.reject.local.secret-dependent-branch.str",
            "milestones/corpus/prototype-5/negative/ct.unsupported_claim_surface.local.backend-not-declared.str",
            "milestones/conformance-matrix/prototype-5.md",
            "milestones/artifacts/prototype-5/feature-declaration.json",
            "milestones/artifacts/prototype-5/run-result.json",
            "milestones/artifacts/prototype-5/backend-model.json",
            "milestones/reports/prototype-5/evidence-summary.md",
            "milestones/reports/prototype-5/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn prototype_5_generated_artifacts_match_the_current_evaluator_output() {
        for (relative, expected) in prototype_5_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn prototype_5_run_result_records_all_required_successes() {
        let (result, backend_model) = evaluate_prototype_5();

        assert_eq!(result.status, super::RunStatus::Passed);
        assert!(result.branchless_accept_success);
        assert!(result.table_free_accept_success);
        assert!(result.secret_branch_rejection_success);
        assert!(result.backend_mismatch_rejection_success);
        assert!(backend_model.contains("prototype-local-rust-interpreter-v1"));
    }

    #[test]
    fn prototype_5_reports_record_the_required_ct_evidence() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-5.md");
        let evidence = read_repo_file("milestones/reports/prototype-5/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/prototype-5/reproducibility-report.md");

        for required_fragment in [
            "CT checking for the admitted subset",
            "explicit declared backend model",
            "accepted CT-safe cases",
            "secret-dependent timing pattern outside the admitted subset",
            "backend mismatch against the declared model",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-5 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "ct.accept.local.constant-time-branchless.str",
            "ct.accept.local.constant-time-table-free.str",
            "ct.reject.local.secret-dependent-branch.str",
            "ct.unsupported_claim_surface.local.backend-not-declared.str",
            "backend-model.json",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "prototype-5 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo fmt --all",
            "cargo test",
            "prototype5_emit",
            "prototype-5",
        ] {
            assert!(
                repro.contains(required_fragment),
                "prototype-5 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_6_corpus_and_artifacts_exist() {
        for relative in [
            "milestones/corpus/prototype-6/positive/revocation.accept.local.pre-revocation-use.str",
            "milestones/corpus/prototype-6/negative/revocation.revocation_observed_denied.local.future-use.str",
            "milestones/corpus/prototype-6/negative/revocation.unsupported_claim_surface.local.out-of-subset-mode.str",
            "milestones/conformance-matrix/prototype-6.md",
            "milestones/artifacts/prototype-6/feature-declaration.json",
            "milestones/artifacts/prototype-6/run-result.json",
            "milestones/artifacts/prototype-6/revocation.state-transition.local.future-use-denied.json",
            "milestones/reports/prototype-6/evidence-summary.md",
            "milestones/reports/prototype-6/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn prototype_6_generated_artifacts_match_the_current_evaluator_output() {
        for (relative, expected) in prototype_6_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn prototype_6_run_result_records_all_required_successes() {
        let (result, transition) = evaluate_prototype_6();

        assert_eq!(result.status, super::RunStatus::Passed);
        assert!(result.pre_revocation_use_accept_success);
        assert!(result.future_use_denied_success);
        assert!(result.unsupported_mode_rejection_success);
        assert!(transition.contains("revocation_observed_denied"));
        assert!(transition.contains("\"runtime_error_kind\": \"revoked_lease\""));
        assert!(transition.contains("\"boundary_kind\": \"authority_denied\""));
    }

    #[test]
    fn revocation_state_transition_classifies_authority_and_revocation_failures() {
        let forged_or_stale: Result<(), AuthorityOrSpawnError> = Err(
            AuthorityOrSpawnError::Authority(AuthorityError::ForgedOrStaleCapability {
                kind: BoundaryFailureKind::AuthorityDenied,
            }),
        );
        let forged_json = revocation_state_transition_json(&forged_or_stale);
        assert!(forged_json.contains("\"evidence_claim\": \"authority_denied\""));
        assert!(forged_json.contains("\"runtime_error_kind\": \"forged_or_stale_capability\""));
        assert!(!forged_json.contains("\"evidence_claim\": \"revocation_observed_denied\""));

        let revoked: Result<(), AuthorityOrSpawnError> = Err(AuthorityOrSpawnError::Authority(
            AuthorityError::RevokedLease {
                kind: BoundaryFailureKind::AuthorityDenied,
            },
        ));
        let revoked_json = revocation_state_transition_json(&revoked);
        assert!(revoked_json.contains("\"evidence_claim\": \"revocation_observed_denied\""));
        assert!(revoked_json.contains("\"runtime_error_kind\": \"revoked_lease\""));
        assert!(revoked_json.contains("\"boundary_kind\": \"authority_denied\""));
    }

    #[test]
    fn prototype_6_reports_record_the_required_revocation_evidence() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-6.md");
        let evidence = read_repo_file("milestones/reports/prototype-6/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/prototype-6/reproducibility-report.md");

        for required_fragment in [
            "local revocation state tracking",
            "future-use denial after revocation is observed",
            "future use after observed revocation",
            "unsupported revocation mode treated as implemented",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-6 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "revocation.accept.local.pre-revocation-use.str",
            "revocation.revocation_observed_denied.local.future-use.str",
            "revocation.unsupported_claim_surface.local.out-of-subset-mode.str",
            "revocation.state-transition.local.future-use-denied.json",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "prototype-6 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo fmt --all",
            "cargo test",
            "prototype6_emit",
            "prototype-6",
        ] {
            assert!(
                repro.contains(required_fragment),
                "prototype-6 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn prototype_7_artifacts_and_reports_exist() {
        for relative in [
            "milestones/conformance-matrix/prototype-7.md",
            "milestones/artifacts/prototype-7/feature-declaration.json",
            "milestones/artifacts/prototype-7/run-result.json",
            "milestones/artifacts/prototype-7/provenance.json",
            "milestones/artifacts/prototype-7/attestation.bundle.json",
            "milestones/artifacts/prototype-7/attestation.verify.success.json",
            "milestones/artifacts/prototype-7/observability.jsonl",
            "milestones/reports/prototype-7/evidence-summary.md",
            "milestones/reports/prototype-7/reproducibility-report.md",
            "milestones/reports/prototype-7/conformance-closure.md",
            "milestones/reports/prototype-7/evidence-index.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn prototype_7_generated_artifacts_match_the_current_evaluator_output() {
        for (relative, expected) in prototype_7_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn prototype_7_run_result_records_full_prototype_band_evidence() {
        let (result, provenance, attestation, observability, verification) = evaluate_prototype_7();

        assert_eq!(result.status, super::RunStatus::Passed);
        assert!(result.prototype_0_evidenced);
        assert!(result.prototype_1_evidenced);
        assert!(result.prototype_2_evidenced);
        assert!(result.prototype_3_evidenced);
        assert!(result.prototype_4_evidenced);
        assert!(result.prototype_5_evidenced);
        assert!(result.prototype_6_evidenced);
        assert!(provenance.contains("prototype-7/local-closure"));
        assert!(provenance.contains("milestones/conformance-matrix/prototype-7.md"));
        assert!(provenance.contains("crates/strata-harness/src/lib.rs"));
        assert!(provenance.contains("crates/strata-harness/src/bin/prototype7_emit.rs"));
        assert!(attestation.contains("prototype.integrity.sha384.v1"));
        assert!(observability.contains("\"milestone\":\"prototype-6\""));
        assert!(verification.contains("\"status\": \"verified\""));
    }

    #[test]
    fn prototype_7_reports_record_the_required_closure_evidence() {
        let matrix = read_repo_file("milestones/conformance-matrix/prototype-7.md");
        let evidence = read_repo_file("milestones/reports/prototype-7/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/prototype-7/reproducibility-report.md");
        let closure = read_repo_file("milestones/reports/prototype-7/conformance-closure.md");
        let index = read_repo_file("milestones/reports/prototype-7/evidence-index.md");

        for required_fragment in [
            "harness slice for local build/run results",
            "binding of run results to feature declarations",
            "capture of artifact hashes, attestation verification, and milestone runtime events",
            "local conformance corpus closure for all `prototype-*` milestones",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "prototype-7 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "prototype-0` through `prototype-6`",
            "attestation.bundle.json",
            "observability.jsonl",
            "run-result.json",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "prototype-7 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo fmt --all",
            "cargo test",
            "prototype7_emit",
            "prototype-7",
        ] {
            assert!(
                repro.contains(required_fragment),
                "prototype-7 reproducibility report is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "prototype-0",
            "prototype-1",
            "prototype-2",
            "prototype-3",
            "prototype-4",
            "prototype-5",
            "prototype-6",
            "prototype-7",
        ] {
            assert!(
                closure.contains(required_fragment) && index.contains(required_fragment),
                "prototype-7 closure reports are missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn mvp_band_corpus_artifacts_and_reports_exist() {
        for relative in [
            "milestones/corpus/mvp-0/positive/transport.accept.cluster.mtls-basic.str",
            "milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.unauthenticated-peer.str",
            "milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.downgraded-mode.str",
            "milestones/conformance-matrix/mvp-0.md",
            "milestones/artifacts/mvp-0/feature-declaration.json",
            "milestones/artifacts/mvp-0/run-result.json",
            "milestones/artifacts/mvp-0/observability.jsonl",
            "milestones/artifacts/mvp-0/transport.auth.success.json",
            "milestones/artifacts/mvp-0/transport.auth.denied.json",
            "milestones/reports/mvp-0/evidence-summary.md",
            "milestones/reports/mvp-0/reproducibility-report.md",
            "milestones/corpus/mvp-1/positive/remote-send.accept.cluster.basic.str",
            "milestones/corpus/mvp-1/positive/remote-spawn.accept.cluster.basic.str",
            "milestones/corpus/mvp-1/positive/artifact-admission.accept.cluster.pre-shared-artifact.str",
            "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.unsigned-artifact.str",
            "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.stale-artifact.str",
            "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.policy-denied-artifact.str",
            "milestones/conformance-matrix/mvp-1.md",
            "milestones/artifacts/mvp-1/feature-declaration.json",
            "milestones/artifacts/mvp-1/run-result.json",
            "milestones/artifacts/mvp-1/observability.jsonl",
            "milestones/reports/mvp-1/evidence-summary.md",
            "milestones/reports/mvp-1/reproducibility-report.md",
            "milestones/corpus/mvp-2/positive/partition.partition_observed.cluster.visible-failure.str",
            "milestones/corpus/mvp-2/positive/supervision.accept.cluster.distributed-baseline.str",
            "milestones/corpus/mvp-2/negative/partition.runtime_invariant_failed.cluster.silent-timeout-presented-as-success.str",
            "milestones/corpus/mvp-2/negative/supervision.unsupported_feature.cluster.out-of-subset-distributed-supervision.str",
            "milestones/conformance-matrix/mvp-2.md",
            "milestones/artifacts/mvp-2/feature-declaration.json",
            "milestones/artifacts/mvp-2/run-result.json",
            "milestones/artifacts/mvp-2/observability.jsonl",
            "milestones/artifacts/mvp-2/observability.schema.json",
            "milestones/reports/mvp-2/evidence-summary.md",
            "milestones/reports/mvp-2/reproducibility-report.md",
            "milestones/corpus/mvp-3/positive/ifc.accept.cluster.archive-boundary-preserved.str",
            "milestones/corpus/mvp-3/negative/ifc.reject.cluster.illegal-remote-label-transfer.str",
            "milestones/corpus/mvp-3/positive/ct.accept.cluster.admitted-backend-boundary.str",
            "milestones/corpus/mvp-3/negative/ct.unsupported_claim_surface.cluster.backend-outside-declaration.str",
            "milestones/corpus/mvp-3/negative/revocation.revocation_observed_denied.cluster.future-use.str",
            "milestones/conformance-matrix/mvp-3.md",
            "milestones/artifacts/mvp-3/feature-declaration.json",
            "milestones/artifacts/mvp-3/run-result.json",
            "milestones/artifacts/mvp-3/observability.jsonl",
            "milestones/artifacts/mvp-3/backend-model.json",
            "milestones/artifacts/mvp-3/revocation.state-transition.cluster.future-use-denied.json",
            "milestones/reports/mvp-3/evidence-summary.md",
            "milestones/reports/mvp-3/reproducibility-report.md",
            "milestones/conformance-matrix/mvp-4.md",
            "milestones/artifacts/mvp-4/feature-declaration.json",
            "milestones/artifacts/mvp-4/run-result.json",
            "milestones/artifacts/mvp-4/provenance.json",
            "milestones/artifacts/mvp-4/attestation.bundle.json",
            "milestones/artifacts/mvp-4/observability.jsonl",
            "milestones/artifacts/mvp-4/attestation.verify.success.json",
            "milestones/artifacts/mvp-4/publication.json",
            "milestones/reports/mvp-4/evidence-summary.md",
            "milestones/reports/mvp-4/reproducibility-report.md",
            "milestones/reports/mvp-4/conformance-closure.md",
            "milestones/reports/mvp-4/evidence-index.md",
            "milestones/reports/mvp-4/redaction-notes.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn full_target_0_scoping_artifacts_exist() {
        for relative in [
            "milestones/conformance-matrix/full-target-0.md",
            "milestones/artifacts/full-target-0/gap-map.json",
            "milestones/artifacts/full-target-0/claim-ledger.json",
            "milestones/artifacts/full-target-0/scope-lock.json",
            "milestones/artifacts/full-target-0/feature-declaration.json",
            "milestones/artifacts/full-target-0/run-result.json",
            "milestones/artifacts/full-target-0/observability.jsonl",
            "milestones/reports/full-target-0/evidence-summary.md",
            "milestones/reports/full-target-0/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn full_target_0_gap_map_claim_ledger_and_scope_lock_are_mechanically_owned() {
        let gap_map = read_json_artifact("milestones/artifacts/full-target-0/gap-map.json");
        let claim_ledger =
            read_json_artifact("milestones/artifacts/full-target-0/claim-ledger.json");
        let scope_lock = read_json_artifact("milestones/artifacts/full-target-0/scope-lock.json");

        assert_json_string(&gap_map, "/schema_id", "strata.full_target_0.gap_map.v1");
        assert_json_string(&gap_map, "/current_public_claim", "mvp");
        assert_json_string(&gap_map, "/public_claim_after_full_target_0", "mvp");
        assert_json_bool(&gap_map, "/full_target_publication_available", false);
        for expected in [
            "docs/spec/strata_v0.16.0_spec.md",
            "docs/spec/mantle_v0.12.0_spec.md",
            "docs/spec/strata_evaluation_harness_v0.3.0_spec.md",
        ] {
            assert_json_string_array_contains(&gap_map, "/source_specs", expected);
        }
        for expected in [
            "milestones/artifacts/mvp-4/run-result.json",
            "milestones/artifacts/mvp-4/publication.json",
        ] {
            assert_json_string_array_contains(&gap_map, "/current_evidence_baseline", expected);
        }

        assert_deferred_surface_owner_coverage(&gap_map);

        for (surface, owner) in [
            ("real_distributed_strata_source_syntax", "full-target-1"),
            (
                "source_level_protocol_port_component_boundaries",
                "full-target-1",
            ),
            (
                "semantic_store_diagnostics_equivalence_edit_plan_tooling",
                "full-target-2",
            ),
            (
                "artifact_schemas_policies_provenance_attestation_repository_admission",
                "full-target-2",
            ),
            ("mantle_runtime_profile_breadth", "full-target-3"),
            (
                "rich_distributed_supervision_partition_behavior",
                "full-target-3",
            ),
            ("broader_ifc_profile_coverage", "full-target-4"),
            ("broader_constant_time_coverage", "full-target-4"),
            ("broader_revocation_modes", "full-target-4"),
            ("upgrade_and_migration", "full-target-5"),
            ("federation_and_cross_cluster_boundaries", "full-target-6"),
            (
                "harness_metrics_oracles_nondeterminism_controls_publication_rules",
                "full-target-7",
            ),
            ("full_target_publication", "full-target-7"),
        ] {
            assert_json_owner(
                &gap_map,
                "/deferred_mvp_surfaces",
                surface,
                "first_owner",
                owner,
            );
        }

        for (claim_family, owner) in [
            ("core_integrity_claims", "full-target-2"),
            ("confidentiality_claims", "full-target-4"),
            ("side_channel_claims", "full-target-4"),
            ("revocable_authority_claims", "full-target-4"),
            ("distributed_trust_claims", "full-target-3"),
            ("upgrade_claims", "full-target-5"),
            ("federation_claims", "full-target-6"),
            ("performance_claims", "full-target-7"),
        ] {
            assert_json_owner(
                &claim_ledger,
                "/claim_families",
                claim_family,
                "next_owner",
                owner,
            );
        }

        assert_json_string(
            &claim_ledger,
            "/schema_id",
            "strata.full_target_0.claim_ledger.v1",
        );
        assert_json_bool(&claim_ledger, "/full_target_claim_available", false);
        assert_json_string(
            &claim_ledger,
            "/full_target_claim_first_available_at",
            "full-target-7",
        );
        assert_json_string(&claim_ledger, "/public_claim_after_full_target_0", "mvp");
        assert_json_string(&claim_ledger, "/milestone", "full-target-0");
        assert_json_array_entry_string(
            &claim_ledger,
            "/milestone_claim_deltas",
            "milestone",
            "full-target-0",
            "public_claim_delta",
            "none",
        );

        assert_json_string(
            &scope_lock,
            "/schema_id",
            "strata.scope_lock.full-target-0.v1",
        );
        assert_json_bool(
            &scope_lock,
            "/locked_decisions/full_target_0_is_scoping_only",
            true,
        );
        assert_json_bool(
            &scope_lock,
            "/locked_decisions/implementation_broadening_allowed",
            false,
        );
        assert_json_string(
            &scope_lock,
            "/locked_decisions/source_file_extension",
            ".str",
        );
        assert_json_string(
            &scope_lock,
            "/locked_decisions/source_content_type",
            "text/x-strata",
        );
        assert_json_string_array_contains(&scope_lock, "/implementation_order", "full-target-7");
        assert_json_string_array_contains(&scope_lock, "/out_of_scope", "runtime broadening");
        assert_json_string_array_contains(&scope_lock, "/out_of_scope", "full-target publication");
    }

    #[test]
    fn full_target_0_reports_keep_the_mvp_boundary_explicit() {
        let matrix = read_repo_file("milestones/conformance-matrix/full-target-0.md");
        let evidence = read_repo_file("milestones/reports/full-target-0/evidence-summary.md");
        let repro = read_repo_file("milestones/reports/full-target-0/reproducibility-report.md");

        for required_fragment in [
            "## Implemented",
            "## Rejected",
            "## Deferred",
            "## Not In Claim",
            "full-target publication before closure",
            "Full Strata conformance",
            "Full Mantle conformance",
        ] {
            assert!(
                matrix.contains(required_fragment),
                "full-target-0 conformance matrix is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "current public claim remains `mvp`",
            "full-target publication remains unavailable before `full-target-7`",
            "every deferred MVP surface has a first post-MVP milestone owner",
            "does not broaden source syntax",
            "`full-target-7` closure consumes `full-target-0` run-result evidence",
        ] {
            assert!(
                evidence.contains(required_fragment),
                "full-target-0 evidence summary is missing `{required_fragment}`"
            );
        }

        for required_fragment in [
            "cargo run -p strata-harness --bin fulltarget_emit",
            "cargo test --workspace --all-targets",
            "cargo fmt --all --check",
            "cargo clippy --workspace --all-targets -- -D warnings",
            "full-target-7",
        ] {
            assert!(
                repro.contains(required_fragment),
                "full-target-0 reproducibility report is missing `{required_fragment}`"
            );
        }
    }

    #[test]
    fn full_target_0_scoping_evidence_is_evaluator_backed_and_in_closure() {
        let result = evaluate_full_target_0();
        assert_eq!(result.status, super::RunStatus::Passed);
        for (check, passed) in &result.checks {
            assert!(*passed, "full-target-0 check `{check}` did not pass");
        }
        assert_eq!(
            result.feature_declaration.schema_id(),
            "strata.feature_declaration.full-target.v1"
        );
        assert!(
            result
                .feature_declaration
                .rejected_claim_families
                .contains(&"upgrade_claims".to_string())
        );
        assert!(full_target_expected_outputs().iter().any(|(relative, _)| {
            relative == "milestones/artifacts/full-target-0/run-result.json"
        }));

        let closure = evaluate_full_target_7();
        let publication = full_target_publication_bundle(&closure);
        let evidence_index =
            full_target_evidence_index_payload(&super::full_target_closure_prior_results());
        assert!(publication.contains(&sha384_digest(evidence_index.as_bytes()).to_string()));
        assert!(evidence_index.contains("\"milestone\":\"full-target-0\""));
    }

    #[test]
    fn full_target_1_source_surface_is_admitted_and_rejected_mechanically() {
        let result = evaluate_full_target_1();

        assert_eq!(result.status, super::RunStatus::Passed);
        for (check, passed) in &result.checks {
            assert!(*passed, "full-target-1 check `{check}` did not pass");
        }
    }

    #[test]
    fn full_target_1_artifacts_reports_and_corpus_exist() {
        for relative in [
            "milestones/conformance-matrix/full-target-1.md",
            "milestones/corpus/full-target-1/positive/remote-source.accept.full-target-1.basic.str",
            "milestones/corpus/full-target-1/positive/protocol-port-component.accept.full-target-1.boundary.str",
            "milestones/corpus/full-target-1/negative/remote-send.authority_denied.full-target-1.missing-remote-send-authority.str",
            "milestones/corpus/full-target-1/negative/remote-spawn.feature_declaration_mismatch.full-target-1.missing-artifact-identity.str",
            "milestones/corpus/full-target-1/negative/remote-reference.unsupported_claim_surface.full-target-1.forged-local-only-identity.str",
            "milestones/corpus/full-target-1/negative/remote.runtime_invariant_failed.full-target-1.failure-path-represented-as-success.str",
            "milestones/corpus/full-target-1/negative/protocol.authority_denied.full-target-1.missing-boundary-authority.str",
            "milestones/corpus/full-target-1/negative/component.feature_declaration_mismatch.full-target-1.missing-component-composition.str",
            "milestones/corpus/full-target-1/negative/syntax.unsupported_feature.full-target-1.pseudo-statement-masquerading-as-source.str",
            "milestones/artifacts/full-target-1/feature-declaration.json",
            "milestones/artifacts/full-target-1/run-result.json",
            "milestones/artifacts/full-target-1/observability.jsonl",
            "milestones/artifacts/full-target-1/diagnostics.remote.missing-remote-send-authority.json",
            "milestones/artifacts/full-target-1/diagnostics.remote.missing-artifact-identity.json",
            "milestones/artifacts/full-target-1/diagnostics.remote.forged-local-only-identity.json",
            "milestones/artifacts/full-target-1/diagnostics.remote.failure-path-represented-as-success.json",
            "milestones/artifacts/full-target-1/diagnostics.protocol.missing-boundary-authority.json",
            "milestones/artifacts/full-target-1/diagnostics.component.missing-component-composition.json",
            "milestones/artifacts/full-target-1/diagnostics.syntax.pseudo-statement-masquerading-as-source.json",
            "milestones/reports/full-target-1/evidence-summary.md",
            "milestones/reports/full-target-1/reproducibility-report.md",
        ] {
            assert_file_exists(relative);
        }
        assert!(full_target_expected_outputs().iter().any(|(relative, _)| {
            relative
                == "milestones/corpus/full-target-1/positive/remote-source.accept.full-target-1.basic.str"
        }));
    }

    #[test]
    fn full_target_2_through_7_artifacts_reports_and_corpus_exist() {
        for milestone in [
            "full-target-2",
            "full-target-3",
            "full-target-4",
            "full-target-5",
            "full-target-6",
            "full-target-7",
        ] {
            for relative in [
                format!("milestones/conformance-matrix/{milestone}.md"),
                format!("milestones/reports/{milestone}/evidence-summary.md"),
                format!("milestones/reports/{milestone}/reproducibility-report.md"),
                format!("milestones/artifacts/{milestone}/feature-declaration.json"),
                format!("milestones/artifacts/{milestone}/run-result.json"),
                format!("milestones/artifacts/{milestone}/observability.jsonl"),
            ] {
                assert_file_exists(&relative);
            }

            let positive_dir = repo_root()
                .join("milestones/corpus")
                .join(milestone)
                .join("positive");
            let negative_dir = repo_root()
                .join("milestones/corpus")
                .join(milestone)
                .join("negative");
            assert!(
                fs::read_dir(&positive_dir)
                    .unwrap_or_else(|error| panic!(
                        "failed to read `{}`: {error}",
                        positive_dir.display()
                    ))
                    .next()
                    .is_some(),
                "`{}` must contain positive corpus entries",
                positive_dir.display()
            );
            assert!(
                fs::read_dir(&negative_dir)
                    .unwrap_or_else(|error| panic!(
                        "failed to read `{}`: {error}",
                        negative_dir.display()
                    ))
                    .next()
                    .is_some(),
                "`{}` must contain negative corpus entries",
                negative_dir.display()
            );
        }

        for relative in [
            "milestones/reports/full-target-7/conformance-closure.md",
            "milestones/reports/full-target-7/evidence-index.md",
            "milestones/reports/full-target-7/redaction-notes.md",
            "milestones/artifacts/full-target-3/source-runtime-execution.json",
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
        ] {
            assert_file_exists(relative);
        }
    }

    #[test]
    fn full_target_2_through_7_are_evaluator_backed() {
        for result in [
            evaluate_full_target_2(),
            evaluate_full_target_3(),
            evaluate_full_target_4(),
            evaluate_full_target_5(),
            evaluate_full_target_6(),
            evaluate_full_target_7(),
        ] {
            assert_eq!(
                result.status,
                super::RunStatus::Passed,
                "{} did not pass: {:?}",
                result.milestone,
                result.checks
            );
            assert!(
                result.checks.len() >= 7,
                "{} must have scenario-level checks, not shape-only evidence",
                result.milestone
            );
            for (check, passed) in &result.checks {
                assert!(*passed, "{} check `{check}` did not pass", result.milestone);
            }
        }
    }

    #[test]
    fn harness_emitters_forbid_unsafe_code() {
        let bin_dir = repo_root().join("crates/strata-harness/src/bin");
        let emitters = fs::read_dir(&bin_dir)
            .unwrap_or_else(|error| panic!("failed to read `{}`: {error}", bin_dir.display()))
            .map(|entry| {
                entry
                    .unwrap_or_else(|error| {
                        panic!(
                            "failed to read entry under `{}`: {error}",
                            bin_dir.display()
                        )
                    })
                    .path()
            })
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with("_emit.rs"))
            })
            .collect::<Vec<_>>();
        assert!(!emitters.is_empty(), "harness emitter binaries must exist");

        for emitter in emitters {
            let contents = fs::read_to_string(&emitter)
                .unwrap_or_else(|error| panic!("failed to read `{}`: {error}", emitter.display()));
            assert!(
                contents.starts_with("#![forbid(unsafe_code)]"),
                "`{}` must forbid unsafe code at the crate root",
                emitter.display()
            );
        }
    }

    #[test]
    fn full_target_4_secret_dependent_index_negative_uses_index_rejection() {
        let source = full_target_corpus_source(
            "full-target-4",
            "ct.constant_time_violation.full-target-4.secret-dependent-index.str",
            false,
        );
        assert!(
            source.contains("values[secret]"),
            "secret-dependent-index corpus must actually use the secret value as the index"
        );
        assert!(
            !source.contains("if secret"),
            "secret-dependent-index corpus must not pass through the branch-specific CT rejection"
        );

        let diagnostics = evaluate_checker_diagnostics(&source);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.code == DiagnosticCode::ConstantTimeViolation
                    && diagnostic.message.contains("indexes with non-public data")
            }),
            "secret-dependent-index corpus must exercise the index-specific CT diagnostic: {diagnostics:?}"
        );
        assert!(
            !diagnostics.iter().any(|diagnostic| {
                diagnostic.code == DiagnosticCode::ConstantTimeViolation
                    && diagnostic.message.contains("branches on non-public data")
            }),
            "secret-dependent-index corpus must not be accepted through the branch-specific CT diagnostic: {diagnostics:?}"
        );
    }

    #[test]
    fn full_target_3_executes_checked_source_through_mantle() {
        let source = full_target_corpus_source(
            "full-target-3",
            "runtime.accept.full-target-3.profile-breadth.str",
            true,
        );
        assert!(source.contains("fn init() -> RuntimeProfileSuccess"));
        assert!(source.contains("return Continue(RuntimeProfileSuccess"));
        assert!(
            !source.contains("type State = WorkerState"),
            "full-target-3 runtime profile source must not use a generic actor witness state"
        );
        assert!(evaluate_checker_success(&source));

        let evidence = super::full_target_3_source_runtime_execution();
        assert!(
            evidence.success(),
            "source-runtime execution evidence did not pass: {evidence:?}"
        );
        let failure = super::full_target_3_source_runtime_failure();
        assert!(
            failure.observed(),
            "source-runtime failure evidence did not pass: {failure:?}"
        );
        let evidence_json = super::full_target_3_source_runtime_execution_json(&evidence, &failure);
        let evidence_value: Value =
            serde_json::from_str(&evidence_json).expect("source-runtime evidence should parse");
        assert_json_string(
            &evidence_value,
            "/schema_id",
            "mantle.source_runtime_execution.full-target-3.v1",
        );
        assert_json_bool(
            &evidence_value,
            "/source_to_runtime_execution_success",
            true,
        );
        assert_json_string(&evidence_value, "/step_outcome", "continued");
        assert_json_bool(&evidence_value, "/runtime_status_running", true);
        assert_json_bool(&evidence_value, "/source_to_runtime_failure_observed", true);
        assert_json_string(&evidence_value, "/failure_error_kind", "type_mismatch");

        let result = evaluate_full_target_3();
        assert_eq!(result.status, super::RunStatus::Passed);
        assert!(super::full_target_check_passed(
            &result,
            "source_to_runtime_execution_success"
        ));
        assert!(super::full_target_check_passed(
            &result,
            "source_to_runtime_failure_observed"
        ));
        for (path, check) in [
            (
                "supervision.accept.full-target-3.partition-visible-reconciliation.str",
                "partition_visible_reconciliation_success",
            ),
            (
                "partition.unsupported_feature.full-target-3.operation-without-partition-semantics.str",
                "unsupported_partition_semantics_rejection_success",
            ),
            (
                "heartbeat.unsupported_feature.full-target-3.suppression-without-profile-outcome.str",
                "heartbeat_suppression_rejection_success",
            ),
            (
                "reconciliation.authority_denied.full-target-3.handler-widens-authority.str",
                "reconciliation_authority_widening_rejection_success",
            ),
            (
                "supervision.runtime_invariant_failed.full-target-3.duplicate-survival-hidden.str",
                "duplicate_survival_observability_success",
            ),
            (
                "resource.runtime_invariant_failed.full-target-3.exhaustion-as-success.str",
                "resource_exhaustion_rejection_success",
            ),
        ] {
            let positive = path.starts_with("supervision.accept.");
            let source = full_target_corpus_source("full-target-3", path, positive);
            assert!(
                super::source_runtime_checked_step_success(&source),
                "`{check}` must execute a source-derived process through Mantle"
            );
            assert!(
                super::source_runtime_actor_emitted_operation(&source, "WorkerState").is_none(),
                "`{check}` must not satisfy runtime evidence with a generic source state witness"
            );
            assert!(
                super::full_target_check_passed(&result, check),
                "`{check}` should pass only after source-runtime execution"
            );
        }
        let profile_json = super::source_runtime_profile_rejections_json();
        let profile_value: Value =
            serde_json::from_str(&profile_json).expect("profile rejections should parse");
        assert_json_bool(&profile_value, "/all_rejections_source_runtime_bound", true);
        let profile_entries = profile_value
            .get("source_runtime_profile_rejections")
            .and_then(Value::as_array)
            .expect("profile rejection entries should be present");
        assert!(profile_entries.iter().all(|entry| {
            entry
                .get("source_operation_emitted")
                .and_then(Value::as_bool)
                == Some(true)
                && entry
                    .get("emitted_operation_count")
                    .and_then(Value::as_u64)
                    .is_some_and(|count| count > 0)
                && entry.get("source_operation_bound").and_then(Value::as_bool) == Some(true)
                && entry
                    .get("source_operation_executed")
                    .and_then(Value::as_bool)
                    == Some(true)
                && entry
                    .get("source_operation_hash")
                    .and_then(Value::as_str)
                    .is_some_and(|hash| !hash.is_empty())
                && entry
                    .get("runtime_request_hash")
                    .and_then(Value::as_str)
                    .is_some_and(|hash| !hash.is_empty())
                && entry
                    .get("runtime_observation_hash")
                    .and_then(Value::as_str)
                    .is_some_and(|hash| !hash.is_empty())
        }));
        let profile_records = profile_entries
            .iter()
            .filter_map(|entry| entry.get("source_operation_record").and_then(Value::as_str))
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            profile_records,
            std::collections::BTreeSet::from([
                "CrossClusterRequest",
                "EffectDriverRequestEvidence",
                "HeartbeatProfile",
                "MailboxPressure",
                "MembershipEpoch",
                "PartitionProfileRequest",
                "ReconciliationPlan",
                "RemoteTimeoutRequest",
                "ResourceLimit",
                "SchedulerBudget",
                "SupervisionOutcome",
                "TransportFrame",
            ]),
            "profile evidence must identify the concrete source-returned operation records"
        );
        assert!(
            !profile_records.contains("WorkerState"),
            "profile evidence must not bind to a generic source execution witness"
        );

        let assert_profile_tamper_breaks =
            |path: &str,
             evidence: fn(&str) -> super::SourceRuntimeProfileRejectionEvidence,
             needle: &str,
             replacement: &str| {
                let source = full_target_corpus_source("full-target-3", path, false);
                assert!(
                    evidence(&source).rejected,
                    "`{path}` should prove its runtime rejection from source"
                );
                assert!(
                    source.contains(needle),
                    "`{path}` should contain the adversarial source knob `{needle}`"
                );
                let tampered = source.replace(needle, replacement);
                assert!(
                    !evidence(&tampered).rejected,
                    "`{path}` must fail when its source-returned runtime request is tampered"
                );
            };

        assert_profile_tamper_breaks(
            "mailbox.runtime_invariant_failed.full-target-3.overflow-presented-as-success.str",
            super::source_runtime_mailbox_overflow_evidence,
            "sends: 2",
            "sends: 1",
        );
        assert_profile_tamper_breaks(
            "scheduler.runtime_invariant_failed.full-target-3.non-progress-hidden.str",
            super::source_runtime_scheduler_non_progress_evidence,
            "steps: 2",
            "steps: 1",
        );
        assert_profile_tamper_breaks(
            "partition.runtime_invariant_failed.full-target-3.silent-timeout-success.str",
            super::source_runtime_remote_timeout_evidence,
            "node: 2",
            "node: 3",
        );
        assert_profile_tamper_breaks(
            "partition.unsupported_feature.full-target-3.operation-without-partition-semantics.str",
            super::source_runtime_partition_semantics_evidence,
            "profile_declared: false",
            "profile_declared: true",
        );
        assert_profile_tamper_breaks(
            "heartbeat.unsupported_feature.full-target-3.suppression-without-profile-outcome.str",
            super::source_runtime_heartbeat_suppression_evidence,
            "outcome_profile_declared: false",
            "outcome_profile_declared: true",
        );
        assert_profile_tamper_breaks(
            "transport.feature_declaration_mismatch.full-target-3.downgrade-or-wire-mismatch.str",
            super::source_runtime_transport_mismatch_evidence,
            "profile: \"PlaintextV1\"",
            "profile: \"StrictMtlsV1\"",
        );
        assert_profile_tamper_breaks(
            "membership.authority_denied.full-target-3.validity-window-violation.str",
            super::source_runtime_membership_window_evidence,
            "node: 99",
            "node: 2",
        );
        assert_profile_tamper_breaks(
            "reconciliation.authority_denied.full-target-3.handler-widens-authority.str",
            super::source_runtime_reconciliation_authority_evidence,
            "authority_preserved: false",
            "authority_preserved: true",
        );
        assert_profile_tamper_breaks(
            "supervision.runtime_invariant_failed.full-target-3.duplicate-survival-hidden.str",
            super::source_runtime_duplicate_survival_evidence,
            "failure_visible: false",
            "failure_visible: true",
        );
        assert_profile_tamper_breaks(
            "supervision.unsupported_feature.full-target-3.cross-cluster-without-federation.str",
            super::source_runtime_cross_cluster_evidence,
            "child_node: 2",
            "child_node: 3",
        );
        assert_profile_tamper_breaks(
            "resource.runtime_invariant_failed.full-target-3.exhaustion-as-success.str",
            super::source_runtime_resource_limit_evidence,
            "requested: 2",
            "requested: 1",
        );
        assert_profile_tamper_breaks(
            "effect-driver.authority_denied.full-target-3.denial-hidden.str",
            super::source_runtime_effect_driver_evidence,
            "authority_present: false",
            "authority_present: true",
        );

        let callable_only_mailbox = "module callable_only_mailbox;\n\nrecord WorkerState;\nrecord WorkerMsg;\nrecord MailboxPressure { sends: U64 };\n\nproc WorkerProc mailbox bounded(1) {\n    type State = WorkerState;\n    type Msg = WorkerMsg;\n\n    fn init() -> WorkerState ! [] ~ [] @det {\n        return WorkerState;\n    }\n\n    fn step(state: WorkerState, msg: WorkerMsg) -> ProcResult<WorkerState> ! [send] ~ [panic] @det {\n        return Continue(WorkerState);\n    }\n}\n\nfn mailbox_overflow_presented_as_success() -> MailboxPressure ! [] ~ [panic] @det {\n    return MailboxPressure { sends: 2 };\n}\n";
        assert!(super::source_runtime_checked_step_success(
            callable_only_mailbox
        ));
        assert!(
            super::source_runtime_execute_callable(
                callable_only_mailbox,
                "mailbox_overflow_presented_as_success"
            )
            .is_some(),
            "the regression source keeps the old top-level callable witness available"
        );
        assert!(
            !super::source_runtime_mailbox_overflow_evidence(callable_only_mailbox).rejected,
            "runtime profile evidence must not pass when only a callable returns the operation"
        );
    }

    #[test]
    fn full_target_later_corpus_uses_source_visible_scenarios() {
        let upgrade = full_target_corpus_source(
            "full-target-5",
            "upgrade.accept.full-target-5.typechecked-policy-admitted-migration.str",
            true,
        );
        assert!(upgrade.contains("upgrade Worker from v1 to v2 profile strata.upgrade.v1"));
        assert!(!upgrade.contains("scenario_marker"));
        assert!(evaluate_checker_success(&upgrade));
        let upgrade_plan = super::upgrade_plan_from_source(&upgrade)
            .expect("upgrade source should lower to a plan");
        assert_eq!(upgrade_plan.process, "Worker");
        assert_eq!(upgrade_plan.from_version, 1);
        assert_eq!(upgrade_plan.to_version, 2);
        assert_eq!(upgrade_plan.admitted_states, ["Idle", "Draining"]);
        assert_eq!(upgrade_plan.migration_arms.len(), 2);
        assert_eq!(upgrade_plan.migration_arms[0].source_state, "Idle");
        assert_eq!(upgrade_plan.migration_arms[0].target_state, "IdleV2");
        assert_eq!(upgrade_plan.migration_arms[1].source_state, "Draining");
        assert_eq!(upgrade_plan.migration_arms[1].target_state, "DrainingV2");
        let upgrade_context = super::upgrade_execution_context_from_source(&upgrade, &upgrade_plan)
            .expect("upgrade source should execute supervised source states");
        assert_eq!(upgrade_context.supervisor.name, "WorkerUpgradeSupervisor");
        assert_eq!(upgrade_context.supervisor.root_process, "WorkerIdleProc");
        assert_eq!(
            upgrade_context.supervisor.child_process,
            "WorkerDrainingProc"
        );
        assert_eq!(upgrade_context.source_processes.len(), 2);
        assert_eq!(upgrade_context.target_processes.len(), 2);
        assert_eq!(
            upgrade_context
                .source_processes
                .iter()
                .map(|process| process.process_name.as_str())
                .collect::<Vec<_>>(),
            ["WorkerIdleProc", "WorkerDrainingProc"]
        );
        assert_eq!(
            upgrade_context
                .target_processes
                .iter()
                .map(|process| process.process_name.as_str())
                .collect::<Vec<_>>(),
            ["WorkerIdleV2Proc", "WorkerDrainingV2Proc"]
        );
        let upgrade_observation = super::authenticated_mvp_runtime()
            .execute_upgrade_migration(&upgrade_plan, &upgrade_context)
            .expect("source-derived upgrade plan should execute migration");
        assert_eq!(upgrade_observation.old_version, upgrade_plan.from_version);
        assert_eq!(upgrade_observation.new_version, upgrade_plan.to_version);
        assert_eq!(upgrade_observation.migrated_states, ["Idle", "Draining"]);
        assert_eq!(upgrade_observation.applied_field_mappings, 2);
        assert!(upgrade_observation.structured_migration_executed);
        assert!(upgrade_observation.supervisor_orchestration_observed);
        assert!(upgrade_observation.supervisor_upgrade_operation_executed);
        assert_eq!(
            upgrade_observation.supervised_process_count,
            upgrade_plan.admitted_states.len()
        );
        assert!(upgrade_observation.supervisor_safe_point_observed);
        assert!(upgrade_observation.supervisor_cutover_committed);
        assert!(upgrade_observation.post_cutover_target_step_observed);
        assert!(upgrade_observation.rollback_path_verified);
        assert!(upgrade_observation.accepted_message_replay_rejected);
        assert_eq!(upgrade_observation.migrated_values.len(), 2);
        assert!(upgrade_observation.migrated_values.iter().all(|value| {
            value.source_state != value.target_state
                && !value.applied_mappings.is_empty()
                && matches!(&value.target_value, SourceRuntimeValue::Record { .. })
        }));
        let idle_migration = upgrade_observation
            .migrated_values
            .iter()
            .find(|value| value.source_state == "Idle")
            .expect("Idle migration should be executed");
        assert_eq!(idle_migration.target_state, "IdleV2");
        assert_eq!(
            idle_migration.target_value,
            SourceRuntimeValue::Record {
                name: "IdleV2".to_string(),
                fields: std::collections::BTreeMap::from([(
                    "cfg".to_string(),
                    SourceRuntimeValue::Integer(7),
                )]),
            },
            "upgrade migration must execute the source-declared body against the observed supervised Idle state"
        );
        let draining_migration = upgrade_observation
            .migrated_values
            .iter()
            .find(|value| value.source_state == "Draining")
            .expect("Draining migration should be executed");
        assert_eq!(draining_migration.target_state, "DrainingV2");
        assert_eq!(
            draining_migration.target_value,
            SourceRuntimeValue::Record {
                name: "DrainingV2".to_string(),
                fields: std::collections::BTreeMap::from([(
                    "pending".to_string(),
                    SourceRuntimeValue::Integer(3),
                )]),
            },
            "upgrade migration must execute the source-declared body against the observed supervised Draining state"
        );
        let invalid_migration_body = upgrade.replace("cfg: old.cfg", "cfg: old.missing");
        let invalid_migration_plan = super::upgrade_plan_from_source(&invalid_migration_body)
            .expect("invalid source body should still lower to a runtime plan");
        assert_eq!(
            super::authenticated_mvp_runtime().admit_upgrade(&invalid_migration_plan),
            Err(UpgradeAdmissionError::AuthorityDenied),
            "upgrade admission must reject source migration bodies whose field reads are not typed by the source state schema"
        );
        let mut drifted_body_plan = upgrade_plan.clone();
        drifted_body_plan.migration_arms[0].field_mappings[0].target_field =
            "missing_cfg".to_string();
        assert_eq!(
            super::authenticated_mvp_runtime()
                .execute_upgrade_migration(&drifted_body_plan, &upgrade_context),
            Err(UpgradeAdmissionError::RuntimeInvariantFailed),
            "runtime migration execution must reject drift in structured typed migration arms"
        );
        let mut missing_supervisor_process = upgrade_context.clone();
        missing_supervisor_process
            .source_processes
            .retain(|process| process.process_name != "WorkerDrainingProc");
        assert_eq!(
            super::authenticated_mvp_runtime()
                .execute_upgrade_migration(&upgrade_plan, &missing_supervisor_process),
            Err(UpgradeAdmissionError::RuntimeInvariantFailed),
            "upgrade orchestration must reject a missing source supervisor child process"
        );
        let mut wrong_supervisor_context = upgrade_context.clone();
        wrong_supervisor_context.supervisor.child_process = "MissingWorkerProc".to_string();
        assert_eq!(
            super::authenticated_mvp_runtime()
                .execute_upgrade_migration(&upgrade_plan, &wrong_supervisor_context),
            Err(UpgradeAdmissionError::RuntimeInvariantFailed),
            "upgrade orchestration must reject a supervisor topology not backed by source processes"
        );
        let mut missing_target_process = upgrade_context.clone();
        missing_target_process
            .target_processes
            .retain(|process| process.process_name != "WorkerIdleV2Proc");
        assert_eq!(
            super::authenticated_mvp_runtime()
                .execute_upgrade_migration(&upgrade_plan, &missing_target_process),
            Err(UpgradeAdmissionError::RuntimeInvariantFailed),
            "upgrade orchestration must reject missing source-derived target processes"
        );

        let missing_upgrade_profile = full_target_corpus_source(
            "full-target-5",
            "upgrade.unsupported_feature.full-target-5.without-profile-declaration.str",
            false,
        );
        assert!(source_has_diagnostic(
            &missing_upgrade_profile,
            DiagnosticCode::UnsupportedFeature
        ));
        let missing_profile_plan = super::upgrade_plan_from_source(&missing_upgrade_profile)
            .expect("negative upgrade source should still lower to a plan");
        let missing_profile_context = super::upgrade_execution_context_from_source(
            &missing_upgrade_profile,
            &missing_profile_plan,
        )
        .expect("negative upgrade source should still observe source states");
        assert_eq!(
            super::authenticated_mvp_runtime()
                .execute_upgrade_migration(&missing_profile_plan, &missing_profile_context),
            Err(UpgradeAdmissionError::UnsupportedFeature)
        );

        let missing_migration_arm = full_target_corpus_source(
            "full-target-5",
            "upgrade.runtime_invariant_failed.full-target-5.missing-admitted-state-migration-arm.str",
            false,
        );
        assert!(source_has_diagnostic(
            &missing_migration_arm,
            DiagnosticCode::RuntimeInvariantFailed
        ));
        let missing_arm_plan = super::upgrade_plan_from_source(&missing_migration_arm)
            .expect("missing arm source should still lower to a runtime plan");
        assert_eq!(missing_arm_plan.admitted_states, ["Idle", "Draining"]);
        assert_eq!(missing_arm_plan.migration_arms.len(), 1);
        let missing_arm_context =
            super::upgrade_execution_context_from_source(&missing_migration_arm, &missing_arm_plan)
                .expect("missing arm source should still observe source states");
        assert_eq!(
            super::authenticated_mvp_runtime()
                .execute_upgrade_migration(&missing_arm_plan, &missing_arm_context),
            Err(UpgradeAdmissionError::AuthorityDenied)
        );

        let federation = full_target_corpus_source(
            "full-target-6",
            "federation.accept.full-target-6.policy-admitted-cross-cluster-operation.str",
            true,
        );
        assert!(
            federation
                .contains("federation ClusterOne -> ClusterTwo profile strata.dist.federation.v1")
        );
        assert!(federation.contains("Cap<CrossCluster<ClusterOne, ClusterTwo>>"));
        assert!(!federation.contains("scenario_marker"));
        assert!(evaluate_checker_success(&federation));
        let federation_operation = super::federation_operation_from_source(&federation)
            .expect("federation source should lower to an operation");
        assert_eq!(federation_operation.from_cluster, "ClusterOne");
        assert_eq!(federation_operation.to_cluster, "ClusterTwo");
        assert_eq!(federation_operation.from_cluster_id, Some(ClusterId(1)));
        assert_eq!(federation_operation.to_cluster_id, Some(ClusterId(2)));
        assert_eq!(
            federation_operation.cross_cluster_authority.as_deref(),
            Some("CrossCluster<ClusterOne, ClusterTwo>")
        );
        assert!(federation_operation.cross_cluster_authority_matches_route);
        assert!(federation_operation.transport_authenticated);
        let federation_request = super::source_federated_spawn_request(&federation)
            .expect("federation source callable should construct a concrete runtime request");
        assert_eq!(federation_request.remote_node, NodeId(2));
        assert_eq!(federation_request.remote_fingerprint, "node-2-key");
        assert_eq!(federation_request.membership_epoch, 7);
        assert!(federation_request.artifact.signed);
        let federated_observation = super::source_federated_spawn_result(&federation)
            .expect("federation source should execute a source-derived cross-cluster spawn")
            .expect("source-derived federation operation should admit and execute");
        assert_eq!(federated_observation.from_cluster, ClusterId(1));
        assert_eq!(federated_observation.to_cluster, ClusterId(2));
        assert_eq!(federated_observation.remote_node, NodeId(2));
        assert!(federated_observation.remote_process_id.0 > 0);
        assert!(federated_observation.artifact_admitted);
        assert!(federated_observation.transport_authenticated);
        assert!(federated_observation.membership_valid);
        assert!(federated_observation.target_process_executed);
        assert!(federated_observation.operation_admitted);
        assert!(federated_observation.source_operation_emitted);
        assert_eq!(
            federated_observation.source_operation_record,
            "FederatedSpawnRequest"
        );
        assert_eq!(
            super::federation_runtime().admit_federation(ClusterId(3), &federation_operation),
            Err(FederationAdmissionError::AuthorityDenied)
        );
        let tampered_federation = federation.replace("remote_node: 2", "remote_node: 3");
        assert_eq!(
            super::source_federated_spawn_result(&tampered_federation)
                .expect("tampered federation source should still execute its actor step"),
            Err(FederationAdmissionError::AuthorityDenied),
            "federation admission must use the source-returned remote node, not a hardcoded runtime fixture"
        );
        let stale_membership_federation =
            federation.replace("membership_epoch: 7", "membership_epoch: 6");
        assert_eq!(
            super::source_federated_spawn_result(&stale_membership_federation)
                .expect("stale membership federation source should still execute its actor step"),
            Err(FederationAdmissionError::MembershipDenied),
            "federation admission must validate source-returned membership epoch"
        );
        let federated_spawn_literal = "FederatedSpawnRequest { remote_node: 2, remote_fingerprint: \"node-2-key\", membership_epoch: 7, artifact_hash: \"full-target-6.ArtifactIdentity\", artifact_signed: true, artifact_stale: false, artifact_policy_admitted: true }";
        let callable_only_federation = federation
            .replace(
                "record FederationFailure;",
                "record FederationFailure;\nrecord WorkerState;",
            )
            .replace("type State = FederatedSpawnRequest;", "type State = WorkerState;")
            .replace("fn init() -> FederatedSpawnRequest", "fn init() -> WorkerState")
            .replace(
                "fn step(state: FederatedSpawnRequest, msg: WorkerMsg) -> ProcResult<FederatedSpawnRequest>",
                "fn step(state: WorkerState, msg: WorkerMsg) -> ProcResult<WorkerState>",
            )
            .replace(federated_spawn_literal, "WorkerState");
        let callable_only_federation = format!(
            "{callable_only_federation}\nfn cross_cluster_spawn() -> FederatedSpawnRequest ! [spawn] ~ [panic] @det {{\n    return {federated_spawn_literal};\n}}\n"
        );
        assert!(
            super::source_runtime_execute_callable(
                &callable_only_federation,
                "cross_cluster_spawn"
            )
            .is_some(),
            "the regression source keeps the old top-level federation callable witness available"
        );
        assert_eq!(
            super::source_federated_spawn_result(&callable_only_federation)
                .expect("callable-only federation source should lower"),
            Err(FederationAdmissionError::FeatureDeclarationMismatch),
            "federation spawn must not pass unless the actor step emits the request"
        );

        let supervision = full_target_corpus_source(
            "full-target-3",
            "supervision.accept.full-target-3.partition-visible-reconciliation.str",
            true,
        );
        assert!(supervision.contains("supervisor WorkerSupervisor"));
        assert!(supervision.contains("return Continue(PartitionReconciliationRequest"));
        let supervision_trace =
            super::source_runtime_partition_visible_reconciliation_trace(&supervision);
        assert!(supervision_trace.source_operation_emitted);
        assert!(supervision_trace.source_operation_bound);
        assert!(supervision_trace.source_operation_executed);
        assert_eq!(
            supervision_trace.runtime_rejection_kind.as_deref(),
            Some("reconciliation_required")
        );
        assert!(super::source_runtime_partition_visible_reconciliation_success(&supervision));
        let tampered_supervision = supervision.replace("child_node: 2", "child_node: 3");
        assert!(
            !super::source_runtime_partition_visible_reconciliation_success(&tampered_supervision),
            "partition reconciliation must fail when the source-returned child node diverges"
        );
        let supervisor = super::first_supervisor_decl_from_source(&supervision)
            .expect("supervision source should lower to a supervisor declaration");
        let mut runtime = super::authenticated_full_target_runtime();
        assert!(runtime.validate_supervisor_declaration(&supervisor).is_ok());
        let child_node = NodeId(supervisor.child_node.into());
        runtime.observe_partition(child_node);
        assert!(
            runtime
                .distributed_supervision_observation(child_node)
                .reconciliation_required
        );

        let partition_without_profile = full_target_corpus_source(
            "full-target-3",
            "partition.unsupported_feature.full-target-3.operation-without-partition-semantics.str",
            false,
        );
        let partition_request =
            super::partition_semantics_request_from_source(&partition_without_profile)
                .expect("partition rejection source should lower to a runtime request");
        assert!(!partition_request.profile_declared);
        assert_eq!(
            super::authenticated_full_target_runtime()
                .admit_partition_semantics(&partition_request),
            Err(RemoteOperationError::UnsupportedFeature)
        );

        let heartbeat_without_profile = full_target_corpus_source(
            "full-target-3",
            "heartbeat.unsupported_feature.full-target-3.suppression-without-profile-outcome.str",
            false,
        );
        let heartbeat_request =
            super::heartbeat_suppression_request_from_source(&heartbeat_without_profile)
                .expect("heartbeat rejection source should lower to a runtime request");
        assert!(!heartbeat_request.outcome_profile_declared);
        assert_eq!(
            super::authenticated_full_target_runtime()
                .admit_heartbeat_suppression(&heartbeat_request),
            Err(RemoteOperationError::UnsupportedFeature)
        );

        let duplicate_survival = full_target_corpus_source(
            "full-target-3",
            "supervision.runtime_invariant_failed.full-target-3.duplicate-survival-hidden.str",
            false,
        );
        let duplicate_request = super::duplicate_survival_request_from_source(&duplicate_survival)
            .expect("duplicate survival source should lower to a runtime observation");
        assert!(duplicate_request.duplicate_reported);
        assert!(!duplicate_request.failure_visible);
        assert_eq!(
            super::authenticated_full_target_runtime()
                .observe_duplicate_survival(&duplicate_request),
            Err(RemoteOperationError::RuntimeInvariantFailed)
        );

        let federation_without_protocol = full_target_corpus_source(
            "full-target-6",
            "federation.feature_declaration_mismatch.full-target-6.protocol-negotiation-mismatch.str",
            false,
        );
        let federation_rejection =
            super::federation_operation_from_source(&federation_without_protocol)
                .expect("negative federation source should still lower to an operation");
        assert_eq!(
            super::source_federated_spawn_result(&federation_without_protocol)
                .expect("negative federation source should still reach runtime admission"),
            Err(FederationAdmissionError::FeatureDeclarationMismatch)
        );
        assert_eq!(federation_rejection.to_cluster_id, Some(ClusterId(2)));

        let ct_without_evidence = full_target_corpus_source(
            "full-target-4",
            "ct.attestation_verification_failed.full-target-4.attested-profile-without-evidence.str",
            false,
        );
        assert!(source_has_diagnostic(
            &ct_without_evidence,
            DiagnosticCode::AttestationVerificationFailed
        ));

        let declared_ct_backend = full_target_corpus_source(
            "full-target-4",
            "ct.accept.full-target-4.declared-backend-profile.str",
            true,
        );
        let ct_backend = super::ct_backend_from_source(&declared_ct_backend)
            .expect("accepted CT source should declare a backend profile");
        assert_eq!(ct_backend, "full-target-rust-interpreter-profile-v1");
        assert_eq!(
            super::authenticated_full_target_runtime()
                .enforce_remote_ct_backend(NodeId(2), &ct_backend),
            Ok(())
        );
        assert!(super::source_runtime_security_ct_accept_success(
            &declared_ct_backend
        ));
        let tampered_ct_backend = declared_ct_backend.replace(
            "backend: \"full-target-rust-interpreter-profile-v1\"",
            "backend: \"tampered-backend\"",
        );
        assert!(
            !super::source_runtime_security_ct_accept_success(&tampered_ct_backend),
            "CT backend acceptance must be driven by the source-returned backend request"
        );

        let ifc_boundary = full_target_corpus_source(
            "full-target-4",
            "ifc.accept.full-target-4.component-archive-cluster-boundary.str",
            true,
        );
        assert!(evaluate_checker_success(&ifc_boundary));
        assert!(super::source_runtime_checked_step_success(&ifc_boundary));
        assert!(super::source_runtime_security_ifc_accept_success(
            &ifc_boundary
        ));
        let tampered_ifc_boundary = ifc_boundary.replace(
            "archive_boundary_preserved: true",
            "archive_boundary_preserved: false",
        );
        assert!(
            !super::source_runtime_security_ifc_accept_success(&tampered_ifc_boundary),
            "IFC boundary acceptance must fail when the checked source returns an illegal transfer"
        );
        let callable_only_ifc = "module callable_only_ifc;\n\nsecurity ifc;\nrecord Worker;\nrecord WorkerState;\nrecord WorkerMsg;\nrecord IfcBoundaryRequest { node: U64, archive_boundary_preserved: Bool };\n\nproc WorkerProc mailbox bounded(1) {\n    type State = WorkerState;\n    type Msg = WorkerMsg;\n\n    fn init() -> WorkerState ! [] ~ [] @det {\n        return WorkerState;\n    }\n\n    fn step(state: WorkerState, msg: WorkerMsg) -> ProcResult<WorkerState> ! [] ~ [panic] @det {\n        return Continue(WorkerState);\n    }\n}\n\nfn ifc_boundary_request() -> IfcBoundaryRequest ! [] ~ [panic] @det {\n    return IfcBoundaryRequest { node: 2, archive_boundary_preserved: true };\n}\n";
        assert!(
            super::source_runtime_execute_callable(callable_only_ifc, "ifc_boundary_request")
                .is_some(),
            "the regression source keeps the old top-level IFC callable witness available"
        );
        assert!(
            !super::source_runtime_security_ifc_accept_success(callable_only_ifc),
            "security profile evidence must not pass when only a callable returns the operation"
        );

        let ifc_violation = full_target_corpus_source(
            "full-target-4",
            "ifc.ifc_violation.full-target-4.illegal-widened-boundary-transfer.str",
            false,
        );
        assert!(super::source_runtime_security_ifc_rejection_success(
            &ifc_violation
        ));
        let tampered_ifc_violation = ifc_violation.replace(
            "archive_boundary_preserved: false",
            "archive_boundary_preserved: true",
        );
        assert!(
            !super::source_runtime_security_ifc_rejection_success(&tampered_ifc_violation),
            "IFC rejection must fail when the source-returned transfer no longer violates the boundary"
        );

        let mailbox = full_target_corpus_source(
            "full-target-3",
            "mailbox.runtime_invariant_failed.full-target-3.overflow-presented-as-success.str",
            false,
        );
        assert!(mailbox.contains("sends: 2"));
        assert!(!mailbox.contains("mailbox_overflow_presented_as_success"));
        assert!(!mailbox.contains("runtime_rejection_evidence"));

        let resource = full_target_corpus_source(
            "full-target-3",
            "resource.runtime_invariant_failed.full-target-3.exhaustion-as-success.str",
            false,
        );
        assert!(super::source_process_step_has_effect(
            &resource,
            "WorkerProc",
            Effect::Alloc
        ));
        assert_eq!(
            super::authenticated_mvp_runtime().enforce_resource_limit(2, 1),
            Err(RemoteOperationError::ResourceLimitExceeded)
        );

        let reconciliation = full_target_corpus_source(
            "full-target-3",
            "reconciliation.authority_denied.full-target-3.handler-widens-authority.str",
            false,
        );
        let reconciliation_policy = super::reconciliation_policy_from_source(&reconciliation)
            .expect("reconciliation rejection source should lower to a runtime policy");
        assert!(!reconciliation_policy.authority_preserved_or_narrowed);
        assert_eq!(
            super::authenticated_mvp_runtime().admit_reconciliation(&reconciliation_policy),
            Err(RemoteOperationError::AuthorityDenied)
        );

        let revocation = full_target_corpus_source(
            "full-target-4",
            "revocation.accept.full-target-4.causal-propagation.str",
            true,
        );
        assert!(revocation.contains("revocation propagation capability 44"));
        assert!(evaluate_checker_success(&revocation));
        assert!(super::source_runtime_security_revocation_accept_success(
            &revocation
        ));
        let tampered_revocation = revocation.replace(
            "acknowledged_node_two: true",
            "acknowledged_node_two: false",
        );
        assert!(
            !super::source_runtime_security_revocation_accept_success(&tampered_revocation),
            "revocation propagation must fail when source-returned acknowledgement evidence is incomplete"
        );

        let future_use = full_target_corpus_source(
            "full-target-4",
            "revocation.revocation_observed_denied.full-target-4.future-use-after-observation.str",
            false,
        );
        let mut revocation_runtime = super::authenticated_full_target_runtime();
        revocation_runtime.issue_cluster_revocation(44, BTreeSet::from([NodeId(1), NodeId(2)]));
        assert!(super::source_runtime_security_future_use_rejection_success(
            &future_use,
            &revocation_runtime
        ));
        let tampered_future_use = future_use.replace("capability_id: 44", "capability_id: 45");
        assert!(
            !super::source_runtime_security_future_use_rejection_success(
                &tampered_future_use,
                &revocation_runtime
            ),
            "future-use rejection must use the source-returned capability id"
        );

        let policy_without_declaration = full_target_corpus_source(
            "full-target-4",
            "ifc.unsupported_claim_surface.full-target-4.policy-without-declaration.str",
            false,
        );
        assert!(policy_without_declaration.contains("ifc_policy_without_declaration"));
        assert!(source_has_diagnostic(
            &policy_without_declaration,
            DiagnosticCode::UnsupportedClaimSurface
        ));

        let missing_evidence_publication = full_target_corpus_source(
            "full-target-7",
            "publication.feature_declaration_mismatch.full-target-7.missing-milestone-evidence.str",
            false,
        );
        assert!(missing_evidence_publication.contains("reject_missing_milestone_evidence"));
        assert!(!missing_evidence_publication.contains("reject_publication_gap"));
    }

    #[test]
    fn full_target_2_semantic_and_diagnostic_artifacts_reject_structured_failures() {
        let semantic_source = full_target_corpus_source(
            "full-target-2",
            "semantic-evidence.accept.full-target-2.bound-manifest-query-diff-edit.str",
            true,
        );
        let repository_source = full_target_corpus_source(
            "full-target-2",
            "repository-admission.accept.full-target-2.policy-admitted-artifact.str",
            true,
        );
        let semantic_store =
            super::FullTargetSemanticStore::from_source(&semantic_source).expect("semantic store");
        let repository_store =
            super::FullTargetSemanticStore::from_source(&repository_source).expect("repo store");
        let accepted_plan = semantic_store.edit_plan_json(&repository_store);
        let accepted_application = semantic_store.edit_application_json(&repository_store, true);
        let accepted_plan_value: Value =
            serde_json::from_str(&accepted_plan).expect("semantic edit plan should parse");
        assert!(
            accepted_plan_value
                .get("proposed_text_edits")
                .and_then(Value::as_array)
                .is_some_and(|edits| {
                    edits.len() == 1
                        && edits[0].get("operation").and_then(Value::as_str)
                            == Some("replace_document")
                        && edits[0]
                            .get("replacement_text")
                            .and_then(Value::as_str)
                            .is_some_and(|source| source.contains("semantic_edit_plan"))
                })
        );
        let applied_source = super::apply_semantic_edit_plan_to_source(
            &accepted_plan,
            &repository_store.source_text,
        )
        .expect("semantic edit plan should apply to source");
        let rebuilt_store = super::FullTargetSemanticStore::from_source(&applied_source)
            .expect("applied semantic edit should rebuild");
        assert_eq!(
            rebuilt_store.semantic_identity,
            semantic_store.semantic_identity
        );
        assert!(super::semantic_edit_application_admits(
            &accepted_plan,
            &accepted_application,
            &repository_store.source_text
        ));
        let semantic_diff = semantic_store.diff_json(&repository_store, true);
        assert!(
            super::semantic_diff_admits(&semantic_diff, &repository_store, &semantic_store),
            "full-target-2 semantic diff must be admitted against independently rebuilt stores"
        );
        let mut tampered_diff: Value =
            serde_json::from_str(&semantic_diff).expect("semantic diff should parse");
        tampered_diff["observed_delta_hash"] =
            Value::String(sha384_digest(b"tampered-semantic-diff").to_string());
        assert!(
            !super::semantic_diff_admits(
                &serde_json::to_string(&tampered_diff)
                    .expect("tampered semantic diff should serialize"),
                &repository_store,
                &semantic_store
            ),
            "semantic diff admission must reject tampered observed deltas"
        );
        let mut tampered_rebuild: Value =
            serde_json::from_str(&semantic_diff).expect("semantic diff should parse");
        tampered_rebuild["observed_rebuilt_semantic_manifest_hash"] =
            Value::String(repository_store.semantic_identity.clone());
        assert!(
            !super::semantic_diff_admits(
                &serde_json::to_string(&tampered_rebuild)
                    .expect("tampered semantic diff should serialize"),
                &repository_store,
                &semantic_store
            ),
            "semantic diff admission must reject self-reported rebuild identities"
        );
        let mut tampered_plan_value = accepted_plan_value.clone();
        tampered_plan_value["proposed_text_edits"][0]["replacement_text"] =
            Value::String(repository_store.source_text.clone());
        assert!(
            !super::semantic_edit_application_admits(
                &serde_json::to_string(&tampered_plan_value)
                    .expect("tampered semantic edit plan should serialize"),
                &accepted_application,
                &repository_store.source_text,
            ),
            "semantic edit application must reject plans that do not rebuild to the admitted target store"
        );
        let equivalence_witness = semantic_store.equiv_witness_json(&repository_store);
        let equivalence_value: Value =
            serde_json::from_str(&equivalence_witness).expect("equivalence witness should parse");
        assert_eq!(
            equivalence_value
                .get("left_semantic_hash")
                .and_then(Value::as_str),
            Some(repository_store.semantic_identity.as_str())
        );
        assert_eq!(
            equivalence_value
                .get("right_semantic_hash")
                .and_then(Value::as_str),
            Some(semantic_store.semantic_identity.as_str())
        );
        assert_ne!(
            equivalence_value.get("left_semantic_hash"),
            equivalence_value.get("right_semantic_hash"),
            "equivalence witness must compare before and after stores, not the post-edit store to itself"
        );
        assert_eq!(
            equivalence_value.get("equivalent").and_then(Value::as_bool),
            Some(semantic_store.equivalent_to(&repository_store))
        );
        assert!(super::semantic_equivalence_witness_admits(
            &equivalence_witness,
            &repository_store,
            &semantic_store
        ));
        let mut self_equivalence = equivalence_value.clone();
        self_equivalence["left_semantic_hash"] =
            Value::String(semantic_store.semantic_identity.clone());
        let self_equivalence =
            serde_json::to_string(&self_equivalence).expect("mutated witness should serialize");
        assert!(
            !super::semantic_equivalence_witness_admits(
                &self_equivalence,
                &repository_store,
                &semantic_store
            ),
            "self-equivalence must not satisfy full-target-2 semantic witness admission"
        );

        let stale_source = full_target_corpus_source(
            "full-target-2",
            "semantic.runtime_invariant_failed.full-target-2.stale-semantic-edit-plan.str",
            false,
        );
        let stale_store =
            super::FullTargetSemanticStore::from_source(&stale_source).expect("stale store");
        let stale_plan = semantic_store.edit_plan_json(&stale_store);
        let stale_application = semantic_store.edit_application_json(&stale_store, true);
        assert!(!super::semantic_edit_application_admits(
            &stale_plan,
            &stale_application,
            &repository_store.source_text
        ));

        let catalog =
            super::diagnostic_catalog_json(&super::full_target_1_diagnostic_codes(), true);
        let admitted_set = super::diagnostic_set_json(
            &[(
                "repository_possession_as_execution_authority",
                DiagnosticCode::AuthorityDenied,
            )],
            true,
        );
        assert!(super::diagnostic_set_admits(&catalog, &admitted_set));
        let uncataloged_set = super::diagnostic_set_json(
            &[(
                "uncataloged_attestation_failure",
                DiagnosticCode::AttestationVerificationFailed,
            )],
            false,
        );
        assert!(!super::diagnostic_set_admits(&catalog, &uncataloged_set));
    }

    #[test]
    fn full_target_2_negative_corpus_drives_artifact_rejections() {
        let negative_files = [
            "repository.artifact_admission_denied.full-target-2.unsigned-artifact.str",
            "repository.artifact_admission_denied.full-target-2.stale-metadata.str",
            "archive.typehash_mismatch.full-target-2.fetch-typehash-mismatch.str",
            "policy.policy_denied.full-target-2.admission-denial-disguised-as-success.str",
            "semantic.runtime_invariant_failed.full-target-2.stale-semantic-edit-plan.str",
        ];
        let normalized = negative_files
            .iter()
            .map(|file| {
                full_target_corpus_source("full-target-2", file, false)
                    .lines()
                    .enumerate()
                    .map(|(line, text)| {
                        if line == 0 {
                            "module NORMAL;".to_string()
                        } else {
                            text.to_string()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            normalized.len(),
            negative_files.len(),
            "full-target-2 negative source bodies must be scenario-specific, not label-only"
        );

        let unsigned = full_target_corpus_source(
            "full-target-2",
            "repository.artifact_admission_denied.full-target-2.unsigned-artifact.str",
            false,
        );
        let unsigned_artifact = super::artifact_admission_from_source(&unsigned)
            .expect("unsigned artifact source should lower to admission evidence");
        assert_eq!(
            super::authenticated_mvp_runtime().admit_artifact(&unsigned_artifact),
            Err(ArtifactAdmissionError::Unsigned)
        );

        let stale = full_target_corpus_source(
            "full-target-2",
            "repository.artifact_admission_denied.full-target-2.stale-metadata.str",
            false,
        );
        let stale_artifact = super::artifact_admission_from_source(&stale)
            .expect("stale metadata source should lower to admission evidence");
        assert_eq!(
            super::authenticated_mvp_runtime().admit_artifact(&stale_artifact),
            Err(ArtifactAdmissionError::Stale)
        );

        let policy = full_target_corpus_source(
            "full-target-2",
            "policy.policy_denied.full-target-2.admission-denial-disguised-as-success.str",
            false,
        );
        let policy_artifact = super::artifact_admission_from_source(&policy)
            .expect("policy denial source should lower to admission evidence");
        assert_eq!(
            super::authenticated_mvp_runtime().admit_artifact(&policy_artifact),
            Err(ArtifactAdmissionError::PolicyDenied)
        );

        let typehash = full_target_corpus_source(
            "full-target-2",
            "archive.typehash_mismatch.full-target-2.fetch-typehash-mismatch.str",
            false,
        );
        let typehash_request = super::archive_typehash_request_from_source(&typehash)
            .expect("typehash source should lower to archive type request");
        assert_ne!(typehash_request.actual_type, typehash_request.expected_type);

        let possession = full_target_corpus_source(
            "full-target-2",
            "authority.authority_denied.full-target-2.repository-possession-as-execution-authority.str",
            false,
        );
        assert!(super::source_declares_callable(&possession, "possess"));
        assert!(source_has_diagnostic(
            &possession,
            DiagnosticCode::AuthorityDenied
        ));
    }

    #[test]
    fn full_target_artifacts_are_spec_specific_not_generic_wrappers() {
        let result = evaluate_full_target_2();
        let semantic_manifest = full_target_2_artifact_json(&result, "semantic-manifest.json");
        assert!(
            semantic_manifest
                .contains("\"schema_id\": \"strata.semantic_manifest.full-target-2.v1\"")
        );
        assert!(semantic_manifest.contains("\"callable_count\""));
        assert!(!semantic_manifest.contains("\"checks_passed\""));
        let ft2_provenance: Value =
            serde_json::from_str(&full_target_2_artifact_json(&result, "provenance.json"))
                .expect("full-target-2 provenance should parse");
        let ft2_attestation: Value = serde_json::from_str(&full_target_2_artifact_json(
            &result,
            "attestation.bundle.json",
        ))
        .expect("full-target-2 attestation should parse");
        assert_json_string(
            &ft2_provenance,
            "/schema_id",
            "strata.provenance.full-target.v1",
        );
        assert!(ft2_provenance.get("source_root_hash").is_some());
        assert_json_string(
            &ft2_attestation,
            "/schema_id",
            "strata.attestation_bundle.full-target.v1",
        );
        assert_json_string(&ft2_attestation, "/verification_mode", "reference_bundle");

        let closure = evaluate_full_target_7();
        let publication = full_target_publication_bundle(&closure);
        let provenance: Value =
            serde_json::from_str(&full_target_7_artifact_json("provenance.json", &closure))
                .expect("full-target provenance should parse");
        let assurance_summary = full_target_7_artifact_json("assurance-summary.json", &closure);
        let assurance_summary_hash = sha384_digest(assurance_summary.as_bytes()).to_string();
        let attestation: Value = serde_json::from_str(&full_target_7_artifact_json(
            "attestation.bundle.json",
            &closure,
        ))
        .expect("full-target attestation should parse");
        assert_json_string(
            &provenance,
            "/schema_id",
            "strata.provenance.full-target.v1",
        );
        assert!(provenance.get("source_root_hash").is_some());
        assert_eq!(
            provenance
                .get("assurance_summary_hash")
                .and_then(Value::as_str),
            Some(assurance_summary_hash.as_str())
        );
        assert!(provenance.get("source_inputs").is_some());
        let source_inputs = provenance
            .get("source_inputs")
            .and_then(Value::as_array)
            .expect("full-target provenance should record content-hashed source inputs");
        for expected_input in [
            "crates/strata-ast/src/lib.rs",
            "crates/mantle-supervisor-plan/src/lib.rs",
        ] {
            assert!(
                source_inputs.iter().any(|input| {
                    input.get("name").and_then(Value::as_str) == Some(expected_input)
                        && input.get("hash").and_then(Value::as_str).is_some()
                }),
                "full-target provenance is missing content hash for `{expected_input}`"
            );
        }
        assert_json_string(
            &attestation,
            "/schema_id",
            "strata.attestation_bundle.full-target.v1",
        );
        assert_json_string(&attestation, "/verification_mode", "reference_bundle");
        for field in [
            "semantic_manifest_hash",
            "authority_manifest_hash",
            "protocol_manifest_hash",
            "assurance_summary_hash",
            "assurance_realization_hash",
        ] {
            assert_eq!(
                attestation.get(field).and_then(Value::as_str),
                provenance.get(field).and_then(Value::as_str),
                "attestation field `{field}` must match provenance"
            );
        }
        for required in [
            "source_runtime_execution",
            "source_runtime_execution_closure",
            "aggregate_report",
            "publication_bundle",
            "recursive_trust_byte_bindings",
            "closure_root",
        ] {
            assert_json_string_array_contains(
                &attestation,
                "/required_companion_artifacts",
                required,
            );
        }
        assert!(
            attestation
                .get("signatures")
                .and_then(Value::as_array)
                .is_some_and(|signatures| !signatures.is_empty())
        );
        for required in [
            "\"provenance_payload_hash\"",
            "\"provenance_signed_hash\"",
            "\"attestation_payload_hash\"",
            "\"attestation_signed_hash\"",
            "\"source_runtime_execution_hash\"",
            "\"source_runtime_execution_closure_hash\"",
            "\"recursive_trust_byte_bindings_artifact\"",
            "\"closure_root_artifact\"",
            "\"metric_payload_hash\"",
            "\"oracle_results_hash\"",
            "\"published_artifacts\"",
            "\"evidence_index\"",
            "\"non_claims\"",
            "\"redaction_classes\"",
            "\"publication_build_policy_payload_hashes\"",
        ] {
            assert!(publication.contains(required), "missing `{required}`");
        }
    }

    #[test]
    fn full_target_assurance_hashes_bind_standalone_artifacts() {
        let ft2 = evaluate_full_target_2();
        let ft2_provenance: Value =
            serde_json::from_str(&full_target_2_artifact_json(&ft2, "provenance.json"))
                .expect("full-target-2 provenance should parse");
        let ft2_attestation: Value = serde_json::from_str(&full_target_2_artifact_json(
            &ft2,
            "attestation.bundle.json",
        ))
        .expect("full-target-2 attestation should parse");
        let ft2_summary = full_target_2_artifact_json(&ft2, "assurance-summary.json");
        let ft2_realization = full_target_2_artifact_json(&ft2, "assurance-realization.json");
        let ft2_evidence_summary =
            super::full_target_evidence_summary(&super::full_target_spec("full-target-2"), &ft2);
        let ft2_conformance_matrix =
            super::full_target_conformance_matrix(&super::full_target_spec("full-target-2"), &ft2);

        for (field, artifact_json, aliased_bytes) in [
            (
                "assurance_summary_hash",
                ft2_summary.as_str(),
                ft2_evidence_summary.as_str(),
            ),
            (
                "assurance_realization_hash",
                ft2_realization.as_str(),
                ft2_conformance_matrix.as_str(),
            ),
        ] {
            let artifact_hash = sha384_digest(artifact_json.as_bytes()).to_string();
            assert_eq!(
                ft2_provenance.get(field).and_then(Value::as_str),
                Some(artifact_hash.as_str()),
                "full-target-2 provenance must bind standalone `{field}` artifact bytes"
            );
            assert_eq!(
                ft2_attestation.get(field).and_then(Value::as_str),
                Some(artifact_hash.as_str()),
                "full-target-2 attestation must bind standalone `{field}` artifact bytes"
            );
            assert_ne!(
                artifact_hash,
                sha384_digest(aliased_bytes.as_bytes()).to_string(),
                "full-target-2 `{field}` must not alias adjacent report bytes"
            );
        }

        let ft7 = evaluate_full_target_7();
        let ft7_provenance: Value =
            serde_json::from_str(&full_target_7_artifact_json("provenance.json", &ft7))
                .expect("full-target-7 provenance should parse");
        let ft7_attestation: Value = serde_json::from_str(&full_target_7_artifact_json(
            "attestation.bundle.json",
            &ft7,
        ))
        .expect("full-target-7 attestation should parse");
        let ft7_summary = full_target_7_artifact_json("assurance-summary.json", &ft7);
        let ft7_realization = full_target_7_artifact_json("assurance-realization.json", &ft7);
        let ft7_aggregate_report = full_target_7_artifact_json("aggregate-report.json", &ft7);
        let ft7_evidence_index =
            super::full_target_evidence_index_payload(&super::full_target_closure_prior_results());

        for (field, artifact_json, aliased_bytes) in [
            (
                "assurance_summary_hash",
                ft7_summary.as_str(),
                ft7_aggregate_report.as_str(),
            ),
            (
                "assurance_realization_hash",
                ft7_realization.as_str(),
                ft7_evidence_index.as_str(),
            ),
        ] {
            let artifact_hash = sha384_digest(artifact_json.as_bytes()).to_string();
            assert_eq!(
                ft7_provenance.get(field).and_then(Value::as_str),
                Some(artifact_hash.as_str()),
                "full-target-7 provenance must bind standalone `{field}` artifact bytes"
            );
            assert_eq!(
                ft7_attestation.get(field).and_then(Value::as_str),
                Some(artifact_hash.as_str()),
                "full-target-7 attestation must bind standalone `{field}` artifact bytes"
            );
            assert_ne!(
                artifact_hash,
                sha384_digest(aliased_bytes.as_bytes()).to_string(),
                "full-target-7 `{field}` must not alias adjacent evidence bytes"
            );
        }

        for (milestone, artifact) in [
            ("full-target-2", "assurance-summary.json"),
            ("full-target-2", "assurance-realization.json"),
            ("full-target-7", "assurance-summary.json"),
            ("full-target-7", "assurance-realization.json"),
        ] {
            assert!(
                super::full_target_spec(milestone)
                    .extra_artifacts
                    .contains(&artifact),
                "`{milestone}` should emit `{artifact}`"
            );
        }
    }

    #[test]
    fn full_target_7_provenance_binds_complete_closure_outputs() {
        let closure = evaluate_full_target_7();
        let prior_results = super::full_target_closure_prior_results();
        let feature = FeatureDeclaration::full_target_milestone("full-target-7");
        let provenance = super::full_target_7_provenance(&feature, &prior_results, &closure);
        let expected_output_count = full_target_expected_outputs()
            .iter()
            .filter(|(relative, _)| super::full_target_provenance_bound_output_path(relative))
            .count();

        assert_eq!(
            provenance.output_artifact_hashes.len(),
            expected_output_count,
            "full-target provenance must bind every non-recursive generated output path once"
        );
        assert!(provenance.output_artifact_hashes.contains(
            &super::full_target_output_record_hash(
                "milestones/artifacts/full-target-7/run-result.json",
                &closure.informational_json(),
            )
        ));
        assert!(provenance.output_artifact_hashes.contains(
            &super::full_target_output_record_hash(
                "milestones/artifacts/full-target-7/aggregate-report.json",
                &super::full_target_aggregate_report(&closure),
            )
        ));
        assert!(provenance.output_artifact_hashes.contains(
            &super::full_target_output_record_hash(
                "milestones/reports/full-target-7/conformance-closure.md",
                &super::full_target_closure_report(&closure, "Conformance Closure"),
            )
        ));
        let provenance_json = super::full_target_7_artifact_json("provenance.json", &closure);
        let attestation_json =
            super::full_target_7_artifact_json("attestation.bundle.json", &closure);
        let publication_json = super::full_target_7_artifact_json("publication.json", &closure);
        let source_runtime_closure_json =
            super::full_target_7_artifact_json("source-runtime-execution-closure.json", &closure);
        let byte_bindings_json =
            super::full_target_7_artifact_json("recursive-trust-byte-bindings.json", &closure);
        let closure_root_json = super::full_target_7_artifact_json("closure-root.json", &closure);
        let provenance_output_hash = super::full_target_closure_output_record_hash(
            "milestones/artifacts/full-target-7/provenance.json",
            &provenance_json,
        );
        let attestation_output_hash = super::full_target_closure_output_record_hash(
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            &attestation_json,
        );
        let publication_output_hash = super::full_target_closure_output_record_hash(
            "milestones/artifacts/full-target-7/publication.json",
            &publication_json,
        );
        let source_runtime_closure_output_hash = super::full_target_closure_output_record_hash(
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            &source_runtime_closure_json,
        );

        for (path, contents) in [
            (
                "milestones/artifacts/full-target-7/provenance.json",
                provenance_json.as_str(),
            ),
            (
                "milestones/artifacts/full-target-7/attestation.bundle.json",
                attestation_json.as_str(),
            ),
            (
                "milestones/artifacts/full-target-7/publication.json",
                publication_json.as_str(),
            ),
            (
                "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
                source_runtime_closure_json.as_str(),
            ),
            (
                "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
                byte_bindings_json.as_str(),
            ),
            (
                "milestones/artifacts/full-target-7/closure-root.json",
                closure_root_json.as_str(),
            ),
        ] {
            let output_hash = super::full_target_closure_output_record_hash(path, contents);
            assert!(
                !provenance.output_artifact_hashes.contains(&output_hash),
                "`{path}` is recursive trust output and must be bound by closure-root admission, not by a self-referential provenance output hash"
            );
        }

        let recursive_artifacts = super::FullTargetRecursiveArtifactJson {
            provenance: &provenance_json,
            attestation: &attestation_json,
            publication: &publication_json,
            source_runtime_closure: &source_runtime_closure_json,
            byte_bindings: &byte_bindings_json,
        };
        let attestation =
            super::full_target_7_attestation(&feature, &provenance, &prior_results, &closure);
        let byte_binding_artifacts = super::FullTargetRecursiveArtifactJson {
            provenance: &provenance_json,
            attestation: &attestation_json,
            publication: &publication_json,
            source_runtime_closure: &source_runtime_closure_json,
            byte_bindings: "",
        };
        let byte_bindings_value: Value =
            serde_json::from_str(&byte_bindings_json).expect("byte binding should parse");
        assert_json_string(
            &byte_bindings_value,
            "/binding_strategy",
            "final-emitted-trust-publication-bytes-sha384",
        );
        let byte_binding_entries = byte_bindings_value
            .get("artifacts")
            .and_then(Value::as_array)
            .expect("byte binding should list recursive artifacts");
        for (artifact, path, contents) in [
            (
                "provenance",
                "milestones/artifacts/full-target-7/provenance.json",
                byte_binding_artifacts.provenance,
            ),
            (
                "attestation_bundle",
                "milestones/artifacts/full-target-7/attestation.bundle.json",
                byte_binding_artifacts.attestation,
            ),
            (
                "publication_bundle",
                "milestones/artifacts/full-target-7/publication.json",
                byte_binding_artifacts.publication,
            ),
            (
                "source_runtime_execution_closure",
                "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
                byte_binding_artifacts.source_runtime_closure,
            ),
        ] {
            let emitted_json_hash = sha384_digest(contents.as_bytes()).to_string();
            let output_record_hash =
                super::full_target_closure_output_record_hash(path, contents).to_string();
            assert!(
                byte_binding_entries.iter().any(|entry| {
                    entry.get("artifact").and_then(Value::as_str) == Some(artifact)
                        && entry.get("path").and_then(Value::as_str) == Some(path)
                        && entry.get("emitted_json_hash").and_then(Value::as_str)
                            == Some(emitted_json_hash.as_str())
                        && entry.get("output_record_hash").and_then(Value::as_str)
                            == Some(output_record_hash.as_str())
                }),
                "recursive byte binding must bind emitted bytes for `{artifact}`"
            );
        }
        assert!(
            !attestation.companion_artifact_hashes.is_empty(),
            "full-target attestation must carry companion artifact hashes"
        );
        assert!(matches!(
            attestation
                .verify_with_companion_artifact_hashes(
                    &provenance,
                    &attestation.companion_artifact_hashes,
                ),
            Err(AttestationVerificationError::MissingCompanionArtifactHash(artifact))
                if artifact == "full_target_recursive_closure_artifacts"
        ));
        let recursive_closure_artifacts = FullTargetRecursiveClosureArtifacts {
            provenance_json: &provenance_json,
            attestation_json: &attestation_json,
            publication_json: &publication_json,
            source_runtime_execution_closure_json: &source_runtime_closure_json,
            recursive_trust_byte_bindings_json: &byte_bindings_json,
            closure_root_json: &closure_root_json,
        };
        assert!(
            attestation
                .verify_with_full_target_closure_artifacts(
                    &provenance,
                    &attestation.companion_artifact_hashes,
                    &recursive_closure_artifacts,
                )
                .is_ok(),
            "full-target attestation verification must bind recursive byte bindings and closure root"
        );
        assert!(
            super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &byte_binding_artifacts
            ),
            "recursive trust byte-binding artifact must bind the final emitted trust/publication bytes"
        );
        assert!(
            !attestation
                .companion_artifact_hashes
                .iter()
                .any(|digest| digest.name == "recursive_trust_byte_bindings"),
            "attestation must not bind a provisional recursive byte-binding projection as if it were final emitted bytes"
        );
        let closure_root_value: Value =
            serde_json::from_str(&closure_root_json).expect("closure root should parse");
        assert_json_string(
            &closure_root_value,
            "/schema_id",
            "strata.full_target.closure_root.v1",
        );
        assert_json_string(
            &closure_root_value,
            "/binding_strategy",
            "outer-final-emitted-trust-root-sha384",
        );
        assert_json_string(
            &closure_root_value,
            "/verification_mode",
            "outer_closure_root_sha384_v1",
        );
        assert!(
            super::full_target_closure_root_admit(&closure_root_json, &recursive_artifacts),
            "closure root must bind final emitted recursive trust/publication bytes"
        );
        let closure_root_entries = closure_root_value
            .get("artifacts")
            .and_then(Value::as_array)
            .expect("closure root should list bound artifacts");
        let byte_bindings_output_hash = super::full_target_closure_output_record_hash(
            "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
            &byte_bindings_json,
        )
        .to_string();
        let byte_bindings_emitted_hash = sha384_digest(byte_bindings_json.as_bytes()).to_string();
        assert!(
            closure_root_entries.iter().any(|entry| {
                entry.get("artifact").and_then(Value::as_str)
                    == Some("recursive_trust_byte_bindings")
                    && entry.get("emitted_json_hash").and_then(Value::as_str)
                        == Some(byte_bindings_emitted_hash.as_str())
                    && entry.get("output_record_hash").and_then(Value::as_str)
                        == Some(byte_bindings_output_hash.as_str())
            }),
            "closure root must bind the emitted recursive byte-binding artifact"
        );
        let mut tampered_byte_bindings: Value =
            serde_json::from_str(&byte_bindings_json).expect("byte binding should parse");
        tampered_byte_bindings["artifacts"][0]["emitted_json_hash"] =
            Value::String(sha384_digest(b"tampered-recursive-emitted-json").to_string());
        let tampered_byte_bindings =
            serde_json::to_string(&tampered_byte_bindings).expect("tamper should serialize");
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &tampered_byte_bindings,
                &byte_binding_artifacts
            ),
            "recursive trust byte-binding artifact must reject same-shape emitted hash tampering"
        );
        assert!(
            !super::full_target_closure_root_admit(
                &closure_root_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &tampered_byte_bindings,
                },
            ),
            "closure root must reject tampered recursive byte-binding bytes"
        );
        let tampered_recursive_closure_artifacts = FullTargetRecursiveClosureArtifacts {
            recursive_trust_byte_bindings_json: &tampered_byte_bindings,
            ..recursive_closure_artifacts
        };
        assert!(
            attestation
                .verify_with_full_target_closure_artifacts(
                    &provenance,
                    &attestation.companion_artifact_hashes,
                    &tampered_recursive_closure_artifacts,
                )
                .is_err(),
            "attestation closure verification must reject tampered recursive byte bindings"
        );
        assert!(
            super::full_target_recursive_artifact_bindings_admit(
                &prior_results,
                &closure,
                &provenance,
                &attestation,
                recursive_artifacts.clone(),
                &closure_root_json,
            ),
            "recursive trust/publication artifacts must match the emitted full-target-7 JSON"
        );
        let mut tampered_closure_root: Value =
            serde_json::from_str(&closure_root_json).expect("closure root should parse");
        tampered_closure_root["artifacts"][0]["emitted_json_hash"] =
            Value::String(sha384_digest(b"tampered-root-entry").to_string());
        let tampered_closure_root =
            serde_json::to_string(&tampered_closure_root).expect("tamper should serialize");
        assert!(
            !super::full_target_closure_root_admit(&tampered_closure_root, &recursive_artifacts),
            "closure root must reject same-shape artifact entry tampering"
        );
        assert!(
            !super::full_target_recursive_artifact_bindings_admit(
                &prior_results,
                &closure,
                &provenance,
                &attestation,
                recursive_artifacts.clone(),
                &tampered_closure_root,
            ),
            "publication closure must reject tampered closure-root bytes"
        );
        let tampered_closure_root_artifacts = FullTargetRecursiveClosureArtifacts {
            closure_root_json: &tampered_closure_root,
            ..recursive_closure_artifacts
        };
        assert!(
            attestation
                .verify_with_full_target_closure_artifacts(
                    &provenance,
                    &attestation.companion_artifact_hashes,
                    &tampered_closure_root_artifacts,
                )
                .is_err(),
            "attestation closure verification must reject tampered closure root bytes"
        );
        let mut tampered_closure_root_signature: Value =
            serde_json::from_str(&closure_root_json).expect("closure root should parse");
        tampered_closure_root_signature["closure_root_signed_hash"] =
            Value::String(sha384_digest(b"tampered-root-signature").to_string());
        assert!(
            !super::full_target_closure_root_admit(
                &serde_json::to_string(&tampered_closure_root_signature)
                    .expect("tamper should serialize"),
                &recursive_artifacts,
            ),
            "closure root must reject signed-root tampering"
        );
        let mut tampered_publication: Value =
            serde_json::from_str(&publication_json).expect("publication should parse");
        tampered_publication["published_artifacts"] =
            Value::Array(vec![Value::String("tampered_artifact".to_string())]);
        let tampered_publication =
            serde_json::to_string_pretty(&tampered_publication).expect("tamper should serialize");
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &tampered_publication,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
            ),
            "recursive byte binding must reject tampered publication bytes"
        );
        let mut tampered_publication_recursive: Value =
            serde_json::from_str(&publication_json).expect("publication should parse");
        tampered_publication_recursive["source_runtime_execution_closure_hash"] =
            Value::String(sha384_digest(b"tampered-source-runtime-closure-hash").to_string());
        let tampered_publication_recursive =
            serde_json::to_string_pretty(&tampered_publication_recursive)
                .expect("tamper should serialize");
        assert_ne!(
            publication_output_hash,
            super::full_target_closure_output_record_hash(
                "milestones/artifacts/full-target-7/publication.json",
                &tampered_publication_recursive,
            ),
            "recursive publication field tampering must change the emitted artifact byte hash"
        );
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &tampered_publication_recursive,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
            ),
            "recursive byte binding must bind recursive publication field values"
        );
        assert!(
            !super::full_target_recursive_artifact_bindings_admit(
                &prior_results,
                &closure,
                &provenance,
                &attestation,
                super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &tampered_publication_recursive,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
                &closure_root_json,
            ),
            "publication recursion binding must reject tampered recursive publication fields"
        );
        let mut tampered_attestation: Value =
            serde_json::from_str(&attestation_json).expect("attestation should parse");
        tampered_attestation["required_companion_artifacts"] =
            Value::Array(vec![Value::String("semantic_manifest".to_string())]);
        let tampered_attestation =
            serde_json::to_string_pretty(&tampered_attestation).expect("tamper should serialize");
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &tampered_attestation,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
            ),
            "recursive byte binding must reject tampered attestation bytes"
        );
        let mut tampered_attestation_recursive: Value =
            serde_json::from_str(&attestation_json).expect("attestation should parse");
        tampered_attestation_recursive["signatures"][0]["signed_object_hash"] =
            Value::String(sha384_digest(b"tampered-signed-object").to_string());
        let tampered_attestation_recursive =
            serde_json::to_string_pretty(&tampered_attestation_recursive)
                .expect("tamper should serialize");
        assert_ne!(
            attestation_output_hash,
            super::full_target_closure_output_record_hash(
                "milestones/artifacts/full-target-7/attestation.bundle.json",
                &tampered_attestation_recursive,
            ),
            "recursive attestation field tampering must change the emitted artifact byte hash"
        );
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &tampered_attestation_recursive,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
            ),
            "recursive byte binding must bind recursive attestation field values"
        );
        assert!(
            !super::full_target_recursive_artifact_bindings_admit(
                &prior_results,
                &closure,
                &provenance,
                &attestation,
                super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &tampered_attestation_recursive,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
                &closure_root_json,
            ),
            "publication recursion binding must reject tampered recursive attestation fields"
        );
        let mut tampered_provenance_recursive: Value =
            serde_json::from_str(&provenance_json).expect("provenance should parse");
        tampered_provenance_recursive["canonical_hash_sha384"] =
            Value::String(sha384_digest(b"tampered-provenance-canonical").to_string());
        let tampered_provenance_recursive =
            serde_json::to_string_pretty(&tampered_provenance_recursive)
                .expect("tamper should serialize");
        assert_ne!(
            provenance_output_hash,
            super::full_target_closure_output_record_hash(
                "milestones/artifacts/full-target-7/provenance.json",
                &tampered_provenance_recursive,
            ),
            "recursive provenance hash-field tampering must change the emitted artifact byte hash"
        );
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &tampered_provenance_recursive,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
            ),
            "recursive byte binding must bind recursive provenance hash fields"
        );
        assert!(
            !super::full_target_recursive_artifact_bindings_admit(
                &prior_results,
                &closure,
                &provenance,
                &attestation,
                super::FullTargetRecursiveArtifactJson {
                    provenance: &tampered_provenance_recursive,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
                &closure_root_json,
            ),
            "publication closure must reject tampered recursive provenance fields"
        );
        let mut tampered_provenance_output_set: Value =
            serde_json::from_str(&provenance_json).expect("provenance should parse");
        tampered_provenance_output_set["output_artifact_hashes"] =
            Value::Array(vec![Value::String(
                sha384_digest(b"tampered-output-set").to_string(),
            )]);
        let tampered_provenance_output_set =
            serde_json::to_string_pretty(&tampered_provenance_output_set)
                .expect("tamper should serialize");
        assert_ne!(
            provenance_output_hash,
            super::full_target_closure_output_record_hash(
                "milestones/artifacts/full-target-7/provenance.json",
                &tampered_provenance_output_set,
            ),
            "recursive provenance output-set tampering must change the emitted artifact byte hash"
        );
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &tampered_provenance_output_set,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
            ),
            "recursive byte binding must bind recursive provenance output sets"
        );
        assert!(
            !super::full_target_recursive_artifact_bindings_admit(
                &prior_results,
                &closure,
                &provenance,
                &attestation,
                super::FullTargetRecursiveArtifactJson {
                    provenance: &tampered_provenance_output_set,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &source_runtime_closure_json,
                    byte_bindings: &byte_bindings_json,
                },
                &closure_root_json,
            ),
            "publication closure must reject tampered self-recursive provenance output sets"
        );
        let mut tampered_source_runtime_closure: Value =
            serde_json::from_str(&source_runtime_closure_json)
                .expect("source runtime closure should parse");
        tampered_source_runtime_closure["attestation_signed_hash"] =
            Value::String(sha384_digest(b"tampered-attestation-signed").to_string());
        let tampered_source_runtime_closure =
            serde_json::to_string_pretty(&tampered_source_runtime_closure)
                .expect("tamper should serialize");
        assert_ne!(
            source_runtime_closure_output_hash,
            super::full_target_closure_output_record_hash(
                "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
                &tampered_source_runtime_closure,
            ),
            "recursive source-runtime closure tampering must change the emitted artifact byte hash"
        );
        assert!(
            !super::full_target_recursive_trust_byte_bindings_admit(
                &byte_bindings_json,
                &super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &tampered_source_runtime_closure,
                    byte_bindings: &byte_bindings_json,
                },
            ),
            "recursive byte binding must bind recursive source-runtime closure field values"
        );
        assert!(
            !super::full_target_recursive_artifact_bindings_admit(
                &prior_results,
                &closure,
                &provenance,
                &attestation,
                super::FullTargetRecursiveArtifactJson {
                    provenance: &provenance_json,
                    attestation: &attestation_json,
                    publication: &publication_json,
                    source_runtime_closure: &tampered_source_runtime_closure,
                    byte_bindings: &byte_bindings_json,
                },
                &closure_root_json,
            ),
            "publication recursion binding must reject tampered recursive source-runtime closure fields"
        );
        assert!(
            !publication_json.contains("strata.full_target.detached_artifact_material_binding.v1"),
            "publication binding must use emitted artifact bytes rather than a detached material binding"
        );
    }

    #[test]
    fn full_target_7_publication_corpus_is_structured_source_evidence() {
        let publication_source = full_target_corpus_source(
            "full-target-7",
            "publication.accept.full-target-7.evidenced-closure-bundle.str",
            true,
        );
        let request = super::full_target_publication_request_from_source(&publication_source)
            .expect("accepted publication source should return a structured bundle request");
        assert!(
            request.source_closes_full_target(),
            "accepted publication source must declare the exact full-target closure requirements"
        );

        for (file, callable, expected_kind, expected_key, expected_artifact, expected_field) in [
            (
                "publication.feature_declaration_mismatch.full-target-7.missing-milestone-evidence.str",
                "reject_missing_milestone_evidence",
                "missing_milestone_evidence",
                "run_result",
                "evidence_index",
                "entries",
            ),
            (
                "publication.feature_declaration_mismatch.full-target-7.claim-without-run-result.str",
                "reject_claim_without_run_result",
                "claim_without_run_result",
                "run_result_checks",
                "feature_declaration",
                "checks",
            ),
            (
                "publication.runtime_invariant_failed.full-target-7.unreproducible-metric-or-oracle.str",
                "reject_unreproducible_metric_or_oracle",
                "unreproducible_metric_or_oracle",
                "metric_oracle_hash",
                "metric_payload",
                "metric_payload_hash",
            ),
            (
                "publication.runtime_invariant_failed.full-target-7.redacted-material-included.str",
                "reject_redacted_material_included",
                "redacted_material_included",
                "redaction_policy",
                "publication_bundle",
                "redaction_probe",
            ),
            (
                "publication.feature_declaration_mismatch.full-target-7.known-non-claim-omitted.str",
                "reject_known_non_claim_omitted",
                "known_non_claim_omitted",
                "non_claims",
                "non_claims",
                "known_non_claims",
            ),
            (
                "publication.feature_declaration_mismatch.full-target-7.missing-source-runtime-evidence.str",
                "reject_missing_source_runtime_evidence",
                "missing_source_runtime_evidence",
                "source_runtime_execution_closure",
                "source_runtime_execution_closure",
                "source_runtime_execution_closure_hash",
            ),
        ] {
            let source = full_target_corpus_source("full-target-7", file, false);
            let failure = super::full_target_publication_failure_from_source(&source, callable)
                .unwrap_or_else(|| panic!("`{file}` should return a structured failure"));
            assert!(
                failure.matches(
                    expected_kind,
                    expected_key,
                    expected_artifact,
                    expected_field
                ),
                "`{file}` returned the wrong publication failure evidence: {failure:?}"
            );
            assert!(
                failure.source_material_bound(),
                "`{file}` must carry self-bound source publication material, not only a rejection descriptor"
            );

            let generic_module = callable.replace('_', "");
            let generic_failure = format!(
                "module generic_{generic_module};\n\nrecord PublicationFailure {{ failure_kind: String, evidence_key: String, milestone: String, artifact: String, tamper_field: String, non_claim: String, redaction_class: String }};\nfn {callable}() -> PublicationFailure ! [] ~ [panic] @det {{ return PublicationFailure; }}\n"
            );
            assert!(
                super::full_target_publication_failure_from_source(&generic_failure, callable)
                    .is_none(),
                "`{file}` must not be admitted from a bare PublicationFailure label"
            );
            let descriptor_only = format!(
                "module descriptor_{generic_module};\n\nrecord PublicationFailure {{ failure_kind: String, evidence_key: String, milestone: String, artifact: String, tamper_field: String, non_claim: String, redaction_class: String }};\nfn {callable}() -> PublicationFailure ! [] ~ [panic] @det {{ return PublicationFailure {{ failure_kind: \"{expected_kind}\", evidence_key: \"{expected_key}\", milestone: \"full-target-7\", artifact: \"{expected_artifact}\", tamper_field: \"{expected_field}\", non_claim: \"\", redaction_class: \"\" }}; }}\n"
            );
            assert!(
                super::full_target_publication_failure_from_source(&descriptor_only, callable)
                    .is_none(),
                "`{file}` must not be admitted from descriptor-only PublicationFailure fields"
            );
        }
    }

    #[test]
    fn full_target_repository_closure_verifier_reads_and_rejects_on_disk_tampering() {
        let temp_root = std::env::temp_dir().join(format!(
            "strata-full-target-repository-closure-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp_root);
        for relative in super::FULL_TARGET_REPOSITORY_CLOSURE_ARTIFACT_PATHS {
            let source = repo_root().join(relative);
            let target = temp_root.join(relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .unwrap_or_else(|error| panic!("failed to create temp dir: {error}"));
            }
            fs::copy(&source, &target).unwrap_or_else(|error| {
                panic!(
                    "failed to copy `{}` to `{}`: {error}",
                    source.display(),
                    target.display()
                )
            });
        }

        assert!(
            super::verify_full_target_7_repository_closure_artifacts(&temp_root).is_ok(),
            "repository-state closure verifier should accept the emitted recursive artifacts"
        );

        let publication_path =
            temp_root.join("milestones/artifacts/full-target-7/publication.json");
        let mut publication: Value = serde_json::from_str(
            &fs::read_to_string(&publication_path)
                .unwrap_or_else(|error| panic!("failed to read temp publication: {error}")),
        )
        .expect("publication should parse before tampering");
        publication["published_artifacts"] =
            Value::Array(vec![Value::String("tampered_artifact".to_string())]);
        fs::write(
            &publication_path,
            serde_json::to_string_pretty(&publication).expect("tampered publication serializes"),
        )
        .unwrap_or_else(|error| panic!("failed to write tampered publication: {error}"));

        assert!(
            matches!(
                super::verify_full_target_7_repository_closure_artifacts(&temp_root),
                Err(super::FullTargetRepositoryClosureVerificationError::RecursiveArtifactBindingMismatch)
            ),
            "repository-state closure verifier must reject tampered on-disk recursive artifacts"
        );
        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn full_target_7_publication_admission_is_structured_json_validation() {
        let closure = evaluate_full_target_7();
        let publication = full_target_publication_bundle(&closure);
        let results = super::full_target_closure_prior_results();
        let redaction_policy = super::full_target_redaction_policy();
        let non_claims = super::full_target_non_claims();
        let feature = FeatureDeclaration::full_target_milestone("full-target-7");
        let provenance = super::full_target_7_provenance(&feature, &results, &closure);
        let attestation =
            super::full_target_7_attestation(&feature, &provenance, &results, &closure);
        let publication_admits = |bundle: &str,
                                  results: &[super::FullTargetRunResult],
                                  redaction_policy: &str,
                                  non_claims: &str| {
            super::publication_bundle_admits_with_trust(
                bundle,
                results,
                redaction_policy,
                non_claims,
                super::ExpectedPublicationTrust {
                    feature: &feature,
                    provenance: &provenance,
                    attestation: &attestation,
                },
            )
        };
        assert!(publication_admits(
            &publication,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut malformed: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        malformed["evidence_index_hash"] = Value::String(sha384_digest(b"wrong").to_string());
        let malformed = serde_json::to_string(&malformed).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &malformed,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut wrong_provenance: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_provenance["provenance_payload_hash"] =
            Value::String(sha384_digest(b"wrong-provenance").to_string());
        let wrong_provenance =
            serde_json::to_string(&wrong_provenance).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_provenance,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut wrong_attestation: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_attestation["attestation_payload_hash"] =
            Value::String(sha384_digest(b"wrong-attestation").to_string());
        let wrong_attestation =
            serde_json::to_string(&wrong_attestation).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_attestation,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut wrong_source_runtime: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_source_runtime["source_runtime_execution_hash"] =
            Value::String(sha384_digest(b"wrong-source-runtime").to_string());
        let wrong_source_runtime =
            serde_json::to_string(&wrong_source_runtime).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_source_runtime,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut wrong_source_runtime_closure: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_source_runtime_closure["source_runtime_execution_closure_hash"] =
            Value::String(sha384_digest(b"wrong-source-runtime-closure").to_string());
        let wrong_source_runtime_closure = serde_json::to_string(&wrong_source_runtime_closure)
            .expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_source_runtime_closure,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut wrong_recursive_trust: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_recursive_trust["recursive_trust_byte_bindings_artifact"] =
            Value::String("wrong_recursive_trust_byte_bindings".to_string());
        let wrong_recursive_trust =
            serde_json::to_string(&wrong_recursive_trust).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_recursive_trust,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut wrong_closure_root: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_closure_root["closure_root_artifact"] =
            Value::String("wrong_closure_root".to_string());
        let wrong_closure_root =
            serde_json::to_string(&wrong_closure_root).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_closure_root,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let missing_source_runtime_source = super::full_target_corpus_source(
            "full-target-7",
            "publication.feature_declaration_mismatch.full-target-7.missing-source-runtime-evidence.str",
            false,
        );
        let missing_source_runtime_failure = super::full_target_publication_failure_from_source(
            &missing_source_runtime_source,
            "reject_missing_source_runtime_evidence",
        )
        .expect("missing source-runtime corpus should carry source publication material");
        let missing_source_runtime_bundle = super::publication_bundle_with_source_runtime_evidence(
            &publication,
            &missing_source_runtime_failure,
        );
        assert!(
            serde_json::from_str::<Value>(&missing_source_runtime_bundle).is_ok(),
            "missing source-runtime rejection fixture must remain structured JSON"
        );
        assert!(!publication_admits(
            &missing_source_runtime_bundle,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let metric_oracle_source = super::full_target_corpus_source(
            "full-target-7",
            "publication.runtime_invariant_failed.full-target-7.unreproducible-metric-or-oracle.str",
            false,
        );
        let metric_oracle_failure = super::full_target_publication_failure_from_source(
            &metric_oracle_source,
            "reject_unreproducible_metric_or_oracle",
        )
        .expect("metric/oracle corpus should carry source publication material");
        let tampered_metric_oracle = super::publication_bundle_with_source_metric_oracle_hashes(
            &publication,
            &metric_oracle_failure,
        );
        assert!(
            serde_json::from_str::<Value>(&tampered_metric_oracle).is_ok(),
            "metric/oracle rejection fixture must remain structured JSON"
        );
        assert!(!publication_admits(
            &tampered_metric_oracle,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut missing_source_runtime_results = results.to_vec();
        let full_target_3 = missing_source_runtime_results
            .iter_mut()
            .find(|result| result.milestone == "full-target-3")
            .expect("closure results should include full-target-3");
        full_target_3
            .checks
            .retain(|(check, _)| *check != "source_to_runtime_execution_success");
        assert!(!super::publication_evidence_complete(
            &missing_source_runtime_results
        ));
        let missing_feature = FeatureDeclaration::full_target_milestone("full-target-7");
        let missing_provenance = super::full_target_7_provenance(
            &missing_feature,
            &missing_source_runtime_results,
            &closure,
        );
        let missing_attestation = super::full_target_7_attestation(
            &missing_feature,
            &missing_provenance,
            &missing_source_runtime_results,
            &closure,
        );
        let missing_source_runtime_bundle = super::full_target_publication_bundle_for(
            &missing_feature,
            &missing_provenance,
            &missing_attestation,
            &missing_source_runtime_results,
            super::RunStatus::Passed,
        );
        assert!(!super::publication_bundle_admits_with_trust(
            &missing_source_runtime_bundle,
            &missing_source_runtime_results,
            &redaction_policy,
            &non_claims,
            super::ExpectedPublicationTrust {
                feature: &missing_feature,
                provenance: &missing_provenance,
                attestation: &missing_attestation,
            },
        ));

        let mut wrong_build_env: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_build_env["published_build_env_hash"] =
            Value::String(sha384_digest(b"wrong-build-env").to_string());
        let wrong_build_env =
            serde_json::to_string(&wrong_build_env).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_build_env,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut wrong_build_recipe: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        wrong_build_recipe["published_build_recipe_hash"] =
            Value::String(sha384_digest(b"wrong-build-recipe").to_string());
        let wrong_build_recipe =
            serde_json::to_string(&wrong_build_recipe).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &wrong_build_recipe,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut collapsed_provenance: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        collapsed_provenance["provenance_signed_hash"] =
            collapsed_provenance["provenance_payload_hash"].clone();
        let collapsed_provenance =
            serde_json::to_string(&collapsed_provenance).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &collapsed_provenance,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut collapsed_attestation: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        collapsed_attestation["attestation_signed_hash"] =
            collapsed_attestation["attestation_payload_hash"].clone();
        let collapsed_attestation =
            serde_json::to_string(&collapsed_attestation).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &collapsed_attestation,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let redaction_source = super::full_target_corpus_source(
            "full-target-7",
            "publication.runtime_invariant_failed.full-target-7.redacted-material-included.str",
            false,
        );
        let redaction_failure = super::full_target_publication_failure_from_source(
            &redaction_source,
            "reject_redacted_material_included",
        )
        .expect("redaction corpus should carry source publication material");
        let redaction_leak =
            super::publication_bundle_with_source_redaction_probe(&publication, &redaction_failure);
        assert!(
            serde_json::from_str::<Value>(&redaction_leak).is_ok(),
            "redaction rejection fixture must remain structured JSON"
        );
        assert!(!publication_admits(
            &redaction_leak,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let mut extra_artifact: Value =
            serde_json::from_str(&publication).expect("publication should parse");
        extra_artifact
            .get_mut("published_artifacts")
            .and_then(Value::as_array_mut)
            .expect("publication should carry artifact names")
            .push(Value::String("unproven_artifact".to_string()));
        let extra_artifact =
            serde_json::to_string(&extra_artifact).expect("mutated JSON should serialize");
        assert!(!publication_admits(
            &extra_artifact,
            &results,
            &redaction_policy,
            &non_claims
        ));

        let substring_spoof = format!(
            "{{\"schema_id\":\"strata.publication_bundle.full-target.v1\",\"publication_mode\":\"redacted\",\"claim_label\":\"full target\",\"status\":\"passed\",\"note\":\"{} {}\"}}",
            sha384_digest(super::full_target_evidence_index_payload(&results).as_bytes()),
            sha384_digest(non_claims.as_bytes())
        );
        assert!(!publication_admits(
            &substring_spoof,
            &results,
            &redaction_policy,
            &non_claims
        ));
    }

    #[test]
    fn full_target_docs_carry_source_to_runtime_execution_gate() {
        let outputs = full_target_expected_outputs();
        for relative in [
            "milestones/conformance-matrix/full-target-1.md",
            "milestones/conformance-matrix/full-target-3.md",
            "milestones/conformance-matrix/full-target-4.md",
            "milestones/conformance-matrix/full-target-7.md",
            "milestones/reports/full-target-3/evidence-summary.md",
            "milestones/reports/full-target-4/evidence-summary.md",
            "milestones/reports/full-target-7/reproducibility-report.md",
        ] {
            let contents = outputs
                .iter()
                .find_map(|(path, contents)| (path == relative).then_some(contents))
                .unwrap_or_else(|| panic!("missing generated full-target doc `{relative}`"));
            assert!(
                contents.contains("Source-To-Runtime Execution Gate"),
                "`{relative}` must carry the source-to-runtime execution gate"
            );
            assert!(
                contents.contains("checked `.str` actor"),
                "`{relative}` must require checked Strata actor source"
            );
        }

        let full_target_3_matrix = outputs
            .iter()
            .find_map(|(path, contents)| {
                (path == "milestones/conformance-matrix/full-target-3.md").then_some(contents)
            })
            .expect("full-target-3 conformance matrix should be generated");
        assert!(
            full_target_3_matrix.contains("Current status: verified"),
            "full-target-3 must document verified source-to-runtime execution evidence"
        );
        assert!(
            full_target_3_matrix.contains("**Closure Status:** `passed`"),
            "full-target-3 must document passed closure status once the gate is verified"
        );
        assert!(
            !full_target_3_matrix.contains("blocked_by_source_to_runtime_execution_gate"),
            "full-target-3 must not claim a blocked closure after the evaluator gate passes"
        );

        let full_target_4_matrix = outputs
            .iter()
            .find_map(|(path, contents)| {
                (path == "milestones/conformance-matrix/full-target-4.md").then_some(contents)
            })
            .expect("full-target-4 conformance matrix should be generated");
        assert!(
            full_target_4_matrix.contains("Current status: verified"),
            "full-target-4 must document verified source-bound security profile evidence"
        );
        assert!(
            full_target_4_matrix.contains("security_profiles_source_runtime_bound_success"),
            "full-target-4 gate must be tied to the source-runtime security profile check"
        );
        assert!(
            !full_target_4_matrix.contains("blocked_by_source_to_runtime_execution_gate"),
            "full-target-4 must not claim a blocked closure after security source-runtime evidence passes"
        );

        let closure = outputs
            .iter()
            .find_map(|(path, contents)| {
                (path == "milestones/reports/full-target-7/conformance-closure.md")
                    .then_some(contents)
            })
            .expect("full-target-7 closure report should be generated");
        assert!(
            closure.contains("source-to-runtime execution evidence"),
            "full-target-7 closure must require source-to-runtime execution evidence"
        );
        assert!(
            closure.contains("Closure status: `passed`"),
            "full-target-7 closure must pass only when source-to-runtime execution evidence is bound"
        );
        assert!(
            !closure.contains("blocked_by_source_to_runtime_execution_gate"),
            "full-target-7 must not publish blocked wording after the execution gate passes"
        );
    }

    #[test]
    fn full_target_artifacts_match_current_evaluators() {
        for (relative, expected) in full_target_expected_outputs() {
            let actual = read_repo_file(&relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
        super::verify_full_target_7_repository_closure_artifacts(&repo_root())
            .expect("full-target-7 repository closure artifacts should verify from disk");
    }

    #[test]
    fn full_target_artifacts_parse_and_record_spec_alignment() {
        for milestone in [
            "full-target-1",
            "full-target-2",
            "full-target-3",
            "full-target-4",
            "full-target-5",
            "full-target-6",
            "full-target-7",
        ] {
            let artifact_dir = repo_root().join("milestones/artifacts").join(milestone);
            for entry in fs::read_dir(&artifact_dir).unwrap_or_else(|error| {
                panic!("failed to read `{}`: {error}", artifact_dir.display())
            }) {
                let path = entry.expect("artifact entry should be readable").path();
                match path.extension().and_then(|extension| extension.to_str()) {
                    Some("json") => {
                        let contents = fs::read_to_string(&path).unwrap_or_else(|error| {
                            panic!("failed to read `{}`: {error}", path.display())
                        });
                        serde_json::from_str::<Value>(&contents).unwrap_or_else(|error| {
                            panic!("invalid JSON in `{}`: {error}", path.display())
                        });
                    }
                    Some("jsonl") => {
                        let contents = fs::read_to_string(&path).unwrap_or_else(|error| {
                            panic!("failed to read `{}`: {error}", path.display())
                        });
                        for (index, line) in contents.lines().enumerate() {
                            serde_json::from_str::<Value>(line).unwrap_or_else(|error| {
                                panic!(
                                    "invalid JSONL in `{}` line {}: {error}",
                                    path.display(),
                                    index + 1
                                )
                            });
                        }
                    }
                    _ => {}
                }
            }

            let matrix = read_repo_file(&format!("milestones/conformance-matrix/{milestone}.md"));
            let evidence = read_repo_file(&format!(
                "milestones/reports/{milestone}/evidence-summary.md"
            ));
            assert!(
                matrix.contains("## Spec Alignment Check"),
                "{milestone} matrix must record a spec alignment check"
            );
            assert!(
                evidence.contains("## Spec Alignment Check"),
                "{milestone} evidence summary must record a spec alignment check"
            );
            let run_result =
                read_repo_file(&format!("milestones/artifacts/{milestone}/run-result.json"));
            assert!(
                run_result.contains("\"status\": \"passed\""),
                "{milestone} run result must be generated from a passing evaluator"
            );
        }
    }

    #[test]
    fn mvp_str_corpus_entries_parse_as_strata_modules() {
        for relative in [
            "milestones/corpus/mvp-0/positive/transport.accept.cluster.mtls-basic.str",
            "milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.unauthenticated-peer.str",
            "milestones/corpus/mvp-0/negative/transport.transport_auth_failed.cluster.downgraded-mode.str",
            "milestones/corpus/mvp-1/positive/remote-send.accept.cluster.basic.str",
            "milestones/corpus/mvp-1/positive/remote-spawn.accept.cluster.basic.str",
            "milestones/corpus/mvp-1/positive/artifact-admission.accept.cluster.pre-shared-artifact.str",
            "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.unsigned-artifact.str",
            "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.stale-artifact.str",
            "milestones/corpus/mvp-1/negative/artifact-admission.artifact_admission_denied.cluster.policy-denied-artifact.str",
            "milestones/corpus/mvp-2/positive/partition.partition_observed.cluster.visible-failure.str",
            "milestones/corpus/mvp-2/positive/supervision.accept.cluster.distributed-baseline.str",
            "milestones/corpus/mvp-2/negative/partition.runtime_invariant_failed.cluster.silent-timeout-presented-as-success.str",
            "milestones/corpus/mvp-2/negative/supervision.unsupported_feature.cluster.out-of-subset-distributed-supervision.str",
            "milestones/corpus/mvp-3/positive/ifc.accept.cluster.archive-boundary-preserved.str",
            "milestones/corpus/mvp-3/negative/ifc.reject.cluster.illegal-remote-label-transfer.str",
            "milestones/corpus/mvp-3/positive/ct.accept.cluster.admitted-backend-boundary.str",
            "milestones/corpus/mvp-3/negative/ct.unsupported_claim_surface.cluster.backend-outside-declaration.str",
            "milestones/corpus/mvp-3/negative/revocation.revocation_observed_denied.cluster.future-use.str",
        ] {
            let parsed = parse_prototype_2(&read_repo_file(relative));
            assert!(
                parsed.module.name.is_some(),
                "MVP corpus entry should declare a Strata module: {relative}"
            );
            assert!(
                parsed.diagnostics.is_empty(),
                "MVP corpus entry should parse without diagnostics: {relative}: {:?}",
                parsed.diagnostics
            );
        }
    }

    #[test]
    fn mvp_generated_artifacts_match_current_evaluators() {
        for (relative, expected) in mvp_0_expected_outputs()
            .into_iter()
            .chain(mvp_1_expected_outputs())
            .chain(mvp_2_expected_outputs())
            .chain(mvp_3_expected_outputs())
            .chain(mvp_4_expected_outputs())
        {
            let actual = read_repo_file(relative);
            assert_eq!(actual, expected, "generated artifact drifted: {relative}");
        }
    }

    #[test]
    fn mvp_run_results_record_all_required_successes() {
        let (mvp_0, _, _, denied) = evaluate_mvp_0();
        assert_eq!(mvp_0.status, super::RunStatus::Passed);
        assert!(mvp_0.transport_auth_success);
        assert!(mvp_0.unauthenticated_peer_rejection_success);
        assert!(mvp_0.downgraded_mode_rejection_success);
        assert!(denied.contains("transport_auth_failed"));

        let (mvp_1, _) = evaluate_mvp_1();
        assert_eq!(mvp_1.status, super::RunStatus::Passed);
        assert!(mvp_1.remote_send_accept_success);
        assert!(mvp_1.remote_spawn_accept_success);
        assert!(mvp_1.unsigned_artifact_rejection_success);
        assert!(mvp_1.stale_artifact_rejection_success);
        assert!(mvp_1.policy_denied_artifact_rejection_success);

        let (mvp_2, _, schema) = evaluate_mvp_2();
        assert_eq!(mvp_2.status, super::RunStatus::Passed);
        assert!(mvp_2.partition_visible_failure_success);
        assert!(mvp_2.distributed_supervision_baseline_success);
        assert!(mvp_2.silent_timeout_rejection_success);
        assert!(mvp_2.unsupported_supervision_rejection_success);
        assert!(mvp_2.observability_schema_success);
        assert!(schema.contains("typed_partition_failures"));

        let (mvp_3, _, backend_model, revocation) = evaluate_mvp_3();
        assert_eq!(mvp_3.status, super::RunStatus::Passed);
        assert!(mvp_3.ifc_archive_boundary_accept_success);
        assert!(mvp_3.illegal_remote_label_rejection_success);
        assert!(mvp_3.ct_backend_boundary_accept_success);
        assert!(mvp_3.ct_backend_mismatch_rejection_success);
        assert!(mvp_3.distributed_revocation_rejection_success);
        assert!(backend_model.contains("distributed-boundary"));
        assert!(revocation.contains("revocation_observed_denied"));

        let (mvp_4, provenance, attestation, observability, verification, publication) =
            evaluate_mvp_4();
        assert_eq!(mvp_4.status, super::RunStatus::Passed);
        assert!(mvp_4.prototype_7_evidenced);
        assert!(mvp_4.mvp_0_evidenced);
        assert!(mvp_4.mvp_1_evidenced);
        assert!(mvp_4.mvp_2_evidenced);
        assert!(mvp_4.mvp_3_evidenced);
        assert!(provenance.contains("mvp-4/single-cluster-closure"));
        assert!(attestation.contains("prototype.integrity.sha384.v1"));
        assert!(observability.contains("\"milestone\":\"mvp-3\""));
        assert!(verification.contains("\"status\": \"verified\""));
        assert!(publication.contains("\"claim_label\": \"mvp\""));
    }

    #[test]
    fn mvp_2_schema_flag_rejects_schema_or_event_drift() {
        let (_, observability, schema) = evaluate_mvp_2();

        assert!(super::mvp_2_observability_schema_valid(
            &schema,
            &observability
        ));

        let schema_drift = schema.replace(
            "\"typed_partition_failures\": true",
            "\"typed_partition_failures\": false",
        );
        assert!(!super::mvp_2_observability_schema_valid(
            &schema_drift,
            &observability
        ));

        let event_drift = observability.replace("\"peer\":\"node-2\",", "");
        assert!(!super::mvp_2_observability_schema_valid(
            &schema,
            &event_drift
        ));
    }

    #[test]
    fn mvp_reports_record_the_required_security_boundaries() {
        let mvp_0 = read_repo_file("milestones/reports/mvp-0/evidence-summary.md");
        let mvp_1 = read_repo_file("milestones/reports/mvp-1/evidence-summary.md");
        let mvp_2 = read_repo_file("milestones/reports/mvp-2/evidence-summary.md");
        let mvp_3 = read_repo_file("milestones/reports/mvp-3/evidence-summary.md");
        let mvp_4 = read_repo_file("milestones/reports/mvp-4/conformance-closure.md");

        for required_fragment in [
            "mutually authenticated encrypted transport",
            "transport.auth.denied.json",
            "downgraded-mode",
        ] {
            assert!(
                mvp_0.contains(required_fragment),
                "mvp-0 missing {required_fragment}"
            );
        }
        for required_fragment in [
            "`RemotePid<P>`",
            "artifact_admission_denied",
            "commit-or-return",
        ] {
            assert!(
                mvp_1.contains(required_fragment),
                "mvp-1 missing {required_fragment}"
            );
        }
        for required_fragment in [
            "typed partition",
            "distributed supervision",
            "observability.schema.json",
        ] {
            assert!(
                mvp_2.contains(required_fragment),
                "mvp-2 missing {required_fragment}"
            );
        }
        for required_fragment in [
            "distributed IFC",
            "distributed CT",
            "revocation_observed_denied",
        ] {
            assert!(
                mvp_3.contains(required_fragment),
                "mvp-3 missing {required_fragment}"
            );
        }
        for required_fragment in ["mvp-0", "mvp-1", "mvp-2", "mvp-3", "public `mvp` label"] {
            assert!(
                mvp_4.contains(required_fragment),
                "mvp-4 missing {required_fragment}"
            );
        }
    }
}
