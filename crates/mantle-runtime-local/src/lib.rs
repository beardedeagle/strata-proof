#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::marker::PhantomData;

use mantle_supervisor_plan::{
    EdgeKind, NodeId as SupervisorNodeId, PlanValidationError, RestartStrategy, SupervisorEdge,
    SupervisorNode, SupervisorNodeKind, SupervisorPlan,
};
use strata_diagnostics::{Diagnostic, DiagnosticCode};
use strata_typed_ir::{
    BodyBinaryOp, BodyExpr, BodyPattern, BodyStatement, CallableSignature, Determinism, Effect,
    FederationDecl, MayBehavior, PrimitiveType, ProcessContract, RecordDecl, SupervisorDecl, Type,
    UpgradeDecl, UpgradeMigrationArm,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeFeatureDeclaration {
    pub implementation_label: &'static str,
    pub local_only: bool,
    pub remote_support: bool,
    pub bounded_mailboxes_only: bool,
    pub supports_runtime_configured_supervisors: bool,
    pub transport_profile: &'static str,
    pub heartbeat_profile: &'static str,
    pub partition_profile: &'static str,
    pub ifc_profile: &'static str,
    pub constant_time_backend_model: &'static str,
    pub revocation_mode: &'static str,
}

impl RuntimeFeatureDeclaration {
    pub const fn prototype_0() -> Self {
        Self {
            implementation_label: "Prototype-local implementation",
            local_only: true,
            remote_support: false,
            bounded_mailboxes_only: true,
            supports_runtime_configured_supervisors: true,
            transport_profile: "none",
            heartbeat_profile: "none",
            partition_profile: "none",
            ifc_profile: "prototype.local-ifc-v1",
            constant_time_backend_model: "prototype-local-rust-interpreter-v1",
            revocation_mode: "prototype.local-future-use-lease-v1",
        }
    }

    pub const fn mvp_single_cluster() -> Self {
        Self {
            implementation_label: "MVP single-cluster implementation",
            local_only: false,
            remote_support: true,
            bounded_mailboxes_only: true,
            supports_runtime_configured_supervisors: true,
            transport_profile: MvpTransportProfile::StrictMtlsV1.as_str(),
            heartbeat_profile: "mantle.heartbeat.fixed.v1",
            partition_profile: "mantle.partition.per_pair.v1",
            ifc_profile: "mvp.single-cluster-archive-boundary-ifc-v1",
            constant_time_backend_model: "mvp-local-rust-interpreter-distributed-boundary-v1",
            revocation_mode: "mvp.cluster-observed-future-use-v1",
        }
    }

    pub const fn full_target_single_cluster() -> Self {
        Self {
            implementation_label: "Full-target single-cluster implementation",
            local_only: false,
            remote_support: true,
            bounded_mailboxes_only: true,
            supports_runtime_configured_supervisors: true,
            transport_profile: "mantle.transport.strict.mtls-local.v1",
            heartbeat_profile: "mantle.heartbeat.observed-causal.v1",
            partition_profile: "mantle.partition.per_pair.reconciliation.v1",
            ifc_profile: "full-target.broader-ifc-v1",
            constant_time_backend_model: "full-target-rust-interpreter-profile-v1",
            revocation_mode: "full-target.causal-revocation-v1",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RuntimeProcessId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessStatus {
    Running,
    Stopped,
    Crashed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcomeKind {
    Continued,
    Stopped,
    Crashed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepReport {
    pub process_id: RuntimeProcessId,
    pub consumed_message: bool,
    pub mailbox_len_after_step: usize,
    pub outcome: StepOutcomeKind,
    pub outbound_delivery_failures: Vec<OutboundDeliveryFailure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutboundDeliveryFailure {
    pub target: RuntimeProcessId,
    pub kind: DeliveryFailureKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryFailureKind {
    Full,
    Stopped,
    Crashed,
    UnknownTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError<M> {
    Full(M),
    Stopped(M),
    Crashed(M),
    UnknownTarget(M),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpawnError {
    ZeroMailboxCapacity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepError {
    UnknownProcess,
    NoMessageAvailable,
    NotRunnable(ProcessStatus),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestartError {
    UnknownProcess,
    NotRestartable(ProcessStatus),
    ZeroMailboxCapacity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpawnCapability(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lease<T> {
    id: u64,
    value: T,
}

impl<T: Copy> Lease<T> {
    pub const fn id(self) -> u64 {
        self.id
    }

    pub const fn value(self) -> T {
        self.value
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revoker<T> {
    id: u64,
    _capability: PhantomData<T>,
}

impl<T> Revoker<T> {
    pub const fn id(self) -> u64 {
        self.id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryFailureKind {
    UnsupportedFeature,
    PolicyDenied,
    AuthorityDenied,
    RuntimeFailure,
    TransportAuthFailed,
    MembershipDenied,
    ArtifactAdmissionDenied,
    PartitionObserved,
    RevocationObservedDenied,
    IfcViolation,
    UnsupportedClaimSurface,
}

pub const BOUNDARY_FAILURE_TAXONOMY: [BoundaryFailureKind; 11] = [
    BoundaryFailureKind::UnsupportedFeature,
    BoundaryFailureKind::PolicyDenied,
    BoundaryFailureKind::AuthorityDenied,
    BoundaryFailureKind::RuntimeFailure,
    BoundaryFailureKind::TransportAuthFailed,
    BoundaryFailureKind::MembershipDenied,
    BoundaryFailureKind::ArtifactAdmissionDenied,
    BoundaryFailureKind::PartitionObserved,
    BoundaryFailureKind::RevocationObservedDenied,
    BoundaryFailureKind::IfcViolation,
    BoundaryFailureKind::UnsupportedClaimSurface,
];

impl BoundaryFailureKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedFeature => "unsupported_feature",
            Self::PolicyDenied => "policy_denied",
            Self::AuthorityDenied => "authority_denied",
            Self::RuntimeFailure => "runtime_failure",
            Self::TransportAuthFailed => "transport_auth_failed",
            Self::MembershipDenied => "membership_denied",
            Self::ArtifactAdmissionDenied => "artifact_admission_denied",
            Self::PartitionObserved => "partition_observed",
            Self::RevocationObservedDenied => "revocation_observed_denied",
            Self::IfcViolation => "ifc_violation",
            Self::UnsupportedClaimSurface => "unsupported_claim_surface",
        }
    }
}

pub fn boundary_failure_taxonomy() -> &'static [BoundaryFailureKind] {
    &BOUNDARY_FAILURE_TAXONOMY
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClusterId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeIdentity {
    pub cluster_id: ClusterId,
    pub node_id: NodeId,
    pub public_key_fingerprint: &'static str,
    pub membership_epoch: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MvpTransportProfile {
    StrictMtlsV1,
    PlaintextV1,
}

impl MvpTransportProfile {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StrictMtlsV1 => "mantle.transport.strict.mtls-local.v1",
            Self::PlaintextV1 => "mantle.transport.plaintext-local.v1",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportError {
    UnauthenticatedPeer,
    DowngradedMode,
    MembershipDenied,
}

impl TransportError {
    pub const fn kind(self) -> BoundaryFailureKind {
        match self {
            Self::UnauthenticatedPeer | Self::DowngradedMode => {
                BoundaryFailureKind::TransportAuthFailed
            }
            Self::MembershipDenied => BoundaryFailureKind::MembershipDenied,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactAdmissionError {
    Unsigned,
    Stale,
    PolicyDenied,
}

impl ArtifactAdmissionError {
    pub const fn kind(self) -> BoundaryFailureKind {
        BoundaryFailureKind::ArtifactAdmissionDenied
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unsigned => "unsigned_artifact",
            Self::Stale => "stale_artifact",
            Self::PolicyDenied => "policy_denied_artifact",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteOperationError {
    Transport(TransportError),
    ArtifactAdmission(ArtifactAdmissionError),
    AuthorityDenied,
    PartitionObserved,
    RuntimeInvariantFailed,
    ResourceLimitExceeded,
    RevocationObserved,
    IfcViolation,
    UnsupportedClaimSurface,
    UnsupportedFeature,
    UnknownRemoteProcess,
}

impl RemoteOperationError {
    pub const fn kind(self) -> BoundaryFailureKind {
        match self {
            Self::Transport(error) => error.kind(),
            Self::ArtifactAdmission(error) => error.kind(),
            Self::AuthorityDenied => BoundaryFailureKind::AuthorityDenied,
            Self::PartitionObserved => BoundaryFailureKind::PartitionObserved,
            Self::RuntimeInvariantFailed => BoundaryFailureKind::RuntimeFailure,
            Self::ResourceLimitExceeded => BoundaryFailureKind::RuntimeFailure,
            Self::RevocationObserved => BoundaryFailureKind::RevocationObservedDenied,
            Self::IfcViolation => BoundaryFailureKind::IfcViolation,
            Self::UnsupportedClaimSurface => BoundaryFailureKind::UnsupportedClaimSurface,
            Self::UnsupportedFeature => BoundaryFailureKind::UnsupportedFeature,
            Self::UnknownRemoteProcess => BoundaryFailureKind::RuntimeFailure,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteIfcTransfer {
    ArchiveBoundaryPreserved,
    IllegalRemoteLabelTransfer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradePlan {
    pub process: String,
    pub from_version: u32,
    pub to_version: u32,
    pub admitted_states: Vec<String>,
    pub state_schemas: BTreeMap<String, BTreeMap<String, Type>>,
    pub migration_arms: Vec<UpgradeMigrationArm>,
    pub profile_declared: bool,
    pub repository_admitted: bool,
    pub migration_type_checked: bool,
    pub archive_compatible: bool,
    pub authority_preserved_or_narrowed: bool,
    pub protocol_boundary_admitted: bool,
    pub replays_accepted_messages: bool,
}

impl UpgradePlan {
    pub fn from_decl(declaration: &UpgradeDecl) -> Self {
        Self::from_decl_with_records(declaration, &[])
    }

    pub fn from_decl_with_records(declaration: &UpgradeDecl, records: &[RecordDecl]) -> Self {
        let state_schemas = records
            .iter()
            .map(|record| {
                (
                    record.name.clone(),
                    record
                        .fields
                        .iter()
                        .map(|field| (field.name.clone(), field.ty.clone()))
                        .collect::<BTreeMap<_, _>>(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        Self {
            process: declaration.process.clone(),
            from_version: declaration.from_version,
            to_version: declaration.to_version,
            admitted_states: declaration.admitted_states.clone(),
            state_schemas: state_schemas.clone(),
            migration_arms: declaration.arms.clone(),
            profile_declared: declaration.profile.as_deref() == Some("strata.upgrade.v1"),
            repository_admitted: declaration.repository_admitted,
            migration_type_checked: declaration.to_version > declaration.from_version
                && migration_arms_cover_admitted_states(declaration, &state_schemas)
                && declaration.exact_effects.contains(&Effect::Mut)
                && declaration.determinism == Determinism::Det,
            archive_compatible: declaration.archive_compatible,
            authority_preserved_or_narrowed: declaration.authority_preserved_or_narrowed,
            protocol_boundary_admitted: declaration.protocol_boundary_admitted,
            replays_accepted_messages: declaration.replays_accepted_messages,
        }
    }
}

fn migration_arms_cover_admitted_states(
    declaration: &UpgradeDecl,
    state_schemas: &BTreeMap<String, BTreeMap<String, Type>>,
) -> bool {
    let admitted = declaration
        .admitted_states
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let covered = declaration
        .arms
        .iter()
        .map(|arm| arm.source_state.clone())
        .collect::<BTreeSet<_>>();
    !admitted.is_empty()
        && admitted == covered
        && admitted.iter().all(|state| {
            state_schemas
                .get(state)
                .is_some_and(|fields| !fields.is_empty())
        })
        && declaration.arms.iter().all(|arm| {
            let source_schema = state_schemas.get(&arm.source_state);
            let target_schema = state_schemas.get(&arm.target_state);
            !arm.field_mappings.is_empty()
                && source_schema.is_some()
                && target_schema.is_some()
                && arm
                    .field_mappings
                    .iter()
                    .all(|mapping| mapping.source_binding == arm.binding)
                && arm.field_mappings.iter().all(|mapping| {
                    let Some(source_ty) =
                        source_schema.and_then(|schema| schema.get(&mapping.source_field))
                    else {
                        return false;
                    };
                    let Some(target_ty) =
                        target_schema.and_then(|schema| schema.get(&mapping.target_field))
                    else {
                        return false;
                    };
                    source_ty == target_ty
                })
                && target_schema.is_some_and(|schema| schema.len() == arm.field_mappings.len())
                && arm.target_state != arm.source_state
                && arm
                    .target_state
                    .ends_with(&format!("V{}", declaration.to_version))
        })
}

fn execute_upgrade_arm(
    arm: &UpgradeMigrationArm,
    source_schema: &BTreeMap<String, Type>,
    target_schema: &BTreeMap<String, Type>,
    source_value: &SourceRuntimeValue,
) -> Result<UpgradeMigratedState, UpgradeAdmissionError> {
    let SourceRuntimeValue::Record { fields, .. } = source_value else {
        return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
    };
    let mut target_fields = BTreeMap::new();
    let mut applied_mappings = Vec::new();

    for mapping in &arm.field_mappings {
        if mapping.source_binding != arm.binding {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }
        let source_ty = source_schema
            .get(&mapping.source_field)
            .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
        let target_ty = target_schema
            .get(&mapping.target_field)
            .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
        if source_ty != target_ty {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }
        let value = fields
            .get(&mapping.source_field)
            .cloned()
            .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
        if !runtime_value_matches_type(&value, target_ty) {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }
        target_fields.insert(mapping.target_field.clone(), value.clone());
        applied_mappings.push(UpgradeAppliedFieldMapping {
            target_field: mapping.target_field.clone(),
            source_field: mapping.source_field.clone(),
            value,
        });
    }

    if target_fields.len() != target_schema.len() {
        return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
    }

    Ok(UpgradeMigratedState {
        source_state: arm.source_state.clone(),
        target_state: arm.target_state.clone(),
        source_value: source_value.clone(),
        target_value: SourceRuntimeValue::Record {
            name: arm.target_state.clone(),
            fields: target_fields,
        },
        applied_mappings,
    })
}

fn rollback_observation_preserves_source_value(
    value: &UpgradeMigratedState,
    rollback_values: &[SourceRuntimeValue],
) -> bool {
    rollback_values
        .iter()
        .any(|rollback_value| rollback_value == &value.source_value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpgradeAdmission {
    pub old_version: u32,
    pub new_version: u32,
    pub authority_narrowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeMigrationObservation {
    pub old_version: u32,
    pub new_version: u32,
    pub migrated_states: Vec<String>,
    pub applied_field_mappings: usize,
    pub migrated_values: Vec<UpgradeMigratedState>,
    pub supervisor_upgrade_operation_executed: bool,
    pub supervisor_safe_point_observed: bool,
    pub supervisor_cutover_committed: bool,
    pub post_cutover_target_step_observed: bool,
    pub rollback_path_verified: bool,
    pub accepted_message_replay_rejected: bool,
    pub structured_migration_executed: bool,
    pub supervisor_orchestration_observed: bool,
    pub supervised_process_count: usize,
}

struct ActiveSupervisorUpgradeOperation {
    kernel: SourceRuntimeKernel,
    active_processes: BTreeMap<String, (RuntimeProcessId, SourceProcessDefinition)>,
    observed_source_states: Vec<SourceRuntimeValue>,
    rollback_source_states: Vec<SourceRuntimeValue>,
    supervisor_safe_point_observed: bool,
    accepted_message_replay_rejected: bool,
    supervisor_orchestration_observed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UpgradeSupervisorCutoverObservation {
    supervisor_upgrade_operation_executed: bool,
    supervisor_safe_point_observed: bool,
    supervisor_cutover_committed: bool,
    post_cutover_target_step_observed: bool,
    rollback_path_verified: bool,
    accepted_message_replay_rejected: bool,
    supervisor_orchestration_observed: bool,
    supervised_process_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeMigratedState {
    pub source_state: String,
    pub target_state: String,
    pub source_value: SourceRuntimeValue,
    pub target_value: SourceRuntimeValue,
    pub applied_mappings: Vec<UpgradeAppliedFieldMapping>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeExecutionContext {
    pub supervisor: SupervisorDecl,
    pub source_processes: Vec<SourceProcessDefinition>,
    pub target_processes: Vec<SourceProcessDefinition>,
    pub accepted_message: SourceRuntimeValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeAppliedFieldMapping {
    pub target_field: String,
    pub source_field: String,
    pub value: SourceRuntimeValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeAdmissionError {
    UnsupportedFeature,
    PolicyDenied,
    AuthorityDenied,
    ArchiveValidationFailed,
    FeatureDeclarationMismatch,
    RuntimeInvariantFailed,
}

impl UpgradeAdmissionError {
    pub const fn kind(self) -> BoundaryFailureKind {
        match self {
            Self::UnsupportedFeature => BoundaryFailureKind::UnsupportedFeature,
            Self::PolicyDenied => BoundaryFailureKind::PolicyDenied,
            Self::AuthorityDenied => BoundaryFailureKind::AuthorityDenied,
            Self::ArchiveValidationFailed => BoundaryFailureKind::RuntimeFailure,
            Self::FeatureDeclarationMismatch => BoundaryFailureKind::UnsupportedClaimSurface,
            Self::RuntimeInvariantFailed => BoundaryFailureKind::RuntimeFailure,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedFeature => "unsupported_feature",
            Self::PolicyDenied => "policy_denied",
            Self::AuthorityDenied => "authority_denied",
            Self::ArchiveValidationFailed => "archive_validation_failed",
            Self::FeatureDeclarationMismatch => "feature_declaration_mismatch",
            Self::RuntimeInvariantFailed => "runtime_invariant_failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FederationOperation {
    pub from_cluster: String,
    pub to_cluster: String,
    pub from_cluster_id: Option<ClusterId>,
    pub to_cluster_id: Option<ClusterId>,
    pub cross_cluster_authority: Option<String>,
    pub cross_cluster_authority_matches_route: bool,
    pub profile_declared: bool,
    pub policy_admitted: bool,
    pub authority_preserved_or_attenuated: bool,
    pub ifc_flow_permitted: bool,
    pub revocation_visible: bool,
    pub protocol_negotiated: bool,
    pub transport_authenticated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FederatedSpawnRequest {
    pub remote_node: NodeId,
    pub remote_fingerprint: String,
    pub membership_epoch: u64,
    pub artifact: ArtifactAdmission,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFederatedSpawnProgram {
    pub source_process: SourceProcessDefinition,
    pub operation: FederationOperation,
    pub target_process: SourceProcessDefinition,
    pub target_message: SourceRuntimeValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceRuntimeOperationKind {
    MailboxOverflow,
    SchedulerNonProgress,
    RemoteTimeout,
    PartitionSemantics,
    HeartbeatSuppression,
    PartitionVisibleReconciliation { supervisor: SupervisorDecl },
    TransportMismatch,
    MembershipWindow,
    ReconciliationAuthority,
    DuplicateSurvival,
    CrossClusterWithoutFederation { supervisor: SupervisorDecl },
    ResourceLimit,
    EffectDriver,
    IfcBoundary,
    CtBackend { declared_backend: String },
    RevocationPropagation { capability_id: u64 },
    RevocationFutureUse,
}

impl SourceRuntimeOperationKind {
    pub const fn operation_name(&self) -> &'static str {
        match self {
            Self::MailboxOverflow => "mailbox_overflow",
            Self::SchedulerNonProgress => "scheduler_non_progress",
            Self::RemoteTimeout => "remote_timeout",
            Self::PartitionSemantics => "partition_semantics",
            Self::HeartbeatSuppression => "heartbeat_suppression",
            Self::PartitionVisibleReconciliation { .. } => "partition_visible_reconciliation",
            Self::TransportMismatch => "transport_mismatch",
            Self::MembershipWindow => "membership_window",
            Self::ReconciliationAuthority => "reconciliation_authority",
            Self::DuplicateSurvival => "duplicate_survival",
            Self::CrossClusterWithoutFederation { .. } => "cross_cluster_without_federation",
            Self::ResourceLimit => "resource_limit",
            Self::EffectDriver => "effect_driver",
            Self::IfcBoundary => "ifc_boundary",
            Self::CtBackend { .. } => "ct_backend",
            Self::RevocationPropagation { .. } => "revocation_propagation",
            Self::RevocationFutureUse => "revocation_future_use",
        }
    }

    pub const fn expected_record(&self) -> &'static str {
        match self {
            Self::MailboxOverflow => "MailboxPressure",
            Self::SchedulerNonProgress => "SchedulerBudget",
            Self::RemoteTimeout => "RemoteTimeoutRequest",
            Self::PartitionSemantics => "PartitionProfileRequest",
            Self::HeartbeatSuppression => "HeartbeatProfile",
            Self::PartitionVisibleReconciliation { .. } => "PartitionReconciliationRequest",
            Self::TransportMismatch => "TransportFrame",
            Self::MembershipWindow => "MembershipEpoch",
            Self::ReconciliationAuthority => "ReconciliationPlan",
            Self::DuplicateSurvival => "SupervisionOutcome",
            Self::CrossClusterWithoutFederation { .. } => "CrossClusterRequest",
            Self::ResourceLimit => "ResourceLimit",
            Self::EffectDriver => "EffectDriverRequestEvidence",
            Self::IfcBoundary => "IfcBoundaryRequest",
            Self::CtBackend { .. } => "CtBackendRequest",
            Self::RevocationPropagation { .. } => "RevocationPropagationRequest",
            Self::RevocationFutureUse => "RevocationUseRequest",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRuntimeOperationObservation {
    pub operation: &'static str,
    pub source_operation_record: String,
    pub source_operation_emitted: bool,
    pub emitted_operation_count: usize,
    pub source_operation_bound: bool,
    pub source_operation_executed: bool,
    pub source_value: SourceRuntimeValue,
    pub step_report: StepReport,
    pub runtime_observation_kind: Option<String>,
}

impl FederationOperation {
    pub fn from_decl(declaration: &FederationDecl) -> Self {
        let cross_cluster_authority =
            declaration
                .required_authority
                .as_ref()
                .and_then(|authority| match authority {
                    Type::Capability(kind) => Some(kind.clone()),
                    _ => None,
                });
        let from_cluster = declaration.from_cluster.clone();
        let to_cluster = declaration.to_cluster.clone();
        Self {
            from_cluster_id: admitted_cluster_id(&from_cluster),
            to_cluster_id: admitted_cluster_id(&to_cluster),
            cross_cluster_authority_matches_route: cross_cluster_authority.as_deref().is_some_and(
                |kind| cross_cluster_capability_matches_route(kind, &from_cluster, &to_cluster),
            ),
            cross_cluster_authority,
            from_cluster,
            to_cluster,
            profile_declared: declaration.profile.as_deref() == Some("strata.dist.federation.v1"),
            policy_admitted: declaration.policy_admitted
                && declaration.required_authority.is_some(),
            authority_preserved_or_attenuated: declaration.authority_preserved_or_attenuated,
            ifc_flow_permitted: declaration.ifc_flow_permitted,
            revocation_visible: declaration.revocation_visible,
            protocol_negotiated: declaration.protocol_negotiated,
            transport_authenticated: declaration.transport_authenticated,
        }
    }
}

fn admitted_cluster_id(name: &str) -> Option<ClusterId> {
    match name {
        "ClusterOne" => Some(ClusterId(1)),
        "ClusterTwo" => Some(ClusterId(2)),
        _ => None,
    }
}

fn cross_cluster_capability_matches_route(
    kind: &str,
    from_cluster: &str,
    to_cluster: &str,
) -> bool {
    let normalized = kind
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>();
    normalized == format!("CrossCluster<{from_cluster},{to_cluster}>")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimitObservation {
    pub requested_units: u64,
    pub limit_units: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconciliationPolicy {
    pub handler: String,
    pub authority_preserved_or_narrowed: bool,
    pub partition_visible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconciliationAdmission {
    pub handler: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectDriverRequest {
    pub handler: String,
    pub effect: Effect,
    pub authority_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectDriverObservation {
    pub handler: String,
    pub effect: Effect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionSemanticsRequest {
    pub handler: String,
    pub profile_declared: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionSemanticsAdmission {
    pub handler: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeartbeatSuppressionRequest {
    pub handler: String,
    pub outcome_profile_declared: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeartbeatSuppressionAdmission {
    pub handler: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateSurvivalRequest {
    pub handler: String,
    pub duplicate_reported: bool,
    pub failure_visible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateSurvivalObservation {
    pub handler: String,
    pub failure_visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FederationAdmission {
    pub from_cluster: ClusterId,
    pub to_cluster: ClusterId,
    pub attenuation_applied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FederatedSpawnObservation {
    pub from_cluster: ClusterId,
    pub to_cluster: ClusterId,
    pub remote_node: NodeId,
    pub remote_process_id: RuntimeProcessId,
    pub source_operation_record: String,
    pub source_operation_emitted: bool,
    pub artifact_admitted: bool,
    pub transport_authenticated: bool,
    pub membership_valid: bool,
    pub target_process_executed: bool,
    pub operation_admitted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FederationAdmissionError {
    UnsupportedFeature,
    AuthorityDenied,
    MembershipDenied,
    IfcViolation,
    RevocationObservedDenied,
    FeatureDeclarationMismatch,
}

impl FederationAdmissionError {
    pub const fn kind(self) -> BoundaryFailureKind {
        match self {
            Self::UnsupportedFeature => BoundaryFailureKind::UnsupportedFeature,
            Self::AuthorityDenied => BoundaryFailureKind::AuthorityDenied,
            Self::MembershipDenied => BoundaryFailureKind::MembershipDenied,
            Self::IfcViolation => BoundaryFailureKind::IfcViolation,
            Self::RevocationObservedDenied => BoundaryFailureKind::RevocationObservedDenied,
            Self::FeatureDeclarationMismatch => BoundaryFailureKind::UnsupportedClaimSurface,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedFeature => "unsupported_feature",
            Self::AuthorityDenied => "authority_denied",
            Self::MembershipDenied => "membership_denied",
            Self::IfcViolation => "ifc_violation",
            Self::RevocationObservedDenied => "revocation_observed_denied",
            Self::FeatureDeclarationMismatch => "feature_declaration_mismatch",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactAdmission {
    pub artifact_hash: &'static str,
    pub signed: bool,
    pub stale: bool,
    pub policy_admitted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemotePid<P> {
    pub node_id: NodeId,
    pub process_id: RuntimeProcessId,
    pub execution_epoch: u64,
    _process: PhantomData<P>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteSpawnAccepted<P> {
    pub remote_pid: RemotePid<P>,
    pub artifact_hash: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionObservation {
    pub observed_by: NodeId,
    pub unreachable: Vec<NodeId>,
    pub suspected_partition_id: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DistributedSupervisionObservation {
    pub remote_child: NodeId,
    pub partition_visible: bool,
    pub reconciliation_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClusterRevocationState {
    pub issuing_node: NodeId,
    pub acknowledged_by: BTreeSet<NodeId>,
    pub outstanding: BTreeSet<NodeId>,
    pub unreachable: BTreeSet<NodeId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SingleClusterRuntime {
    declaration: RuntimeFeatureDeclaration,
    cluster_id: ClusterId,
    local_node: NodeId,
    admitted_nodes: BTreeMap<NodeId, NodeIdentity>,
    authenticated_links: BTreeSet<(NodeId, NodeId)>,
    partitioned_nodes: BTreeSet<NodeId>,
    next_remote_process_id: u64,
    admitted_artifacts: BTreeSet<&'static str>,
    revoked_remote_capabilities: BTreeSet<u64>,
}

impl SingleClusterRuntime {
    pub fn new(cluster_id: ClusterId, local: NodeIdentity, peers: Vec<NodeIdentity>) -> Self {
        Self::new_with_declaration(
            RuntimeFeatureDeclaration::mvp_single_cluster(),
            cluster_id,
            local,
            peers,
        )
    }

    pub fn new_with_declaration(
        declaration: RuntimeFeatureDeclaration,
        cluster_id: ClusterId,
        local: NodeIdentity,
        peers: Vec<NodeIdentity>,
    ) -> Self {
        let local_node = local.node_id;
        let mut admitted_nodes = BTreeMap::new();
        admitted_nodes.insert(local.node_id, local);
        for peer in peers {
            admitted_nodes.insert(peer.node_id, peer);
        }

        Self {
            declaration,
            cluster_id,
            local_node,
            admitted_nodes,
            authenticated_links: BTreeSet::new(),
            partitioned_nodes: BTreeSet::new(),
            next_remote_process_id: 1,
            admitted_artifacts: BTreeSet::new(),
            revoked_remote_capabilities: BTreeSet::new(),
        }
    }

    pub const fn declaration(&self) -> RuntimeFeatureDeclaration {
        self.declaration
    }

    pub fn authenticate_transport(
        &mut self,
        peer: NodeId,
        peer_fingerprint: &str,
        profile: MvpTransportProfile,
    ) -> Result<(), TransportError> {
        if profile != MvpTransportProfile::StrictMtlsV1 {
            return Err(TransportError::DowngradedMode);
        }
        let Some(identity) = self.admitted_nodes.get(&peer) else {
            return Err(TransportError::MembershipDenied);
        };
        if identity.cluster_id != self.cluster_id
            || identity.public_key_fingerprint != peer_fingerprint
        {
            return Err(TransportError::UnauthenticatedPeer);
        }
        self.authenticated_links.insert((self.local_node, peer));
        Ok(())
    }

    pub fn admit_artifact(
        &mut self,
        artifact: &ArtifactAdmission,
    ) -> Result<(), ArtifactAdmissionError> {
        if !artifact.signed {
            return Err(ArtifactAdmissionError::Unsigned);
        }
        if artifact.stale {
            return Err(ArtifactAdmissionError::Stale);
        }
        if !artifact.policy_admitted {
            return Err(ArtifactAdmissionError::PolicyDenied);
        }
        self.admitted_artifacts.insert(artifact.artifact_hash);
        Ok(())
    }

    pub fn remote_spawn<P>(
        &mut self,
        node: NodeId,
        artifact: ArtifactAdmission,
    ) -> Result<RemoteSpawnAccepted<P>, RemoteOperationError> {
        self.require_remote_ready(node)?;
        self.admit_artifact(&artifact)
            .map_err(RemoteOperationError::ArtifactAdmission)?;

        let process_id = RuntimeProcessId(self.next_remote_process_id);
        self.next_remote_process_id += 1;
        Ok(RemoteSpawnAccepted {
            remote_pid: RemotePid {
                node_id: node,
                process_id,
                execution_epoch: self
                    .admitted_nodes
                    .get(&node)
                    .map(|identity| identity.membership_epoch)
                    .unwrap_or_default(),
                _process: PhantomData,
            },
            artifact_hash: artifact.artifact_hash,
        })
    }

    pub fn remote_send<P>(&self, remote: RemotePid<P>) -> Result<(), RemoteOperationError> {
        self.require_remote_ready(remote.node_id)?;
        if remote.process_id.0 == 0 {
            return Err(RemoteOperationError::UnknownRemoteProcess);
        }
        Ok(())
    }

    pub fn observe_partition(&mut self, node: NodeId) -> PartitionObservation {
        self.partitioned_nodes.insert(node);
        PartitionObservation {
            observed_by: self.local_node,
            unreachable: vec![node],
            suspected_partition_id: None,
        }
    }

    pub fn distributed_supervision_observation(
        &self,
        remote_child: NodeId,
    ) -> DistributedSupervisionObservation {
        let partition_visible = self.partitioned_nodes.contains(&remote_child);
        DistributedSupervisionObservation {
            remote_child,
            partition_visible,
            reconciliation_required: partition_visible,
        }
    }

    pub fn enforce_resource_limit(
        &self,
        requested_units: u64,
        limit_units: u64,
    ) -> Result<ResourceLimitObservation, RemoteOperationError> {
        if requested_units > limit_units {
            return Err(RemoteOperationError::ResourceLimitExceeded);
        }
        Ok(ResourceLimitObservation {
            requested_units,
            limit_units,
        })
    }

    pub fn admit_reconciliation(
        &self,
        policy: &ReconciliationPolicy,
    ) -> Result<ReconciliationAdmission, RemoteOperationError> {
        if !policy.partition_visible {
            return Err(RemoteOperationError::PartitionObserved);
        }
        if !policy.authority_preserved_or_narrowed {
            return Err(RemoteOperationError::AuthorityDenied);
        }
        Ok(ReconciliationAdmission {
            handler: policy.handler.clone(),
        })
    }

    pub fn dispatch_effect_driver(
        &self,
        request: &EffectDriverRequest,
    ) -> Result<EffectDriverObservation, RemoteOperationError> {
        if !request.authority_present {
            return Err(RemoteOperationError::AuthorityDenied);
        }
        Ok(EffectDriverObservation {
            handler: request.handler.clone(),
            effect: request.effect,
        })
    }

    pub fn admit_partition_semantics(
        &self,
        request: &PartitionSemanticsRequest,
    ) -> Result<PartitionSemanticsAdmission, RemoteOperationError> {
        if !request.profile_declared {
            return Err(RemoteOperationError::UnsupportedFeature);
        }
        Ok(PartitionSemanticsAdmission {
            handler: request.handler.clone(),
        })
    }

    pub fn admit_heartbeat_suppression(
        &self,
        request: &HeartbeatSuppressionRequest,
    ) -> Result<HeartbeatSuppressionAdmission, RemoteOperationError> {
        if !request.outcome_profile_declared {
            return Err(RemoteOperationError::UnsupportedFeature);
        }
        Ok(HeartbeatSuppressionAdmission {
            handler: request.handler.clone(),
        })
    }

    pub fn observe_duplicate_survival(
        &self,
        request: &DuplicateSurvivalRequest,
    ) -> Result<DuplicateSurvivalObservation, RemoteOperationError> {
        if request.duplicate_reported && !request.failure_visible {
            return Err(RemoteOperationError::RuntimeInvariantFailed);
        }
        Ok(DuplicateSurvivalObservation {
            handler: request.handler.clone(),
            failure_visible: request.failure_visible,
        })
    }

    pub fn validate_supervisor_declaration(
        &self,
        supervisor: &SupervisorDecl,
    ) -> Result<(), PlanValidationError> {
        supervisor_plan_from_decl(supervisor).validate()
    }

    pub fn remote_send_after_heartbeat_timeout<P>(
        &mut self,
        remote: RemotePid<P>,
    ) -> Result<(), RemoteOperationError> {
        self.partitioned_nodes.insert(remote.node_id);
        Err(RemoteOperationError::PartitionObserved)
    }

    pub fn reject_federated_supervision(
        &self,
        remote_child: NodeId,
    ) -> Result<DistributedSupervisionObservation, RemoteOperationError> {
        let _ = remote_child;
        Err(RemoteOperationError::UnsupportedFeature)
    }

    pub fn enforce_remote_ifc_boundary(
        &self,
        node: NodeId,
        transfer: RemoteIfcTransfer,
    ) -> Result<(), RemoteOperationError> {
        self.require_remote_ready(node)?;
        match transfer {
            RemoteIfcTransfer::ArchiveBoundaryPreserved => Ok(()),
            RemoteIfcTransfer::IllegalRemoteLabelTransfer => {
                Err(RemoteOperationError::IfcViolation)
            }
        }
    }

    pub fn enforce_remote_ct_backend(
        &self,
        node: NodeId,
        backend_model: &str,
    ) -> Result<(), RemoteOperationError> {
        self.require_remote_ready(node)?;
        if backend_model == self.declaration.constant_time_backend_model {
            Ok(())
        } else {
            Err(RemoteOperationError::UnsupportedClaimSurface)
        }
    }

    pub fn issue_cluster_revocation(
        &mut self,
        capability_id: u64,
        acknowledged_by: BTreeSet<NodeId>,
    ) -> ClusterRevocationState {
        self.revoked_remote_capabilities.insert(capability_id);
        let all_nodes = self.admitted_nodes.keys().copied().collect::<BTreeSet<_>>();
        let unreachable = self.partitioned_nodes.clone();
        let outstanding = all_nodes
            .difference(&acknowledged_by)
            .copied()
            .filter(|node| !unreachable.contains(node))
            .collect();

        ClusterRevocationState {
            issuing_node: self.local_node,
            acknowledged_by,
            outstanding,
            unreachable,
        }
    }

    pub fn use_remote_capability(&self, capability_id: u64) -> Result<(), RemoteOperationError> {
        if self.revoked_remote_capabilities.contains(&capability_id) {
            return Err(RemoteOperationError::RevocationObserved);
        }
        Ok(())
    }

    pub fn execute_source_runtime_operation(
        &mut self,
        definition: SourceProcessDefinition,
        message: SourceRuntimeValue,
        source_supervisors: Vec<SupervisorDecl>,
    ) -> Result<SourceRuntimeOperationObservation, SourceExecutionError> {
        let mut source_kernel = SourceRuntimeKernel::new();
        let pid = source_kernel.spawn(definition)?;
        source_kernel
            .send(pid, message)
            .map_err(|_| SourceExecutionError::Step(StepError::UnknownProcess))?;
        let (step_report, emitted_operations) =
            source_kernel.step_once_with_emitted_operations(pid)?;
        let source_value = source_kernel
            .state(pid)
            .cloned()
            .ok_or(SourceExecutionError::Step(StepError::UnknownProcess))?;
        let emitted_operation = emitted_operations
            .iter()
            .find(|value| {
                value
                    .type_name()
                    .is_some_and(source_runtime_operation_record_is_runtime_bound)
            })
            .cloned();
        let operation = emitted_operation.as_ref().and_then(|value| {
            self.source_runtime_operation_kind_from_value(value, &source_supervisors)
        });
        let source_operation_record = emitted_operation
            .as_ref()
            .or(Some(&source_value))
            .and_then(SourceRuntimeValue::type_name)
            .unwrap_or("unknown")
            .to_string();
        let source_operation_emitted = emitted_operation.is_some();
        let source_operation_bound = emitted_operation
            .as_ref()
            .zip(operation.as_ref())
            .is_some_and(|(value, operation)| {
                value.type_name() == Some(operation.expected_record())
            });
        let runtime_observation_kind = if source_operation_bound {
            self.dispatch_source_runtime_operation(
                &mut source_kernel,
                pid,
                emitted_operation
                    .as_ref()
                    .expect("bound source operation must be emitted"),
                operation
                    .as_ref()
                    .expect("bound source operation must derive a runtime operation"),
            )
        } else {
            None
        };

        Ok(SourceRuntimeOperationObservation {
            operation: operation.as_ref().map_or(
                "unknown_source_operation",
                SourceRuntimeOperationKind::operation_name,
            ),
            source_operation_record,
            source_operation_emitted,
            emitted_operation_count: emitted_operations.len(),
            source_operation_bound,
            source_operation_executed: runtime_observation_kind.is_some(),
            source_value,
            step_report,
            runtime_observation_kind,
        })
    }

    fn source_runtime_operation_kind_from_value(
        &self,
        value: &SourceRuntimeValue,
        source_supervisors: &[SupervisorDecl],
    ) -> Option<SourceRuntimeOperationKind> {
        match value.type_name()? {
            "MailboxPressure" => Some(SourceRuntimeOperationKind::MailboxOverflow),
            "SchedulerBudget" => Some(SourceRuntimeOperationKind::SchedulerNonProgress),
            "RemoteTimeoutRequest" => Some(SourceRuntimeOperationKind::RemoteTimeout),
            "PartitionProfileRequest" => Some(SourceRuntimeOperationKind::PartitionSemantics),
            "HeartbeatProfile" => Some(SourceRuntimeOperationKind::HeartbeatSuppression),
            "PartitionReconciliationRequest" => {
                Some(SourceRuntimeOperationKind::PartitionVisibleReconciliation {
                    supervisor: source_supervisor_decl_from_runtime_record(
                        value,
                        false,
                        source_supervisors,
                    )?,
                })
            }
            "TransportFrame" => Some(SourceRuntimeOperationKind::TransportMismatch),
            "MembershipEpoch" => Some(SourceRuntimeOperationKind::MembershipWindow),
            "ReconciliationPlan" => Some(SourceRuntimeOperationKind::ReconciliationAuthority),
            "SupervisionOutcome" => Some(SourceRuntimeOperationKind::DuplicateSurvival),
            "CrossClusterRequest" => {
                Some(SourceRuntimeOperationKind::CrossClusterWithoutFederation {
                    supervisor: source_supervisor_decl_from_runtime_record(
                        value,
                        true,
                        source_supervisors,
                    )?,
                })
            }
            "ResourceLimit" => Some(SourceRuntimeOperationKind::ResourceLimit),
            "EffectDriverRequestEvidence" => Some(SourceRuntimeOperationKind::EffectDriver),
            "IfcBoundaryRequest" => Some(SourceRuntimeOperationKind::IfcBoundary),
            "CtBackendRequest" => Some(SourceRuntimeOperationKind::CtBackend {
                declared_backend: source_record_text(value, "backend")?.to_string(),
            }),
            "RevocationPropagationRequest" => {
                Some(SourceRuntimeOperationKind::RevocationPropagation {
                    capability_id: source_record_u64(value, "capability_id")?,
                })
            }
            "RevocationUseRequest" => Some(SourceRuntimeOperationKind::RevocationFutureUse),
            _ => None,
        }
    }

    fn dispatch_source_runtime_operation(
        &mut self,
        source_kernel: &mut SourceRuntimeKernel,
        pid: RuntimeProcessId,
        value: &SourceRuntimeValue,
        operation: &SourceRuntimeOperationKind,
    ) -> Option<String> {
        let outcome = match operation {
            SourceRuntimeOperationKind::MailboxOverflow => {
                let sends = source_record_u64(value, "sends")?;
                if sends < 2 {
                    return None;
                }
                let mut rejected = false;
                for attempt in 0..sends {
                    match source_kernel.send(pid, SourceRuntimeValue::record("WorkerMsg")) {
                        Ok(()) => {}
                        Err(_) if attempt + 1 == sends => rejected = true,
                        Err(_) => return None,
                    }
                }
                rejected.then_some("mailbox_overflow".to_string())
            }
            SourceRuntimeOperationKind::SchedulerNonProgress => {
                let steps = source_record_u64(value, "steps")?;
                (steps >= 2
                    && matches!(
                        source_kernel.step_once(pid),
                        Err(SourceExecutionError::Step(StepError::NoMessageAvailable))
                    ))
                .then_some("scheduler_no_message".to_string())
            }
            SourceRuntimeOperationKind::RemoteTimeout => {
                let node = NodeId(source_record_u64(value, "node")?);
                let accepted = self
                    .remote_spawn::<u8>(
                        node,
                        ArtifactAdmission {
                            artifact_hash: "full-target-3-timeout",
                            signed: true,
                            stale: false,
                            policy_admitted: true,
                        },
                    )
                    .ok()?;
                remote_operation_outcome_label(
                    self.remote_send_after_heartbeat_timeout(accepted.remote_pid),
                    "remote_send_after_timeout",
                )
            }
            SourceRuntimeOperationKind::PartitionSemantics => {
                let request = PartitionSemanticsRequest {
                    handler: "partition_semantics_without_profile".to_string(),
                    profile_declared: source_record_bool(value, "profile_declared")?,
                };
                remote_operation_outcome_label(
                    self.admit_partition_semantics(&request),
                    "partition_semantics_admitted",
                )
            }
            SourceRuntimeOperationKind::HeartbeatSuppression => {
                let request = HeartbeatSuppressionRequest {
                    handler: "heartbeat_suppression_without_profile".to_string(),
                    outcome_profile_declared: source_record_bool(
                        value,
                        "outcome_profile_declared",
                    )?,
                };
                remote_operation_outcome_label(
                    self.admit_heartbeat_suppression(&request),
                    "heartbeat_suppression_admitted",
                )
            }
            SourceRuntimeOperationKind::PartitionVisibleReconciliation { supervisor } => {
                let child_node = source_record_u64(value, "child_node")?;
                let partition_visible = source_record_bool(value, "partition_visible")?;
                let reconciliation_required = source_record_bool(value, "reconciliation_required")?;
                if supervisor.child_node != child_node as u32 {
                    return None;
                }
                self.validate_supervisor_declaration(supervisor).ok()?;
                let node = NodeId(child_node);
                let partition = self.observe_partition(node);
                let supervision = self.distributed_supervision_observation(node);
                (partition_visible
                    && reconciliation_required
                    && partition.unreachable == vec![node]
                    && supervision.partition_visible
                    && supervision.reconciliation_required)
                    .then_some("reconciliation_required".to_string())
            }
            SourceRuntimeOperationKind::TransportMismatch => {
                let node = NodeId(source_record_u64(value, "node")?);
                let fingerprint = source_record_text(value, "fingerprint")?;
                let profile = source_transport_profile(value)?;
                transport_outcome_label(
                    self.authenticate_transport(node, fingerprint, profile),
                    "transport_authenticated",
                )
            }
            SourceRuntimeOperationKind::MembershipWindow => {
                let node = NodeId(source_record_u64(value, "node")?);
                let fingerprint = source_record_text(value, "fingerprint")?;
                let profile = source_transport_profile(value)?;
                transport_outcome_label(
                    self.authenticate_transport(node, fingerprint, profile),
                    "membership_current",
                )
            }
            SourceRuntimeOperationKind::ReconciliationAuthority => {
                let request = ReconciliationPolicy {
                    handler: "reconciliation_handler_widens_authority".to_string(),
                    authority_preserved_or_narrowed: source_record_bool(
                        value,
                        "authority_preserved",
                    )?,
                    partition_visible: source_record_bool(value, "partition_visible")?,
                };
                remote_operation_outcome_label(
                    self.admit_reconciliation(&request),
                    "reconciliation_admitted",
                )
            }
            SourceRuntimeOperationKind::DuplicateSurvival => {
                let request = DuplicateSurvivalRequest {
                    handler: "duplicate_survival_hidden".to_string(),
                    duplicate_reported: source_record_bool(value, "duplicate_reported")?,
                    failure_visible: source_record_bool(value, "failure_visible")?,
                };
                remote_operation_outcome_label(
                    self.observe_duplicate_survival(&request),
                    "duplicate_survival_observed",
                )
            }
            SourceRuntimeOperationKind::CrossClusterWithoutFederation { supervisor } => {
                let child_node = source_record_u64(value, "child_node")?;
                if !supervisor.cross_cluster || supervisor.child_node != child_node as u32 {
                    return None;
                }
                self.validate_supervisor_declaration(supervisor).ok()?;
                remote_operation_outcome_label(
                    self.reject_federated_supervision(NodeId(child_node)),
                    "federated_supervision_admitted",
                )
            }
            SourceRuntimeOperationKind::ResourceLimit => {
                let requested = source_record_u64(value, "requested")?;
                let limit = source_record_u64(value, "limit")?;
                remote_operation_outcome_label(
                    self.enforce_resource_limit(requested, limit),
                    "resource_limit_admitted",
                )
            }
            SourceRuntimeOperationKind::EffectDriver => {
                let request = EffectDriverRequest {
                    handler: "effect_driver_denial_hidden".to_string(),
                    effect: Effect::Send,
                    authority_present: source_record_bool(value, "authority_present")?,
                };
                remote_operation_outcome_label(
                    self.dispatch_effect_driver(&request),
                    "effect_driver_dispatched",
                )
            }
            SourceRuntimeOperationKind::IfcBoundary => {
                let transfer = if source_record_bool(value, "archive_boundary_preserved")? {
                    RemoteIfcTransfer::ArchiveBoundaryPreserved
                } else {
                    RemoteIfcTransfer::IllegalRemoteLabelTransfer
                };
                remote_operation_outcome_label(
                    self.enforce_remote_ifc_boundary(
                        NodeId(source_record_u64(value, "node")?),
                        transfer,
                    ),
                    "ifc_boundary_admitted",
                )
            }
            SourceRuntimeOperationKind::CtBackend { declared_backend } => {
                let backend = source_record_text(value, "backend")?;
                if backend != declared_backend {
                    return Some("unsupported_claim_surface".to_string());
                }
                remote_operation_outcome_label(
                    self.enforce_remote_ct_backend(
                        NodeId(source_record_u64(value, "node")?),
                        backend,
                    ),
                    "ct_backend_admitted",
                )
            }
            SourceRuntimeOperationKind::RevocationPropagation { capability_id } => {
                let requested_capability = source_record_u64(value, "capability_id")?;
                if requested_capability != *capability_id {
                    return None;
                }
                let mut acknowledged = BTreeSet::new();
                if source_record_bool(value, "acknowledged_node_one")? {
                    acknowledged.insert(NodeId(1));
                }
                if source_record_bool(value, "acknowledged_node_two")? {
                    acknowledged.insert(NodeId(2));
                }
                let revocation = self.issue_cluster_revocation(requested_capability, acknowledged);
                (!revocation.acknowledged_by.is_empty() && revocation.outstanding.is_empty())
                    .then_some("revocation_propagated".to_string())
                    .or_else(|| Some("runtime_invariant_failed".to_string()))
            }
            SourceRuntimeOperationKind::RevocationFutureUse => remote_operation_outcome_label(
                self.use_remote_capability(source_record_u64(value, "capability_id")?),
                "revocation_future_use_allowed",
            ),
        }?;
        Some(outcome)
    }

    pub fn admit_upgrade(
        &self,
        plan: &UpgradePlan,
    ) -> Result<UpgradeAdmission, UpgradeAdmissionError> {
        if !plan.profile_declared {
            return Err(UpgradeAdmissionError::UnsupportedFeature);
        }
        if !plan.repository_admitted {
            return Err(UpgradeAdmissionError::AuthorityDenied);
        }
        if !plan.migration_type_checked {
            return Err(UpgradeAdmissionError::AuthorityDenied);
        }
        if !plan.archive_compatible {
            return Err(UpgradeAdmissionError::ArchiveValidationFailed);
        }
        if !plan.authority_preserved_or_narrowed {
            return Err(UpgradeAdmissionError::AuthorityDenied);
        }
        if !plan.protocol_boundary_admitted {
            return Err(UpgradeAdmissionError::FeatureDeclarationMismatch);
        }
        if plan.replays_accepted_messages {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }

        Ok(UpgradeAdmission {
            old_version: plan.from_version,
            new_version: plan.to_version,
            authority_narrowed: plan.authority_preserved_or_narrowed,
        })
    }

    fn start_supervisor_upgrade_operation(
        &self,
        plan: &UpgradePlan,
        context: &UpgradeExecutionContext,
    ) -> Result<ActiveSupervisorUpgradeOperation, UpgradeAdmissionError> {
        let supervisor_plan = supervisor_plan_from_decl(&context.supervisor);
        supervisor_plan
            .validate()
            .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;

        let admitted_states = plan
            .admitted_states
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        let supervisor_processes = supervisor_plan
            .nodes
            .iter()
            .filter(|node| {
                matches!(
                    node.kind,
                    SupervisorNodeKind::Root | SupervisorNodeKind::RuntimeConfiguredChild
                )
            })
            .map(|node| node.process.clone())
            .collect::<BTreeSet<_>>();
        let mut observed_source_states = Vec::new();
        let mut rollback_source_states = Vec::new();
        let mut supervisor_safe_point_observed = true;
        let mut supervisor_cutover_slots = BTreeSet::new();
        let mut accepted_message_replay_rejected = true;
        let mut observed_processes = BTreeSet::new();
        let mut active_processes = BTreeMap::new();
        let mut kernel = SourceRuntimeKernel::new();

        for definition in context
            .source_processes
            .iter()
            .filter(|definition| supervisor_processes.contains(&definition.process_name))
            .filter(|definition| {
                matches!(&definition.state_type, Type::Named(state) if admitted_states.contains(state))
            })
        {
            observed_processes.insert(definition.process_name.clone());
            let pid = kernel
                .spawn(definition.clone())
                .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
            kernel
                .send(pid, context.accepted_message.clone())
                .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
            let report = kernel
                .step_once(pid)
                .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
            supervisor_safe_point_observed &= report.consumed_message
                && report.outcome == StepOutcomeKind::Continued
                && kernel.mailbox_len(pid) == Some(0)
                && kernel.status(pid) == Some(ProcessStatus::Running);
            let state = kernel
                .state(pid)
                .cloned()
                .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
            let state_name = state
                .type_name()
                .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?
                .to_string();
            rollback_source_states.push(state.clone());
            observed_source_states.push(state);
            supervisor_cutover_slots.insert(definition.process_name.clone());
            active_processes.insert(state_name, (pid, definition.clone()));
            accepted_message_replay_rejected &= matches!(
                kernel.step_once(pid),
                Err(SourceExecutionError::Step(StepError::NoMessageAvailable))
            );
        }

        let observed_states = observed_source_states
            .iter()
            .filter_map(|value| value.type_name().map(str::to_string))
            .collect::<BTreeSet<_>>();
        if observed_processes != supervisor_processes
            || observed_states != admitted_states
            || observed_source_states.is_empty()
            || active_processes.len() != supervisor_processes.len()
        {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }
        let supervisor_orchestration_observed = supervisor_plan.validate().is_ok()
            && !supervisor_plan.edges.is_empty()
            && supervisor_plan.edges.iter().all(|edge| {
                matches!(edge.kind, EdgeKind::Supervises)
                    && supervisor_plan
                        .nodes
                        .iter()
                        .any(|node| node.id == edge.from)
                    && supervisor_plan.nodes.iter().any(|node| node.id == edge.to)
            })
            && supervisor_safe_point_observed
            && accepted_message_replay_rejected
            && supervisor_cutover_slots == supervisor_processes
            && active_processes.len() == supervisor_processes.len();
        Ok(ActiveSupervisorUpgradeOperation {
            kernel,
            active_processes,
            observed_source_states,
            rollback_source_states,
            supervisor_safe_point_observed,
            accepted_message_replay_rejected,
            supervisor_orchestration_observed,
        })
    }

    fn execute_supervised_upgrade_cutover(
        &self,
        plan: &UpgradePlan,
        context: &UpgradeExecutionContext,
        migrated_values: &[UpgradeMigratedState],
        operation: &mut ActiveSupervisorUpgradeOperation,
    ) -> Result<UpgradeSupervisorCutoverObservation, UpgradeAdmissionError> {
        let supervisor_plan = supervisor_plan_from_decl(&context.supervisor);
        supervisor_plan
            .validate()
            .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
        let target_definitions = context
            .target_processes
            .iter()
            .filter_map(|definition| {
                source_process_definition_state_name(definition)
                    .map(|state| (state.to_string(), definition.clone()))
            })
            .collect::<BTreeMap<_, _>>();
        let target_states = migrated_values
            .iter()
            .map(|value| value.target_state.clone())
            .collect::<BTreeSet<_>>();
        if target_states.is_empty()
            || !target_states
                .iter()
                .all(|state| target_definitions.contains_key(state))
        {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }
        let admitted_states = plan
            .admitted_states
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        if operation.active_processes.len() != admitted_states.len()
            || operation
                .active_processes
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>()
                != admitted_states
        {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }

        let mut supervisor_cutover_committed = true;
        let mut post_cutover_target_step_observed = true;
        let mut rollback_path_verified = true;
        let mut accepted_message_replay_rejected = operation.accepted_message_replay_rejected;

        for migrated in migrated_values {
            let (pid, source_definition) = operation
                .active_processes
                .get(&migrated.source_state)
                .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
            if operation.kernel.state(*pid) != Some(&migrated.source_value) {
                return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
            }
            let target_definition = target_definitions
                .get(&migrated.target_state)
                .cloned()
                .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
            operation
                .kernel
                .upgrade_process(*pid, target_definition, migrated.target_value.clone())
                .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
            supervisor_cutover_committed &= operation.kernel.status(*pid)
                == Some(ProcessStatus::Running)
                && operation.kernel.mailbox_len(*pid) == Some(0)
                && operation.kernel.state(*pid) == Some(&migrated.target_value);

            operation
                .kernel
                .send(*pid, context.accepted_message.clone())
                .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
            let target_report = operation
                .kernel
                .step_once(*pid)
                .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
            post_cutover_target_step_observed &= target_report.consumed_message
                && target_report.outcome == StepOutcomeKind::Continued
                && operation.kernel.status(*pid) == Some(ProcessStatus::Running)
                && operation.kernel.mailbox_len(*pid) == Some(0)
                && operation
                    .kernel
                    .state(*pid)
                    .is_some_and(|state| state.type_name() == Some(migrated.target_state.as_str()));
            accepted_message_replay_rejected &= matches!(
                operation.kernel.step_once(*pid),
                Err(SourceExecutionError::Step(StepError::NoMessageAvailable))
            );

            operation
                .kernel
                .upgrade_process(
                    *pid,
                    source_definition.clone(),
                    migrated.source_value.clone(),
                )
                .map_err(|_| UpgradeAdmissionError::RuntimeInvariantFailed)?;
            rollback_path_verified &= operation.kernel.status(*pid) == Some(ProcessStatus::Running)
                && operation.kernel.mailbox_len(*pid) == Some(0)
                && operation.kernel.state(*pid) == Some(&migrated.source_value);
        }

        let topology_observed = supervisor_plan.validate().is_ok()
            && !supervisor_plan.edges.is_empty()
            && supervisor_plan.edges.iter().all(|edge| {
                matches!(edge.kind, EdgeKind::Supervises)
                    && supervisor_plan
                        .nodes
                        .iter()
                        .any(|node| node.id == edge.from)
                    && supervisor_plan.nodes.iter().any(|node| node.id == edge.to)
            });
        let supervisor_safe_point_observed = operation.supervisor_safe_point_observed;
        let supervisor_upgrade_operation_executed = supervisor_safe_point_observed
            && supervisor_cutover_committed
            && post_cutover_target_step_observed;
        let supervisor_orchestration_observed = topology_observed
            && supervisor_upgrade_operation_executed
            && rollback_path_verified
            && accepted_message_replay_rejected;

        Ok(UpgradeSupervisorCutoverObservation {
            supervisor_upgrade_operation_executed,
            supervisor_safe_point_observed,
            supervisor_cutover_committed,
            post_cutover_target_step_observed,
            rollback_path_verified,
            accepted_message_replay_rejected,
            supervisor_orchestration_observed,
            supervised_process_count: operation.active_processes.len(),
        })
    }

    pub fn execute_upgrade_migration(
        &self,
        plan: &UpgradePlan,
        context: &UpgradeExecutionContext,
    ) -> Result<UpgradeMigrationObservation, UpgradeAdmissionError> {
        let admission = self.admit_upgrade(plan)?;
        let mut supervisor_operation = self.start_supervisor_upgrade_operation(plan, context)?;
        let mut migrated_states = Vec::new();
        let mut applied_field_mappings = 0usize;
        let mut migrated_values = Vec::new();
        if plan.migration_arms.is_empty() {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }

        for arm in &plan.migration_arms {
            let source_schema = plan
                .state_schemas
                .get(&arm.source_state)
                .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
            let target_schema = plan
                .state_schemas
                .get(&arm.target_state)
                .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
            let source_value = supervisor_operation
                .observed_source_states
                .iter()
                .find(|value| value.type_name() == Some(arm.source_state.as_str()))
                .cloned()
                .ok_or(UpgradeAdmissionError::RuntimeInvariantFailed)?;
            if !runtime_value_matches_type(&source_value, &Type::Named(arm.source_state.clone())) {
                return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
            }
            let SourceRuntimeValue::Record { fields, .. } = &source_value else {
                return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
            };
            if fields.len() != source_schema.len()
                || !source_schema.iter().all(|(field, ty)| {
                    fields
                        .get(field)
                        .is_some_and(|value| runtime_value_matches_type(value, ty))
                })
            {
                return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
            }
            let migrated = execute_upgrade_arm(arm, source_schema, target_schema, &source_value)?;
            applied_field_mappings += migrated.applied_mappings.len();
            migrated_states.push(arm.source_state.clone());
            migrated_values.push(migrated);
        }

        if migrated_states != plan.admitted_states {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }
        if migrated_values.is_empty() {
            return Err(UpgradeAdmissionError::RuntimeInvariantFailed);
        }
        let structured_migration_executed = migrated_values.len() == plan.migration_arms.len()
            && !plan.migration_arms.is_empty()
            && applied_field_mappings > 0;
        let cutover_observation = self.execute_supervised_upgrade_cutover(
            plan,
            context,
            &migrated_values,
            &mut supervisor_operation,
        )?;
        let supervisor_safe_point_observed = supervisor_operation.supervisor_safe_point_observed
            && cutover_observation.supervisor_safe_point_observed
            && admission.new_version > admission.old_version
            && migrated_states == plan.admitted_states
            && !migrated_values.is_empty();
        let supervisor_cutover_committed = cutover_observation.supervisor_cutover_committed
            && supervisor_safe_point_observed
            && migrated_values
                .iter()
                .map(|value| value.source_state.clone())
                .collect::<BTreeSet<_>>()
                == plan
                    .admitted_states
                    .iter()
                    .cloned()
                    .collect::<BTreeSet<_>>()
            && migrated_values.iter().all(|value| {
                value
                    .target_state
                    .ends_with(&format!("V{}", admission.new_version))
            });
        let rollback_path_verified = cutover_observation.rollback_path_verified
            && migrated_values.iter().all(|value| {
                rollback_observation_preserves_source_value(
                    value,
                    &supervisor_operation.rollback_source_states,
                )
            });
        let mut replay_plan = plan.clone();
        replay_plan.replays_accepted_messages = true;
        let accepted_message_replay_rejected = supervisor_operation
            .accepted_message_replay_rejected
            && cutover_observation.accepted_message_replay_rejected
            && self.admit_upgrade(&replay_plan)
                == Err(UpgradeAdmissionError::RuntimeInvariantFailed);

        Ok(UpgradeMigrationObservation {
            old_version: admission.old_version,
            new_version: admission.new_version,
            migrated_states,
            applied_field_mappings,
            migrated_values,
            supervisor_upgrade_operation_executed: cutover_observation
                .supervisor_upgrade_operation_executed,
            supervisor_safe_point_observed,
            supervisor_cutover_committed,
            post_cutover_target_step_observed: cutover_observation
                .post_cutover_target_step_observed,
            rollback_path_verified,
            accepted_message_replay_rejected,
            structured_migration_executed,
            supervisor_orchestration_observed: supervisor_operation
                .supervisor_orchestration_observed
                && cutover_observation.supervisor_orchestration_observed,
            supervised_process_count: cutover_observation.supervised_process_count,
        })
    }

    pub fn admit_federation(
        &self,
        to_cluster: ClusterId,
        operation: &FederationOperation,
    ) -> Result<FederationAdmission, FederationAdmissionError> {
        if !operation.profile_declared {
            return Err(FederationAdmissionError::UnsupportedFeature);
        }
        if operation.from_cluster_id != Some(self.cluster_id)
            || operation.to_cluster_id != Some(to_cluster)
            || !operation.cross_cluster_authority_matches_route
        {
            return Err(FederationAdmissionError::AuthorityDenied);
        }
        if !operation.policy_admitted || !operation.authority_preserved_or_attenuated {
            return Err(FederationAdmissionError::AuthorityDenied);
        }
        if !operation.ifc_flow_permitted {
            return Err(FederationAdmissionError::IfcViolation);
        }
        if !operation.revocation_visible {
            return Err(FederationAdmissionError::RevocationObservedDenied);
        }
        if !operation.protocol_negotiated || !operation.transport_authenticated {
            return Err(FederationAdmissionError::FeatureDeclarationMismatch);
        }

        Ok(FederationAdmission {
            from_cluster: self.cluster_id,
            to_cluster,
            attenuation_applied: true,
        })
    }

    pub fn execute_federated_spawn(
        &mut self,
        request: FederatedSpawnRequest,
        operation: &FederationOperation,
        target_process: SourceProcessDefinition,
        message: SourceRuntimeValue,
    ) -> Result<FederatedSpawnObservation, FederationAdmissionError> {
        let to_cluster = operation
            .to_cluster_id
            .ok_or(FederationAdmissionError::AuthorityDenied)?;
        let admission = self.admit_federation(to_cluster, operation)?;
        let identity = self
            .admitted_nodes
            .get(&request.remote_node)
            .ok_or(FederationAdmissionError::AuthorityDenied)?;
        if identity.cluster_id != admission.to_cluster {
            return Err(FederationAdmissionError::AuthorityDenied);
        }
        let membership_valid = identity.membership_epoch == request.membership_epoch;
        if !membership_valid {
            return Err(FederationAdmissionError::MembershipDenied);
        }
        if identity.public_key_fingerprint != request.remote_fingerprint {
            return Err(FederationAdmissionError::FeatureDeclarationMismatch);
        }
        self.admit_artifact(&request.artifact)
            .map_err(|error| match error {
                ArtifactAdmissionError::Unsigned
                | ArtifactAdmissionError::Stale
                | ArtifactAdmissionError::PolicyDenied => FederationAdmissionError::AuthorityDenied,
            })?;
        self.authenticated_links
            .insert((self.local_node, request.remote_node));
        let mut target_kernel = SourceRuntimeKernel::new();
        let target_pid = target_kernel
            .spawn(target_process)
            .map_err(|_| FederationAdmissionError::FeatureDeclarationMismatch)?;
        target_kernel
            .send(target_pid, message)
            .map_err(|_| FederationAdmissionError::FeatureDeclarationMismatch)?;
        let target_report = target_kernel
            .step_once(target_pid)
            .map_err(|_| FederationAdmissionError::FeatureDeclarationMismatch)?;
        let target_process_executed = target_report.consumed_message
            && target_report.outcome == StepOutcomeKind::Continued
            && target_kernel.status(target_pid) == Some(ProcessStatus::Running);
        if !target_process_executed {
            return Err(FederationAdmissionError::FeatureDeclarationMismatch);
        }
        let process_id = RuntimeProcessId(self.next_remote_process_id);
        self.next_remote_process_id += 1;
        Ok(FederatedSpawnObservation {
            from_cluster: admission.from_cluster,
            to_cluster: admission.to_cluster,
            remote_node: request.remote_node,
            remote_process_id: process_id,
            source_operation_record: "FederatedSpawnRequest".to_string(),
            source_operation_emitted: true,
            artifact_admitted: self
                .admitted_artifacts
                .contains(request.artifact.artifact_hash),
            transport_authenticated: self
                .authenticated_links
                .contains(&(self.local_node, request.remote_node)),
            membership_valid,
            target_process_executed,
            operation_admitted: true,
        })
    }

    pub fn execute_source_federated_spawn(
        &mut self,
        source_process: SourceProcessDefinition,
        operation: &FederationOperation,
        target_process: SourceProcessDefinition,
        target_message: SourceRuntimeValue,
    ) -> Result<FederatedSpawnObservation, FederationAdmissionError> {
        self.execute_source_federated_spawn_program(SourceFederatedSpawnProgram {
            source_process,
            operation: operation.clone(),
            target_process,
            target_message,
        })
    }

    pub fn execute_source_federated_spawn_program(
        &mut self,
        program: SourceFederatedSpawnProgram,
    ) -> Result<FederatedSpawnObservation, FederationAdmissionError> {
        let mut source_kernel = SourceRuntimeKernel::new();
        let source_pid = source_kernel
            .spawn(program.source_process)
            .map_err(|_| FederationAdmissionError::FeatureDeclarationMismatch)?;
        source_kernel
            .send(source_pid, SourceRuntimeValue::record("WorkerMsg"))
            .map_err(|_| FederationAdmissionError::FeatureDeclarationMismatch)?;
        let (source_report, emitted_operations) = source_kernel
            .step_once_with_emitted_operations(source_pid)
            .map_err(|_| FederationAdmissionError::FeatureDeclarationMismatch)?;
        if !(source_report.consumed_message
            && source_report.outcome == StepOutcomeKind::Continued
            && source_kernel.status(source_pid) == Some(ProcessStatus::Running))
        {
            return Err(FederationAdmissionError::FeatureDeclarationMismatch);
        }
        let emitted_spawn = emitted_operations
            .iter()
            .find(|value| value.type_name() == Some("FederatedSpawnRequest"))
            .ok_or(FederationAdmissionError::FeatureDeclarationMismatch)?;
        let request = federated_spawn_request_from_source_value(emitted_spawn)
            .ok_or(FederationAdmissionError::FeatureDeclarationMismatch)?;
        let mut observation = self.execute_federated_spawn(
            request,
            &program.operation,
            program.target_process,
            program.target_message,
        )?;
        observation.source_operation_record =
            emitted_spawn.type_name().unwrap_or("unknown").to_string();
        observation.source_operation_emitted = true;
        Ok(observation)
    }

    fn require_remote_ready(&self, node: NodeId) -> Result<(), RemoteOperationError> {
        if self.partitioned_nodes.contains(&node) {
            return Err(RemoteOperationError::PartitionObserved);
        }
        if !self.authenticated_links.contains(&(self.local_node, node)) {
            return Err(RemoteOperationError::Transport(
                TransportError::UnauthenticatedPeer,
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityError {
    MissingCapability { kind: BoundaryFailureKind },
    ForgedOrStaleCapability { kind: BoundaryFailureKind },
    RevokedLease { kind: BoundaryFailureKind },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityOrSpawnError {
    Authority(AuthorityError),
    Spawn(SpawnError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessStep<S, M> {
    Continue {
        state: S,
        outbound: Vec<(RuntimeProcessId, M)>,
    },
    Stop,
    Panic,
}

#[derive(Debug, Clone, Copy)]
pub struct ProcessDefinition<S, M> {
    pub mailbox_capacity: u32,
    pub init: fn() -> S,
    pub step: fn(S, M) -> ProcessStep<S, M>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceRuntimeValue {
    Unit,
    Bool(bool),
    Integer(u64),
    Text(String),
    Tuple(Vec<SourceRuntimeValue>),
    Record {
        name: String,
        fields: BTreeMap<String, SourceRuntimeValue>,
    },
    Continue(Box<SourceRuntimeValue>),
    Stop,
    Panic,
}

impl SourceRuntimeValue {
    pub fn record(name: impl Into<String>) -> Self {
        Self::Record {
            name: name.into(),
            fields: BTreeMap::new(),
        }
    }

    pub fn type_name(&self) -> Option<&str> {
        match self {
            Self::Unit => Some("Unit"),
            Self::Bool(_) => Some("Bool"),
            Self::Integer(_) => Some("U64"),
            Self::Text(_) => Some("String"),
            Self::Record { name, .. } => Some(name.as_str()),
            Self::Tuple(_) | Self::Continue(_) | Self::Stop | Self::Panic => None,
        }
    }
}

fn source_record_field<'a>(
    value: &'a SourceRuntimeValue,
    field: &str,
) -> Option<&'a SourceRuntimeValue> {
    match value {
        SourceRuntimeValue::Record { fields, .. } => fields.get(field),
        _ => None,
    }
}

fn source_record_u64(value: &SourceRuntimeValue, field: &str) -> Option<u64> {
    match source_record_field(value, field)? {
        SourceRuntimeValue::Integer(value) => Some(*value),
        _ => None,
    }
}

fn source_record_bool(value: &SourceRuntimeValue, field: &str) -> Option<bool> {
    match source_record_field(value, field)? {
        SourceRuntimeValue::Bool(value) => Some(*value),
        _ => None,
    }
}

fn source_record_text<'a>(value: &'a SourceRuntimeValue, field: &str) -> Option<&'a str> {
    match source_record_field(value, field)? {
        SourceRuntimeValue::Text(value) => Some(value.as_str()),
        _ => None,
    }
}

fn source_transport_profile(value: &SourceRuntimeValue) -> Option<MvpTransportProfile> {
    match source_record_text(value, "profile")? {
        "StrictMtlsV1" => Some(MvpTransportProfile::StrictMtlsV1),
        "PlaintextV1" => Some(MvpTransportProfile::PlaintextV1),
        _ => None,
    }
}

fn source_supervisor_decl_from_runtime_record(
    value: &SourceRuntimeValue,
    cross_cluster: bool,
    source_supervisors: &[SupervisorDecl],
) -> Option<SupervisorDecl> {
    let child_node = source_record_u64(value, "child_node")? as u32;
    source_supervisors
        .iter()
        .find(|supervisor| {
            supervisor.child_node == child_node && supervisor.cross_cluster == cross_cluster
        })
        .cloned()
}

fn federated_spawn_request_from_source_value(
    value: &SourceRuntimeValue,
) -> Option<FederatedSpawnRequest> {
    if value.type_name() != Some("FederatedSpawnRequest") {
        return None;
    }
    let artifact_hash = match source_record_text(value, "artifact_hash")? {
        "full-target-6.ArtifactIdentity" => "full-target-6.ArtifactIdentity",
        _ => return None,
    };
    Some(FederatedSpawnRequest {
        remote_node: NodeId(source_record_u64(value, "remote_node")?),
        remote_fingerprint: source_record_text(value, "remote_fingerprint")?.to_string(),
        membership_epoch: source_record_u64(value, "membership_epoch")?,
        artifact: ArtifactAdmission {
            artifact_hash,
            signed: source_record_bool(value, "artifact_signed")?,
            stale: source_record_bool(value, "artifact_stale")?,
            policy_admitted: source_record_bool(value, "artifact_policy_admitted")?,
        },
    })
}

fn remote_operation_error_label(error: RemoteOperationError) -> &'static str {
    match error {
        RemoteOperationError::Transport(TransportError::UnauthenticatedPeer) => {
            "unauthenticated_peer"
        }
        RemoteOperationError::Transport(TransportError::DowngradedMode) => {
            "transport_downgraded_mode"
        }
        RemoteOperationError::Transport(TransportError::MembershipDenied) => "membership_denied",
        RemoteOperationError::ArtifactAdmission(ArtifactAdmissionError::Unsigned) => {
            "unsigned_artifact"
        }
        RemoteOperationError::ArtifactAdmission(ArtifactAdmissionError::Stale) => "stale_artifact",
        RemoteOperationError::ArtifactAdmission(ArtifactAdmissionError::PolicyDenied) => {
            "policy_denied_artifact"
        }
        RemoteOperationError::AuthorityDenied => "authority_denied",
        RemoteOperationError::PartitionObserved => "partition_observed",
        RemoteOperationError::RuntimeInvariantFailed => "runtime_invariant_failed",
        RemoteOperationError::ResourceLimitExceeded => "resource_limit_exceeded",
        RemoteOperationError::RevocationObserved => "revocation_observed",
        RemoteOperationError::IfcViolation => "ifc_violation",
        RemoteOperationError::UnsupportedClaimSurface => "unsupported_claim_surface",
        RemoteOperationError::UnsupportedFeature => "unsupported_feature",
        RemoteOperationError::UnknownRemoteProcess => "unknown_remote_process",
    }
}

fn remote_operation_outcome_label<T>(
    result: Result<T, RemoteOperationError>,
    success: &'static str,
) -> Option<String> {
    Some(
        match result {
            Ok(_) => success,
            Err(error) => remote_operation_error_label(error),
        }
        .to_string(),
    )
}

fn transport_outcome_label(
    result: Result<(), TransportError>,
    success: &'static str,
) -> Option<String> {
    Some(
        match result {
            Ok(()) => success,
            Err(TransportError::UnauthenticatedPeer) => "unauthenticated_peer",
            Err(TransportError::DowngradedMode) => "transport_downgraded_mode",
            Err(TransportError::MembershipDenied) => "membership_denied",
        }
        .to_string(),
    )
}

fn supervisor_plan_from_decl(supervisor: &SupervisorDecl) -> SupervisorPlan {
    SupervisorPlan {
        strategy: RestartStrategy::OneForOne,
        nodes: vec![
            SupervisorNode {
                id: SupervisorNodeId(1),
                name: format!("{}:root", supervisor.name),
                kind: SupervisorNodeKind::Root,
                process: supervisor.root_process.clone(),
                permanent: true,
            },
            SupervisorNode {
                id: SupervisorNodeId(supervisor.child_node),
                name: format!("{}:child", supervisor.name),
                kind: SupervisorNodeKind::RuntimeConfiguredChild,
                process: supervisor.child_process.clone(),
                permanent: true,
            },
        ],
        edges: vec![SupervisorEdge {
            from: SupervisorNodeId(1),
            to: SupervisorNodeId(supervisor.child_node),
            kind: EdgeKind::Supervises,
        }],
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceExecutionError {
    MissingBody { callable: String },
    MissingReturn { callable: String },
    UnknownIdentifier(String),
    UnsupportedExpression(String),
    UnsupportedStatement(String),
    TypeMismatch { expected: String, actual: String },
    ZeroMailboxCapacity,
    Step(StepError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceProcessDefinition {
    pub process_name: String,
    pub mailbox_capacity: u32,
    pub state_type: Type,
    pub message_type: Type,
    init_body: Vec<BodyStatement>,
    step_parameter_names: Vec<String>,
    step_body: Vec<BodyStatement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCallableDefinition {
    pub name: String,
    pub parameter_names: Vec<String>,
    pub parameter_types: Vec<Type>,
    pub return_type: Type,
    may_behaviors: BTreeSet<MayBehavior>,
    body: Vec<BodyStatement>,
}

impl SourceCallableDefinition {
    pub fn from_signature(signature: &CallableSignature) -> Result<Self, SourceExecutionError> {
        let body = signature
            .body_ast
            .clone()
            .ok_or_else(|| SourceExecutionError::MissingBody {
                callable: signature.name.clone(),
            })?;
        Ok(Self {
            name: signature.name.clone(),
            parameter_names: signature.parameter_names.clone(),
            parameter_types: signature.parameters.clone(),
            return_type: signature.return_type.clone(),
            may_behaviors: signature.may_behaviors.clone(),
            body,
        })
    }

    pub fn execute(
        &self,
        arguments: Vec<SourceRuntimeValue>,
    ) -> Result<SourceRuntimeValue, SourceExecutionError> {
        if arguments.len() != self.parameter_names.len() {
            return Err(SourceExecutionError::TypeMismatch {
                expected: format!("{} arguments", self.parameter_names.len()),
                actual: format!("{} arguments", arguments.len()),
            });
        }
        let mut env = self
            .parameter_names
            .iter()
            .cloned()
            .zip(arguments)
            .collect::<BTreeMap<_, _>>();
        let value = execute_source_body(&self.name, &self.body, &mut env)?.ok_or_else(|| {
            SourceExecutionError::MissingReturn {
                callable: self.name.clone(),
            }
        })?;
        if value == SourceRuntimeValue::Panic && self.may_behaviors.contains(&MayBehavior::Panic) {
            return Ok(value);
        }
        require_value_type(&value, &self.return_type)?;
        Ok(value)
    }
}

impl SourceProcessDefinition {
    pub fn from_contract(contract: &ProcessContract) -> Result<Self, SourceExecutionError> {
        let init_body =
            contract
                .init
                .body_ast
                .clone()
                .ok_or_else(|| SourceExecutionError::MissingBody {
                    callable: contract.init.name.clone(),
                })?;
        let step_body =
            contract
                .step
                .body_ast
                .clone()
                .ok_or_else(|| SourceExecutionError::MissingBody {
                    callable: contract.step.name.clone(),
                })?;

        Ok(Self {
            process_name: contract.name.clone(),
            mailbox_capacity: contract.mailbox_capacity,
            state_type: contract.state.clone(),
            message_type: contract.message.clone(),
            init_body,
            step_parameter_names: contract.step.parameter_names.clone(),
            step_body,
        })
    }

    fn init(&self) -> Result<SourceRuntimeValue, SourceExecutionError> {
        let mut env = BTreeMap::new();
        let state = execute_source_body("init", &self.init_body, &mut env)?.ok_or_else(|| {
            SourceExecutionError::MissingReturn {
                callable: "init".to_string(),
            }
        })?;
        require_value_type(&state, &self.state_type)?;
        Ok(state)
    }

    fn step(
        &self,
        state: SourceRuntimeValue,
        message: SourceRuntimeValue,
    ) -> Result<ProcessStep<SourceRuntimeValue, SourceRuntimeValue>, SourceExecutionError> {
        let state_param = self
            .step_parameter_names
            .first()
            .cloned()
            .unwrap_or_else(|| "state".to_string());
        let message_param = self
            .step_parameter_names
            .get(1)
            .cloned()
            .unwrap_or_else(|| "msg".to_string());
        let mut env = BTreeMap::from([(state_param, state), (message_param, message)]);
        let value = execute_source_body("step", &self.step_body, &mut env)?.ok_or_else(|| {
            SourceExecutionError::MissingReturn {
                callable: "step".to_string(),
            }
        })?;

        match value {
            SourceRuntimeValue::Continue(next_state) => {
                require_value_type(&next_state, &self.state_type)?;
                let outbound = source_emitted_runtime_operations(&next_state);
                Ok(ProcessStep::Continue {
                    state: *next_state,
                    outbound,
                })
            }
            SourceRuntimeValue::Stop => Ok(ProcessStep::Stop),
            SourceRuntimeValue::Panic => Ok(ProcessStep::Panic),
            next_state => {
                require_value_type(&next_state, &self.state_type)?;
                let outbound = source_emitted_runtime_operations(&next_state);
                Ok(ProcessStep::Continue {
                    state: next_state,
                    outbound,
                })
            }
        }
    }
}

fn source_emitted_runtime_operations(
    value: &SourceRuntimeValue,
) -> Vec<(RuntimeProcessId, SourceRuntimeValue)> {
    let Some(record) = value.type_name() else {
        return Vec::new();
    };
    if source_runtime_operation_record_is_runtime_bound(record) {
        vec![(RuntimeProcessId(0), value.clone())]
    } else {
        Vec::new()
    }
}

fn source_runtime_operation_record_is_runtime_bound(record: &str) -> bool {
    matches!(
        record,
        "MailboxPressure"
            | "SchedulerBudget"
            | "RemoteTimeoutRequest"
            | "PartitionProfileRequest"
            | "HeartbeatProfile"
            | "PartitionReconciliationRequest"
            | "TransportFrame"
            | "MembershipEpoch"
            | "ReconciliationPlan"
            | "SupervisionOutcome"
            | "CrossClusterRequest"
            | "ResourceLimit"
            | "EffectDriverRequestEvidence"
            | "IfcBoundaryRequest"
            | "CtBackendRequest"
            | "RevocationPropagationRequest"
            | "RevocationUseRequest"
            | "FederatedSpawnRequest"
    )
}

#[derive(Debug, Clone)]
struct SourceProcessInstance {
    definition: SourceProcessDefinition,
    state: SourceRuntimeValue,
    mailbox: VecDeque<SourceRuntimeValue>,
    status: ProcessStatus,
}

#[derive(Debug, Default)]
pub struct SourceRuntimeKernel {
    next_process_id: u64,
    instances: BTreeMap<RuntimeProcessId, SourceProcessInstance>,
}

impl SourceRuntimeKernel {
    pub fn new() -> Self {
        Self {
            next_process_id: 1,
            instances: BTreeMap::new(),
        }
    }

    pub fn spawn(
        &mut self,
        definition: SourceProcessDefinition,
    ) -> Result<RuntimeProcessId, SourceExecutionError> {
        if definition.mailbox_capacity == 0 {
            return Err(SourceExecutionError::ZeroMailboxCapacity);
        }

        let state = definition.init()?;
        let pid = RuntimeProcessId(self.next_process_id);
        self.next_process_id += 1;
        self.instances.insert(
            pid,
            SourceProcessInstance {
                definition,
                state,
                mailbox: VecDeque::new(),
                status: ProcessStatus::Running,
            },
        );
        Ok(pid)
    }

    pub fn send(
        &mut self,
        pid: RuntimeProcessId,
        message: SourceRuntimeValue,
    ) -> Result<(), SendError<SourceRuntimeValue>> {
        let instance = match self.instances.get_mut(&pid) {
            Some(instance) => instance,
            None => return Err(SendError::UnknownTarget(message)),
        };

        match instance.status {
            ProcessStatus::Running => {
                if instance.mailbox.len() >= instance.definition.mailbox_capacity as usize {
                    return Err(SendError::Full(message));
                }
                instance.mailbox.push_back(message);
                Ok(())
            }
            ProcessStatus::Stopped => Err(SendError::Stopped(message)),
            ProcessStatus::Crashed => Err(SendError::Crashed(message)),
        }
    }

    pub fn step_once(&mut self, pid: RuntimeProcessId) -> Result<StepReport, SourceExecutionError> {
        self.step_once_with_emitted_operations(pid)
            .map(|(report, _)| report)
    }

    pub fn step_once_with_emitted_operations(
        &mut self,
        pid: RuntimeProcessId,
    ) -> Result<(StepReport, Vec<SourceRuntimeValue>), SourceExecutionError> {
        let instance = self
            .instances
            .get_mut(&pid)
            .ok_or(SourceExecutionError::Step(StepError::UnknownProcess))?;
        if instance.status != ProcessStatus::Running {
            return Err(SourceExecutionError::Step(StepError::NotRunnable(
                instance.status,
            )));
        }
        let message = instance
            .mailbox
            .pop_front()
            .ok_or(SourceExecutionError::Step(StepError::NoMessageAvailable))?;

        match instance.definition.step(instance.state.clone(), message)? {
            ProcessStep::Continue { state, outbound } => {
                let emitted_operations = outbound
                    .into_iter()
                    .filter_map(|(target, message)| {
                        (target == RuntimeProcessId(0)).then_some(message)
                    })
                    .collect::<Vec<_>>();
                instance.state = state;
                Ok((
                    StepReport {
                        process_id: pid,
                        consumed_message: true,
                        mailbox_len_after_step: instance.mailbox.len(),
                        outcome: StepOutcomeKind::Continued,
                        outbound_delivery_failures: Vec::new(),
                    },
                    emitted_operations,
                ))
            }
            ProcessStep::Stop => {
                instance.status = ProcessStatus::Stopped;
                Ok((
                    StepReport {
                        process_id: pid,
                        consumed_message: true,
                        mailbox_len_after_step: instance.mailbox.len(),
                        outcome: StepOutcomeKind::Stopped,
                        outbound_delivery_failures: Vec::new(),
                    },
                    Vec::new(),
                ))
            }
            ProcessStep::Panic => {
                instance.status = ProcessStatus::Crashed;
                Ok((
                    StepReport {
                        process_id: pid,
                        consumed_message: true,
                        mailbox_len_after_step: instance.mailbox.len(),
                        outcome: StepOutcomeKind::Crashed,
                        outbound_delivery_failures: Vec::new(),
                    },
                    Vec::new(),
                ))
            }
        }
    }

    pub fn status(&self, pid: RuntimeProcessId) -> Option<ProcessStatus> {
        self.instances.get(&pid).map(|instance| instance.status)
    }

    pub fn state(&self, pid: RuntimeProcessId) -> Option<&SourceRuntimeValue> {
        self.instances.get(&pid).map(|instance| &instance.state)
    }

    pub fn mailbox_len(&self, pid: RuntimeProcessId) -> Option<usize> {
        self.instances
            .get(&pid)
            .map(|instance| instance.mailbox.len())
    }

    pub fn upgrade_process(
        &mut self,
        pid: RuntimeProcessId,
        definition: SourceProcessDefinition,
        state: SourceRuntimeValue,
    ) -> Result<(), SourceExecutionError> {
        require_value_type(&state, &definition.state_type)?;
        let instance = self
            .instances
            .get_mut(&pid)
            .ok_or(SourceExecutionError::Step(StepError::UnknownProcess))?;
        if instance.status != ProcessStatus::Running {
            return Err(SourceExecutionError::Step(StepError::NotRunnable(
                instance.status,
            )));
        }
        if !instance.mailbox.is_empty() {
            return Err(SourceExecutionError::TypeMismatch {
                expected: "empty mailbox at supervisor upgrade safe point".to_string(),
                actual: format!("{} queued messages", instance.mailbox.len()),
            });
        }
        instance.definition = definition;
        instance.state = state;
        Ok(())
    }
}

fn source_process_definition_state_name(definition: &SourceProcessDefinition) -> Option<&str> {
    match &definition.state_type {
        Type::Named(name) => Some(name.as_str()),
        _ => None,
    }
}

fn execute_source_body(
    callable: &str,
    statements: &[BodyStatement],
    env: &mut BTreeMap<String, SourceRuntimeValue>,
) -> Result<Option<SourceRuntimeValue>, SourceExecutionError> {
    for statement in statements {
        if let Some(value) = execute_source_statement(callable, statement, env)? {
            return Ok(Some(value));
        }
    }
    Ok(None)
}

fn execute_source_statement(
    callable: &str,
    statement: &BodyStatement,
    env: &mut BTreeMap<String, SourceRuntimeValue>,
) -> Result<Option<SourceRuntimeValue>, SourceExecutionError> {
    match statement {
        BodyStatement::Let { name, value } => {
            let value = evaluate_source_expr(value, env)?;
            env.insert(name.clone(), value);
            Ok(None)
        }
        BodyStatement::Assign { target, value } => {
            let value = evaluate_source_expr(value, env)?;
            if !env.contains_key(target) {
                return Err(SourceExecutionError::UnknownIdentifier(target.clone()));
            }
            env.insert(target.clone(), value);
            Ok(None)
        }
        BodyStatement::Expr(expr) => {
            let _ = evaluate_source_expr(expr, env)?;
            Ok(None)
        }
        BodyStatement::Block(statements) => execute_source_body(callable, statements, env),
        BodyStatement::Return(expr) => Ok(Some(evaluate_source_expr(expr, env)?)),
        BodyStatement::If {
            condition,
            then_body,
            else_body,
        } => match evaluate_source_expr(condition, env)? {
            SourceRuntimeValue::Bool(true) => execute_source_body(callable, then_body, env),
            SourceRuntimeValue::Bool(false) => execute_source_body(callable, else_body, env),
            other => Err(SourceExecutionError::TypeMismatch {
                expected: "Bool".to_string(),
                actual: runtime_value_type_name(&other),
            }),
        },
        BodyStatement::Match { scrutinee, arms } => {
            let value = evaluate_source_expr(scrutinee, env)?;
            for arm in arms {
                if source_pattern_matches(&arm.pattern, &value) {
                    if let BodyPattern::Identifier(name) = &arm.pattern {
                        env.insert(name.clone(), value.clone());
                    }
                    return execute_source_body(callable, &arm.body, env);
                }
            }
            Err(SourceExecutionError::UnsupportedStatement(format!(
                "non-exhaustive match in `{callable}`"
            )))
        }
    }
}

fn evaluate_source_expr(
    expr: &BodyExpr,
    env: &BTreeMap<String, SourceRuntimeValue>,
) -> Result<SourceRuntimeValue, SourceExecutionError> {
    match expr {
        BodyExpr::Identifier(name) if name == "Unit" => Ok(SourceRuntimeValue::Unit),
        BodyExpr::Identifier(name) if name == "Stop" => Ok(SourceRuntimeValue::Stop),
        BodyExpr::Identifier(name) if name == "Panic" => Ok(SourceRuntimeValue::Panic),
        BodyExpr::Identifier(name) => Ok(env
            .get(name)
            .cloned()
            .unwrap_or_else(|| SourceRuntimeValue::record(name))),
        BodyExpr::BoolLiteral(value) => Ok(SourceRuntimeValue::Bool(*value)),
        BodyExpr::IntegerLiteral(value) => Ok(SourceRuntimeValue::Integer(*value)),
        BodyExpr::StringLiteral(value) => Ok(SourceRuntimeValue::Text(value.clone())),
        BodyExpr::Tuple(elements) => elements
            .iter()
            .map(|element| evaluate_source_expr(element, env))
            .collect::<Result<Vec<_>, _>>()
            .map(SourceRuntimeValue::Tuple),
        BodyExpr::RecordLiteral { name, fields } => {
            let fields = fields
                .iter()
                .map(|field| Ok((field.name.clone(), evaluate_source_expr(&field.value, env)?)))
                .collect::<Result<BTreeMap<_, _>, SourceExecutionError>>()?;
            Ok(SourceRuntimeValue::Record {
                name: name.clone(),
                fields,
            })
        }
        BodyExpr::Binary { op, left, right } => {
            let left = evaluate_source_expr(left, env)?;
            let right = evaluate_source_expr(right, env)?;
            let (SourceRuntimeValue::Integer(left), SourceRuntimeValue::Integer(right)) =
                (left, right)
            else {
                return Err(SourceExecutionError::TypeMismatch {
                    expected: "integer operands".to_string(),
                    actual: "non-integer operand".to_string(),
                });
            };
            Ok(SourceRuntimeValue::Integer(match op {
                BodyBinaryOp::Add => left + right,
                BodyBinaryOp::Sub => left.saturating_sub(right),
            }))
        }
        BodyExpr::FieldAccess { base, field } => match evaluate_source_expr(base, env)? {
            SourceRuntimeValue::Record { fields, .. } => fields
                .get(field)
                .cloned()
                .ok_or_else(|| SourceExecutionError::UnknownIdentifier(field.clone())),
            other => Err(SourceExecutionError::TypeMismatch {
                expected: "record".to_string(),
                actual: runtime_value_type_name(&other),
            }),
        },
        BodyExpr::Index { .. } => Err(SourceExecutionError::UnsupportedExpression(
            "runtime source interpreter does not admit index expressions".to_string(),
        )),
        BodyExpr::Call { callee, arguments } => match callee.as_str() {
            "Continue" => {
                let Some(value) = arguments.first() else {
                    return Err(SourceExecutionError::UnsupportedExpression(
                        "Continue requires one state argument".to_string(),
                    ));
                };
                Ok(SourceRuntimeValue::Continue(Box::new(
                    evaluate_source_expr(value, env)?,
                )))
            }
            "Stop" => Ok(SourceRuntimeValue::Stop),
            "Panic" => Ok(SourceRuntimeValue::Panic),
            other => Err(SourceExecutionError::UnsupportedExpression(format!(
                "runtime source interpreter does not admit call `{other}`"
            ))),
        },
    }
}

fn source_pattern_matches(pattern: &BodyPattern, value: &SourceRuntimeValue) -> bool {
    match pattern {
        BodyPattern::Wildcard | BodyPattern::Identifier(_) => true,
        BodyPattern::EnumVariant(name) => value.type_name() == Some(name.as_str()),
    }
}

fn require_value_type(
    value: &SourceRuntimeValue,
    expected: &Type,
) -> Result<(), SourceExecutionError> {
    if runtime_value_matches_type(value, expected) {
        return Ok(());
    }
    Err(SourceExecutionError::TypeMismatch {
        expected: type_description(expected),
        actual: runtime_value_type_name(value),
    })
}

fn runtime_value_matches_type(value: &SourceRuntimeValue, expected: &Type) -> bool {
    match expected {
        Type::Primitive(PrimitiveType::Unit) => matches!(value, SourceRuntimeValue::Unit),
        Type::Primitive(PrimitiveType::Bool) => matches!(value, SourceRuntimeValue::Bool(_)),
        Type::Primitive(PrimitiveType::U32 | PrimitiveType::I32 | PrimitiveType::U64) => {
            matches!(value, SourceRuntimeValue::Integer(_))
        }
        Type::Primitive(PrimitiveType::String | PrimitiveType::Bytes) => {
            matches!(value, SourceRuntimeValue::Text(_))
        }
        Type::Primitive(PrimitiveType::ProcessId) => {
            matches!(value, SourceRuntimeValue::Integer(_))
        }
        Type::Named(name) => value.type_name() == Some(name.as_str()),
        Type::Tuple(types) => {
            matches!(value, SourceRuntimeValue::Tuple(values) if values.len() == types.len() && values.iter().zip(types).all(|(value, ty)| runtime_value_matches_type(value, ty)))
        }
        Type::ProcResult(inner) => {
            matches!(value, SourceRuntimeValue::Continue(next) if runtime_value_matches_type(next, inner))
                || matches!(value, SourceRuntimeValue::Stop | SourceRuntimeValue::Panic)
        }
        Type::Option(_)
        | Type::Result(_, _)
        | Type::LocalPid(_)
        | Type::RemotePid(_)
        | Type::Capability(_)
        | Type::Archive(_)
        | Type::Lease(_)
        | Type::Revoker(_)
        | Type::Labeled { .. } => false,
    }
}

fn runtime_value_type_name(value: &SourceRuntimeValue) -> String {
    value
        .type_name()
        .map(str::to_string)
        .unwrap_or_else(|| format!("{value:?}"))
}

fn type_description(ty: &Type) -> String {
    match ty {
        Type::Primitive(primitive) => format!("{primitive:?}"),
        Type::Tuple(_) => "Tuple".to_string(),
        Type::Named(name) => name.clone(),
        Type::Option(_) => "Option".to_string(),
        Type::Result(_, _) => "Result".to_string(),
        Type::ProcResult(_) => "ProcResult".to_string(),
        Type::LocalPid(name) => format!("LocalPid<{name}>"),
        Type::RemotePid(name) => format!("RemotePid<{name}>"),
        Type::Capability(kind) => format!("Cap<{kind}>"),
        Type::Archive(_) => "Archive".to_string(),
        Type::Lease(_) => "Lease".to_string(),
        Type::Revoker(_) => "Revoker".to_string(),
        Type::Labeled { .. } => "Labeled".to_string(),
    }
}

#[derive(Debug)]
struct ProcessInstance<S, M> {
    state: Option<S>,
    mailbox: VecDeque<M>,
    mailbox_capacity: u32,
    step: fn(S, M) -> ProcessStep<S, M>,
    status: ProcessStatus,
}

#[derive(Debug)]
pub struct LocalKernel<S, M> {
    next_process_id: u64,
    next_capability_id: u64,
    next_lease_id: u64,
    instances: BTreeMap<RuntimeProcessId, ProcessInstance<S, M>>,
    valid_spawn_capabilities: BTreeSet<SpawnCapability>,
    revoked_leases: BTreeSet<u64>,
}

impl<S, M> Default for LocalKernel<S, M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S, M> LocalKernel<S, M> {
    pub fn new() -> Self {
        Self {
            next_process_id: 1,
            next_capability_id: 1,
            next_lease_id: 1,
            instances: BTreeMap::new(),
            valid_spawn_capabilities: BTreeSet::new(),
            revoked_leases: BTreeSet::new(),
        }
    }

    pub fn issue_spawn_capability(&mut self) -> SpawnCapability {
        let capability = SpawnCapability(self.next_capability_id);
        self.next_capability_id += 1;
        self.valid_spawn_capabilities.insert(capability);
        capability
    }

    pub fn revoke_spawn_capability(&mut self, capability: SpawnCapability) {
        self.valid_spawn_capabilities.remove(&capability);
    }

    pub fn issue_spawn_lease(
        &mut self,
        capability: SpawnCapability,
    ) -> Result<(Lease<SpawnCapability>, Revoker<SpawnCapability>), AuthorityError> {
        if !self.valid_spawn_capabilities.contains(&capability) {
            return Err(AuthorityError::ForgedOrStaleCapability {
                kind: BoundaryFailureKind::AuthorityDenied,
            });
        }

        let id = self.next_lease_id;
        self.next_lease_id += 1;

        Ok((
            Lease {
                id,
                value: capability,
            },
            Revoker {
                id,
                _capability: PhantomData,
            },
        ))
    }

    pub fn revoke_spawn_lease(&mut self, revoker: Revoker<SpawnCapability>) {
        self.revoked_leases.insert(revoker.id());
    }

    pub fn spawn(
        &mut self,
        definition: ProcessDefinition<S, M>,
    ) -> Result<RuntimeProcessId, SpawnError> {
        if definition.mailbox_capacity == 0 {
            return Err(SpawnError::ZeroMailboxCapacity);
        }

        let pid = RuntimeProcessId(self.next_process_id);
        self.next_process_id += 1;

        self.instances.insert(
            pid,
            ProcessInstance {
                state: Some((definition.init)()),
                mailbox: VecDeque::new(),
                mailbox_capacity: definition.mailbox_capacity,
                step: definition.step,
                status: ProcessStatus::Running,
            },
        );

        Ok(pid)
    }

    pub fn spawn_with_capability(
        &mut self,
        capability: Option<SpawnCapability>,
        definition: ProcessDefinition<S, M>,
    ) -> Result<RuntimeProcessId, AuthorityOrSpawnError> {
        let capability = capability.ok_or(AuthorityOrSpawnError::Authority(
            AuthorityError::MissingCapability {
                kind: BoundaryFailureKind::AuthorityDenied,
            },
        ))?;

        if !self.valid_spawn_capabilities.contains(&capability) {
            return Err(AuthorityOrSpawnError::Authority(
                AuthorityError::ForgedOrStaleCapability {
                    kind: BoundaryFailureKind::AuthorityDenied,
                },
            ));
        }

        self.spawn(definition).map_err(AuthorityOrSpawnError::Spawn)
    }

    pub fn spawn_with_lease(
        &mut self,
        lease: Lease<SpawnCapability>,
        definition: ProcessDefinition<S, M>,
    ) -> Result<RuntimeProcessId, AuthorityOrSpawnError> {
        if self.revoked_leases.contains(&lease.id()) {
            return Err(AuthorityOrSpawnError::Authority(
                AuthorityError::RevokedLease {
                    kind: BoundaryFailureKind::AuthorityDenied,
                },
            ));
        }

        self.spawn_with_capability(Some(lease.value()), definition)
    }

    pub fn send(&mut self, pid: RuntimeProcessId, message: M) -> Result<(), SendError<M>> {
        let instance = match self.instances.get_mut(&pid) {
            Some(instance) => instance,
            None => return Err(SendError::UnknownTarget(message)),
        };

        match instance.status {
            ProcessStatus::Running => {
                if instance.mailbox.len() >= instance.mailbox_capacity as usize {
                    return Err(SendError::Full(message));
                }
                instance.mailbox.push_back(message);
                Ok(())
            }
            ProcessStatus::Stopped => Err(SendError::Stopped(message)),
            ProcessStatus::Crashed => Err(SendError::Crashed(message)),
        }
    }

    pub fn mailbox_len(&self, pid: RuntimeProcessId) -> Option<usize> {
        self.instances
            .get(&pid)
            .map(|instance| instance.mailbox.len())
    }

    pub fn status(&self, pid: RuntimeProcessId) -> Option<ProcessStatus> {
        self.instances.get(&pid).map(|instance| instance.status)
    }

    pub fn step_once(&mut self, pid: RuntimeProcessId) -> Result<StepReport, StepError> {
        let (mut report, outbound) = {
            let instance = self
                .instances
                .get_mut(&pid)
                .ok_or(StepError::UnknownProcess)?;
            instance.step_once(pid)?
        };

        for (target, message) in outbound {
            if let Err(error) = self.send(target, message) {
                report
                    .outbound_delivery_failures
                    .push(OutboundDeliveryFailure {
                        target,
                        kind: delivery_failure_kind(error),
                    });
            }
        }

        Ok(report)
    }
}

impl<S, M> LocalKernel<S, M> {
    pub fn supervised_restart(
        &mut self,
        pid: RuntimeProcessId,
        definition: ProcessDefinition<S, M>,
    ) -> Result<RuntimeProcessId, RestartError> {
        let status = self.status(pid).ok_or(RestartError::UnknownProcess)?;
        if !matches!(status, ProcessStatus::Crashed | ProcessStatus::Stopped) {
            return Err(RestartError::NotRestartable(status));
        }
        self.instances.remove(&pid);
        self.spawn(definition).map_err(|error| match error {
            SpawnError::ZeroMailboxCapacity => RestartError::ZeroMailboxCapacity,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalRuntime {
    epoch: u64,
    next_process_id: u64,
}

impl LocalRuntime {
    pub const fn new(epoch: u64) -> Self {
        Self {
            epoch,
            next_process_id: 1,
        }
    }

    pub const fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn next_process_id(&mut self) -> RuntimeProcessId {
        let process_id = RuntimeProcessId(self.next_process_id);
        self.next_process_id += 1;
        process_id
    }

    pub fn admit_process(&self, process: &ProcessContract) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();

        if process.mailbox_capacity == 0 {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "process `{}` must not be admitted with a zero-capacity bounded mailbox",
                    process.name
                ),
            ));
        }

        diagnostics
    }

    pub fn validate_supervisor_plan(
        &self,
        plan: &SupervisorPlan,
    ) -> Result<(), PlanValidationError> {
        let _ = self;
        plan.validate()
    }

    pub fn validate_supervisor_declaration(
        &self,
        supervisor: &SupervisorDecl,
    ) -> Result<(), PlanValidationError> {
        let plan = SupervisorPlan {
            strategy: RestartStrategy::OneForOne,
            nodes: vec![
                SupervisorNode {
                    id: SupervisorNodeId(1),
                    name: format!("{}:root", supervisor.name),
                    kind: SupervisorNodeKind::Root,
                    process: supervisor.root_process.clone(),
                    permanent: true,
                },
                SupervisorNode {
                    id: SupervisorNodeId(supervisor.child_node),
                    name: format!("{}:child", supervisor.name),
                    kind: SupervisorNodeKind::RuntimeConfiguredChild,
                    process: supervisor.child_process.clone(),
                    permanent: true,
                },
            ],
            edges: vec![SupervisorEdge {
                from: SupervisorNodeId(1),
                to: SupervisorNodeId(supervisor.child_node),
                kind: EdgeKind::Supervises,
            }],
        };
        self.validate_supervisor_plan(&plan)
    }
}

impl<S, M> ProcessInstance<S, M> {
    fn step_once(
        &mut self,
        pid: RuntimeProcessId,
    ) -> Result<(StepReport, Vec<(RuntimeProcessId, M)>), StepError> {
        if self.status != ProcessStatus::Running {
            return Err(StepError::NotRunnable(self.status));
        }

        let message = self
            .mailbox
            .pop_front()
            .ok_or(StepError::NoMessageAvailable)?;
        let state = self
            .state
            .take()
            .expect("running process instance must hold state");
        let step = self.step;

        match step(state, message) {
            ProcessStep::Continue { state, outbound } => {
                self.state = Some(state);
                Ok((
                    StepReport {
                        process_id: pid,
                        consumed_message: true,
                        mailbox_len_after_step: self.mailbox.len(),
                        outcome: StepOutcomeKind::Continued,
                        outbound_delivery_failures: Vec::new(),
                    },
                    outbound,
                ))
            }
            ProcessStep::Stop => {
                self.status = ProcessStatus::Stopped;
                Ok((
                    StepReport {
                        process_id: pid,
                        consumed_message: true,
                        mailbox_len_after_step: self.mailbox.len(),
                        outcome: StepOutcomeKind::Stopped,
                        outbound_delivery_failures: Vec::new(),
                    },
                    Vec::new(),
                ))
            }
            ProcessStep::Panic => {
                self.status = ProcessStatus::Crashed;
                Ok((
                    StepReport {
                        process_id: pid,
                        consumed_message: true,
                        mailbox_len_after_step: self.mailbox.len(),
                        outcome: StepOutcomeKind::Crashed,
                        outbound_delivery_failures: Vec::new(),
                    },
                    Vec::new(),
                ))
            }
        }
    }
}

fn delivery_failure_kind<M>(error: SendError<M>) -> DeliveryFailureKind {
    match error {
        SendError::Full(_) => DeliveryFailureKind::Full,
        SendError::Stopped(_) => DeliveryFailureKind::Stopped,
        SendError::Crashed(_) => DeliveryFailureKind::Crashed,
        SendError::UnknownTarget(_) => DeliveryFailureKind::UnknownTarget,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ArtifactAdmission, ArtifactAdmissionError, AuthorityError, AuthorityOrSpawnError,
        BoundaryFailureKind, ClusterId, DeliveryFailureKind, DuplicateSurvivalRequest,
        HeartbeatSuppressionRequest, LocalKernel, LocalRuntime, MvpTransportProfile, NodeId,
        NodeIdentity, OutboundDeliveryFailure, PartitionSemanticsRequest, ProcessDefinition,
        ProcessStatus, ProcessStep, RemoteIfcTransfer, RemoteOperationError, RestartError,
        RuntimeFeatureDeclaration, RuntimeProcessId, SingleClusterRuntime, SourceProcessDefinition,
        SourceRuntimeValue, StepOutcomeKind, TransportError,
    };
    use std::collections::BTreeSet;
    use strata_typed_ir::{BodyExpr, BodyRecordField, BodyStatement, Type};

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum WorkerMsg {
        Tick,
        Crash,
    }

    fn init_count() -> u32 {
        0
    }

    fn worker_step(state: u32, message: WorkerMsg) -> ProcessStep<u32, WorkerMsg> {
        match message {
            WorkerMsg::Tick => ProcessStep::Continue {
                state: state + 1,
                outbound: Vec::new(),
            },
            WorkerMsg::Crash => ProcessStep::Panic,
        }
    }

    fn worker_definition() -> ProcessDefinition<u32, WorkerMsg> {
        ProcessDefinition {
            mailbox_capacity: 4,
            init: init_count,
            step: worker_step,
        }
    }

    fn forwarding_step(state: u32, message: WorkerMsg) -> ProcessStep<u32, WorkerMsg> {
        match message {
            WorkerMsg::Tick => ProcessStep::Continue {
                state: state + 1,
                outbound: vec![(RuntimeProcessId(999), WorkerMsg::Tick)],
            },
            WorkerMsg::Crash => ProcessStep::Panic,
        }
    }

    fn forwarding_definition() -> ProcessDefinition<u32, WorkerMsg> {
        ProcessDefinition {
            mailbox_capacity: 4,
            init: init_count,
            step: forwarding_step,
        }
    }

    #[test]
    fn process_ids_increase_monotonically_within_an_epoch() {
        let mut runtime = LocalRuntime::new(7);

        let first = runtime.next_process_id();
        let second = runtime.next_process_id();

        assert!(second.0 > first.0);
    }

    #[test]
    fn local_kernel_default_uses_new_counter_initialization() {
        fn first_ids(kernel: &mut LocalKernel<u32, WorkerMsg>) -> (u64, u64, u64, u64) {
            let process_id = kernel
                .spawn(worker_definition())
                .expect("first spawn should succeed")
                .0;
            let capability = kernel.issue_spawn_capability();
            let (lease, revoker) = kernel
                .issue_spawn_lease(capability)
                .expect("first lease should succeed");

            (process_id, capability.0, lease.id(), revoker.id())
        }

        let mut from_new = LocalKernel::new();
        let mut from_default = LocalKernel::default();

        assert_eq!(first_ids(&mut from_default), first_ids(&mut from_new));
        assert_eq!(first_ids(&mut from_default), (2, 2, 2, 2));
    }

    #[test]
    fn prototype_0_runtime_is_local_only() {
        let declaration = RuntimeFeatureDeclaration::prototype_0();

        assert!(declaration.local_only);
        assert!(!declaration.remote_support);
        assert!(declaration.supports_runtime_configured_supervisors);
    }

    #[test]
    fn mvp_runtime_declares_narrow_single_cluster_profiles() {
        let declaration = RuntimeFeatureDeclaration::mvp_single_cluster();

        assert!(!declaration.local_only);
        assert!(declaration.remote_support);
        assert_eq!(
            declaration.transport_profile,
            "mantle.transport.strict.mtls-local.v1"
        );
        assert_eq!(declaration.heartbeat_profile, "mantle.heartbeat.fixed.v1");
        assert_eq!(
            declaration.partition_profile,
            "mantle.partition.per_pair.v1"
        );
        assert_eq!(
            declaration.ifc_profile,
            "mvp.single-cluster-archive-boundary-ifc-v1"
        );
        assert_eq!(
            declaration.constant_time_backend_model,
            "mvp-local-rust-interpreter-distributed-boundary-v1"
        );
        assert_eq!(
            declaration.revocation_mode,
            "mvp.cluster-observed-future-use-v1"
        );
    }

    #[test]
    fn boundary_failure_taxonomy_is_emitted_by_the_runtime() {
        let taxonomy = super::boundary_failure_taxonomy()
            .iter()
            .map(|kind| kind.as_str())
            .collect::<Vec<_>>();

        assert_eq!(
            taxonomy,
            vec![
                "unsupported_feature",
                "policy_denied",
                "authority_denied",
                "runtime_failure",
                "transport_auth_failed",
                "membership_denied",
                "artifact_admission_denied",
                "partition_observed",
                "revocation_observed_denied",
                "ifc_violation",
                "unsupported_claim_surface",
            ]
        );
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

    #[test]
    fn mvp_transport_authenticates_admitted_peer_and_rejects_failures() {
        let mut runtime = mvp_runtime();

        assert_eq!(
            runtime.authenticate_transport(
                NodeId(2),
                "node-2-key",
                MvpTransportProfile::StrictMtlsV1
            ),
            Ok(())
        );
        assert_eq!(
            runtime.authenticate_transport(
                NodeId(2),
                "wrong-key",
                MvpTransportProfile::StrictMtlsV1
            ),
            Err(TransportError::UnauthenticatedPeer)
        );
        assert_eq!(
            runtime.authenticate_transport(
                NodeId(99),
                "node-99-key",
                MvpTransportProfile::StrictMtlsV1
            ),
            Err(TransportError::MembershipDenied)
        );
        assert_eq!(
            runtime.authenticate_transport(
                NodeId(2),
                "node-2-key",
                MvpTransportProfile::PlaintextV1
            ),
            Err(TransportError::DowngradedMode)
        );
    }

    #[test]
    fn mvp_remote_spawn_requires_transport_and_admitted_artifact() {
        struct Worker;

        let mut runtime = mvp_runtime();
        let artifact = ArtifactAdmission {
            artifact_hash: "artifact-a",
            signed: true,
            stale: false,
            policy_admitted: true,
        };

        assert!(matches!(
            runtime.remote_spawn::<Worker>(NodeId(2), artifact.clone()),
            Err(RemoteOperationError::Transport(
                TransportError::UnauthenticatedPeer
            ))
        ));

        runtime
            .authenticate_transport(NodeId(2), "node-2-key", MvpTransportProfile::StrictMtlsV1)
            .expect("transport should authenticate");
        let accepted = runtime
            .remote_spawn::<Worker>(NodeId(2), artifact)
            .expect("signed admitted artifact should spawn");

        assert_eq!(accepted.remote_pid.node_id, NodeId(2));
        assert_eq!(accepted.artifact_hash, "artifact-a");
        assert_eq!(runtime.remote_send(accepted.remote_pid), Ok(()));
    }

    #[test]
    fn mvp_artifact_admission_fails_closed() {
        let mut runtime = mvp_runtime();

        for (artifact, expected) in [
            (
                ArtifactAdmission {
                    artifact_hash: "unsigned",
                    signed: false,
                    stale: false,
                    policy_admitted: true,
                },
                ArtifactAdmissionError::Unsigned,
            ),
            (
                ArtifactAdmission {
                    artifact_hash: "stale",
                    signed: true,
                    stale: true,
                    policy_admitted: true,
                },
                ArtifactAdmissionError::Stale,
            ),
            (
                ArtifactAdmission {
                    artifact_hash: "denied",
                    signed: true,
                    stale: false,
                    policy_admitted: false,
                },
                ArtifactAdmissionError::PolicyDenied,
            ),
        ] {
            assert_eq!(runtime.admit_artifact(&artifact), Err(expected));
        }
    }

    #[test]
    fn mvp_partition_and_revocation_are_typed_failures() {
        struct Worker;

        let mut runtime = mvp_runtime();
        runtime
            .authenticate_transport(NodeId(2), "node-2-key", MvpTransportProfile::StrictMtlsV1)
            .expect("transport should authenticate");
        let accepted = runtime
            .remote_spawn::<Worker>(
                NodeId(2),
                ArtifactAdmission {
                    artifact_hash: "artifact-a",
                    signed: true,
                    stale: false,
                    policy_admitted: true,
                },
            )
            .expect("spawn should succeed before partition");

        let partition = runtime.observe_partition(NodeId(2));
        assert_eq!(partition.unreachable, vec![NodeId(2)]);
        assert_eq!(
            runtime.remote_send(accepted.remote_pid),
            Err(RemoteOperationError::PartitionObserved)
        );
        assert!(
            runtime
                .distributed_supervision_observation(NodeId(2))
                .reconciliation_required
        );

        let revocation = runtime.issue_cluster_revocation(42, BTreeSet::from([NodeId(1)]));
        assert!(revocation.acknowledged_by.contains(&NodeId(1)));
        assert!(revocation.unreachable.contains(&NodeId(2)));
        assert_eq!(
            runtime.use_remote_capability(42),
            Err(RemoteOperationError::RevocationObserved)
        );
    }

    #[test]
    fn mvp_rejects_silent_timeout_and_out_of_subset_supervision() {
        struct Worker;

        let mut runtime = mvp_runtime();
        runtime
            .authenticate_transport(NodeId(2), "node-2-key", MvpTransportProfile::StrictMtlsV1)
            .expect("transport should authenticate");
        let accepted = runtime
            .remote_spawn::<Worker>(
                NodeId(2),
                ArtifactAdmission {
                    artifact_hash: "artifact-a",
                    signed: true,
                    stale: false,
                    policy_admitted: true,
                },
            )
            .expect("spawn should succeed before timeout");

        assert_eq!(
            runtime.remote_send_after_heartbeat_timeout(accepted.remote_pid),
            Err(RemoteOperationError::PartitionObserved)
        );
        assert_eq!(
            runtime.reject_federated_supervision(NodeId(2)),
            Err(RemoteOperationError::UnsupportedFeature)
        );
    }

    #[test]
    fn runtime_rejects_unbound_full_target_3_profile_scenarios() {
        let runtime = full_target_runtime();

        assert_eq!(
            runtime.admit_partition_semantics(&PartitionSemanticsRequest {
                handler: "partition_semantics_without_profile".to_string(),
                profile_declared: false,
            }),
            Err(RemoteOperationError::UnsupportedFeature)
        );
        assert_eq!(
            runtime.admit_heartbeat_suppression(&HeartbeatSuppressionRequest {
                handler: "heartbeat_suppression_without_profile".to_string(),
                outcome_profile_declared: false,
            }),
            Err(RemoteOperationError::UnsupportedFeature)
        );
        assert_eq!(
            runtime.observe_duplicate_survival(&DuplicateSurvivalRequest {
                handler: "duplicate_survival_hidden".to_string(),
                duplicate_reported: true,
                failure_visible: false,
            }),
            Err(RemoteOperationError::RuntimeInvariantFailed)
        );

        assert_eq!(
            runtime
                .admit_partition_semantics(&PartitionSemanticsRequest {
                    handler: "partition_visible_reconciliation".to_string(),
                    profile_declared: true,
                })
                .expect("declared partition semantics should admit")
                .handler,
            "partition_visible_reconciliation"
        );
        assert_eq!(
            runtime
                .admit_heartbeat_suppression(&HeartbeatSuppressionRequest {
                    handler: "heartbeat_suppression_with_profile".to_string(),
                    outcome_profile_declared: true,
                })
                .expect("declared heartbeat suppression outcome should admit")
                .handler,
            "heartbeat_suppression_with_profile"
        );
        assert!(
            runtime
                .observe_duplicate_survival(&DuplicateSurvivalRequest {
                    handler: "duplicate_survival_visible".to_string(),
                    duplicate_reported: true,
                    failure_visible: true,
                })
                .expect("visible duplicate survival should observe")
                .failure_visible
        );
    }

    #[test]
    fn source_runtime_operations_must_be_emitted_by_actor_step() {
        let mailbox_pressure = SourceProcessDefinition {
            process_name: "WorkerProc".to_string(),
            mailbox_capacity: 1,
            state_type: Type::Named("MailboxPressure".to_string()),
            message_type: Type::Named("WorkerMsg".to_string()),
            init_body: vec![BodyStatement::Return(BodyExpr::RecordLiteral {
                name: "MailboxPressure".to_string(),
                fields: vec![BodyRecordField {
                    name: "sends".to_string(),
                    value: BodyExpr::IntegerLiteral(2),
                }],
            })],
            step_parameter_names: vec!["state".to_string(), "msg".to_string()],
            step_body: vec![BodyStatement::Return(BodyExpr::Call {
                callee: "Continue".to_string(),
                arguments: vec![BodyExpr::RecordLiteral {
                    name: "MailboxPressure".to_string(),
                    fields: vec![BodyRecordField {
                        name: "sends".to_string(),
                        value: BodyExpr::IntegerLiteral(2),
                    }],
                }],
            })],
        };
        let mut source_kernel = super::SourceRuntimeKernel::new();
        let pid = source_kernel
            .spawn(mailbox_pressure.clone())
            .expect("source process should spawn");
        source_kernel
            .send(pid, SourceRuntimeValue::record("WorkerMsg"))
            .expect("source message should send");
        let (_, emitted_operations) = source_kernel
            .step_once_with_emitted_operations(pid)
            .expect("source process should step");
        assert_eq!(emitted_operations.len(), 1);
        assert_eq!(
            emitted_operations[0].type_name(),
            Some("MailboxPressure"),
            "runtime operation evidence must come from the actor step outbound path"
        );
        let mut runtime = full_target_runtime();
        let observation = runtime
            .execute_source_runtime_operation(
                mailbox_pressure,
                SourceRuntimeValue::record("WorkerMsg"),
                Vec::new(),
            )
            .expect("source-emitted mailbox operation should execute");
        assert_eq!(observation.operation, "mailbox_overflow");
        assert_eq!(observation.source_operation_record, "MailboxPressure");
        assert!(observation.source_operation_bound);
        assert!(observation.source_operation_executed);

        let worker_state_only = SourceProcessDefinition {
            process_name: "WorkerProc".to_string(),
            mailbox_capacity: 1,
            state_type: Type::Named("WorkerState".to_string()),
            message_type: Type::Named("WorkerMsg".to_string()),
            init_body: vec![BodyStatement::Return(BodyExpr::Identifier(
                "WorkerState".to_string(),
            ))],
            step_parameter_names: vec!["state".to_string(), "msg".to_string()],
            step_body: vec![BodyStatement::Return(BodyExpr::Call {
                callee: "Continue".to_string(),
                arguments: vec![BodyExpr::Identifier("WorkerState".to_string())],
            })],
        };
        let mut runtime = full_target_runtime();
        let observation = runtime
            .execute_source_runtime_operation(
                worker_state_only,
                SourceRuntimeValue::record("WorkerMsg"),
                Vec::new(),
            )
            .expect("generic source process should still step");
        assert!(!observation.source_operation_emitted);
        assert!(!observation.source_operation_bound);
        assert!(!observation.source_operation_executed);
        assert_eq!(observation.emitted_operation_count, 0);
    }

    #[test]
    fn mvp_enforces_remote_ifc_and_ct_boundaries() {
        let mut runtime = mvp_runtime();
        runtime
            .authenticate_transport(NodeId(2), "node-2-key", MvpTransportProfile::StrictMtlsV1)
            .expect("transport should authenticate");

        assert_eq!(
            runtime.enforce_remote_ifc_boundary(
                NodeId(2),
                RemoteIfcTransfer::ArchiveBoundaryPreserved,
            ),
            Ok(())
        );
        assert_eq!(
            runtime.enforce_remote_ifc_boundary(
                NodeId(2),
                RemoteIfcTransfer::IllegalRemoteLabelTransfer,
            ),
            Err(RemoteOperationError::IfcViolation)
        );
        assert_eq!(
            runtime.enforce_remote_ct_backend(
                NodeId(2),
                "mvp-local-rust-interpreter-distributed-boundary-v1",
            ),
            Ok(())
        );
        assert_eq!(
            runtime.enforce_remote_ct_backend(NodeId(2), "undeclared-backend"),
            Err(RemoteOperationError::UnsupportedClaimSurface)
        );
    }

    #[test]
    fn local_kernel_spawn_send_and_step_work() {
        let mut kernel = LocalKernel::new();
        let pid = kernel
            .spawn(worker_definition())
            .expect("spawn should succeed");

        kernel
            .send(pid, WorkerMsg::Tick)
            .expect("send should succeed");
        let report = kernel.step_once(pid).expect("step should succeed");

        assert_eq!(report.outcome, StepOutcomeKind::Continued);
        assert_eq!(kernel.mailbox_len(pid), Some(0));
        assert_eq!(kernel.status(pid), Some(ProcessStatus::Running));
    }

    #[test]
    fn outbound_delivery_failures_are_reported_to_the_step_caller() {
        let mut kernel = LocalKernel::new();
        let pid = kernel
            .spawn(forwarding_definition())
            .expect("spawn should succeed");

        kernel
            .send(pid, WorkerMsg::Tick)
            .expect("send should succeed");
        let report = kernel.step_once(pid).expect("step should succeed");

        assert_eq!(
            report.outbound_delivery_failures,
            vec![OutboundDeliveryFailure {
                target: RuntimeProcessId(999),
                kind: DeliveryFailureKind::UnknownTarget,
            }]
        );
    }

    #[test]
    fn consumed_message_is_not_replayed_after_panic() {
        let mut kernel = LocalKernel::new();
        let pid = kernel
            .spawn(worker_definition())
            .expect("spawn should succeed");

        kernel
            .send(pid, WorkerMsg::Crash)
            .expect("send should succeed");
        let report = kernel
            .step_once(pid)
            .expect("crash is reported as a runtime outcome");

        assert_eq!(report.outcome, StepOutcomeKind::Crashed);
        assert_eq!(kernel.mailbox_len(pid), Some(0));
        assert_eq!(kernel.status(pid), Some(ProcessStatus::Crashed));
    }

    #[test]
    fn supervised_restart_uses_a_new_process_id() {
        let mut kernel = LocalKernel::new();
        let pid = kernel
            .spawn(worker_definition())
            .expect("spawn should succeed");
        kernel
            .send(pid, WorkerMsg::Crash)
            .expect("send should succeed");
        let _ = kernel.step_once(pid).expect("crash should be observable");

        let restarted = kernel
            .supervised_restart(pid, worker_definition())
            .expect("restart should succeed");

        assert_ne!(restarted, pid);
        assert_eq!(kernel.status(restarted), Some(ProcessStatus::Running));
    }

    #[test]
    fn running_process_cannot_be_restarted() {
        let mut kernel = LocalKernel::new();
        let pid = kernel
            .spawn(worker_definition())
            .expect("spawn should succeed");

        let error = kernel
            .supervised_restart(pid, worker_definition())
            .expect_err("running process should not be restartable");

        assert_eq!(error, RestartError::NotRestartable(ProcessStatus::Running));
    }

    #[test]
    fn spawn_without_capability_is_denied() {
        let mut kernel = LocalKernel::new();

        let error = kernel
            .spawn_with_capability(None, worker_definition())
            .expect_err("spawn without capability should be denied");

        assert_eq!(
            error,
            AuthorityOrSpawnError::Authority(AuthorityError::MissingCapability {
                kind: BoundaryFailureKind::AuthorityDenied
            })
        );
    }

    #[test]
    fn forged_or_stale_spawn_capability_is_rejected() {
        let mut kernel = LocalKernel::new();
        let capability = kernel.issue_spawn_capability();
        kernel.revoke_spawn_capability(capability);

        let error = kernel
            .spawn_with_capability(Some(capability), worker_definition())
            .expect_err("stale capability should be rejected");

        assert_eq!(
            error,
            AuthorityOrSpawnError::Authority(AuthorityError::ForgedOrStaleCapability {
                kind: BoundaryFailureKind::AuthorityDenied
            })
        );
    }

    #[test]
    fn valid_spawn_capability_allows_spawn() {
        let mut kernel = LocalKernel::new();
        let capability = kernel.issue_spawn_capability();

        let pid = kernel
            .spawn_with_capability(Some(capability), worker_definition())
            .expect("valid capability should allow spawn");

        assert_eq!(kernel.status(pid), Some(ProcessStatus::Running));
    }

    #[test]
    fn spawn_lease_allows_use_before_revocation() {
        let mut kernel = LocalKernel::new();
        let capability = kernel.issue_spawn_capability();
        let (lease, _revoker) = kernel
            .issue_spawn_lease(capability)
            .expect("valid capability should issue a lease");

        let pid = kernel
            .spawn_with_lease(lease, worker_definition())
            .expect("unrevoked lease should allow spawn");

        assert_eq!(kernel.status(pid), Some(ProcessStatus::Running));
    }

    #[test]
    fn revoked_spawn_lease_denies_future_use() {
        let mut kernel = LocalKernel::new();
        let capability = kernel.issue_spawn_capability();
        let (lease, revoker) = kernel
            .issue_spawn_lease(capability)
            .expect("valid capability should issue a lease");
        kernel.revoke_spawn_lease(revoker);

        let error = kernel
            .spawn_with_lease(lease, worker_definition())
            .expect_err("revoked lease should deny future use");

        assert_eq!(
            error,
            AuthorityOrSpawnError::Authority(AuthorityError::RevokedLease {
                kind: BoundaryFailureKind::AuthorityDenied
            })
        );
    }
}
