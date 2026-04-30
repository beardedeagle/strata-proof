#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use strata_diagnostics::{Diagnostic, DiagnosticCode};
use strata_typed_ir::{
    BodyExpr, BodyPattern, BodyStatement, CallableSignature, ConstantTime, Effect, MayBehavior,
    PrimitiveType, ProcessContract, SecurityLabel, Type, TypedModule, UpgradeDecl,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype0Profile {
    pub admitted_effects: BTreeSet<Effect>,
    pub admitted_may_behaviors: BTreeSet<MayBehavior>,
    pub allows_direct_recursion: bool,
    pub allows_mutual_recursion: bool,
    pub allows_runtime_configured_supervisors: bool,
    pub archive_allows_process_id: bool,
}

impl Default for Prototype0Profile {
    fn default() -> Self {
        Self {
            admitted_effects: BTreeSet::from([
                Effect::Mut,
                Effect::Alloc,
                Effect::Send,
                Effect::Spawn,
            ]),
            admitted_may_behaviors: BTreeSet::from([MayBehavior::Panic]),
            allows_direct_recursion: true,
            allows_mutual_recursion: true,
            allows_runtime_configured_supervisors: true,
            archive_allows_process_id: true,
        }
    }
}

pub fn prototype_0_profile() -> Prototype0Profile {
    Prototype0Profile::default()
}

pub fn check_callable(signature: &CallableSignature) -> Vec<Diagnostic> {
    let profile = prototype_0_profile();
    let mut diagnostics = Vec::new();

    for effect in &signature.exact_effects {
        if !profile.admitted_effects.contains(effect) {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!("effect `{effect:?}` is outside the prototype-0 admitted effect set"),
            ));
        }
    }

    for behavior in &signature.may_behaviors {
        if !profile.admitted_may_behaviors.contains(behavior) {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!("may-behavior `{behavior:?}` is outside the prototype-0 admitted may-behavior set"),
            ));
        }
    }

    if matches!(signature.constant_time, Some(ConstantTime::Checked)) {
        if signature.direct_recursion || signature.mutual_recursion {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::ConstantTimeViolation,
                "checked constant-time callables may not recurse in prototype-0",
            ));
        }

        for forbidden in [Effect::Alloc, Effect::Send, Effect::Spawn] {
            if signature.exact_effects.contains(&forbidden) {
                diagnostics.push(Diagnostic::error(
                    DiagnosticCode::ConstantTimeViolation,
                    format!(
                        "checked constant-time callable `{}` may not declare `{forbidden:?}`",
                        signature.name
                    ),
                ));
            }
        }

        if !signature.may_behaviors.is_empty() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::ConstantTimeViolation,
                format!(
                    "checked constant-time callable `{}` may not declare may-behaviors in prototype-0",
                    signature.name
                ),
            ));
        }

        if signature.body.is_some() && signature.body_ast.is_none() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                format!(
                    "checked constant-time callable `{}` has a body that was not parsed into the admitted structured subset",
                    signature.name
                ),
            ));
        }
    }

    diagnostics
}

pub fn check_process_contract(contract: &ProcessContract) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    if !contract.bounded_mailbox() {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::RuntimeInvariantFailed,
            format!(
                "process `{}` must use a strictly positive bounded mailbox capacity",
                contract.name
            ),
        ));
    }

    diagnostics.extend(check_callable(&contract.init));
    diagnostics.extend(check_callable(&contract.step));

    if contract.init.return_type != contract.state {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::RuntimeInvariantFailed,
            format!(
                "process `{}` init return type must match the declared process state type",
                contract.name
            ),
        ));
    }

    let expected_step_return = Type::ProcResult(Box::new(contract.state.clone()));
    if contract.step.return_type != expected_step_return {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::RuntimeInvariantFailed,
            format!(
                "process `{}` step return type must be ProcResult<state type> matching the declared process state type",
                contract.name
            ),
        ));
    }

    if contract.step.parameters.len() != 2 {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::RuntimeInvariantFailed,
            format!(
                "process `{}` step callable must take exactly `(state, msg)` parameters",
                contract.name
            ),
        ));
    } else {
        if contract.step.parameters[0] != contract.state {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "process `{}` step state parameter must match the declared process state type",
                    contract.name
                ),
            ));
        }
        if contract.step.parameters[1] != contract.message {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "process `{}` step message parameter must match the declared process message type",
                    contract.name
                ),
            ));
        }
    }

    diagnostics
}

pub fn check_module(module: &TypedModule) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let profile = prototype_0_profile();
    let function_signatures = module
        .callables
        .iter()
        .map(|callable| (callable.name.as_str(), callable))
        .collect::<BTreeMap<_, _>>();
    let known_named_types = module
        .records
        .iter()
        .map(|record| record.name.clone())
        .chain(module.enums.iter().map(|enum_decl| enum_decl.name.clone()))
        .collect::<BTreeSet<_>>();
    let record_schemas = module
        .records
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

    for record in &module.records {
        for field in &record.fields {
            diagnostics.extend(validate_type(&field.ty, &known_named_types, &profile));
        }
    }

    for callable in &module.callables {
        diagnostics.extend(check_callable(callable));
        diagnostics.extend(validate_signature_types(
            callable,
            &known_named_types,
            &profile,
        ));
        diagnostics.extend(check_remote_operation_authority(callable));
        diagnostics.extend(check_ifc_callable(callable, module.ifc_enabled));
        diagnostics.extend(check_callable_body(
            callable,
            &function_signatures,
            module.ifc_enabled,
        ));
    }

    for process in &module.processes {
        diagnostics.extend(check_process_contract(process));
        diagnostics.extend(validate_type(&process.state, &known_named_types, &profile));
        diagnostics.extend(validate_type(
            &process.message,
            &known_named_types,
            &profile,
        ));
        diagnostics.extend(check_remote_operation_authority(&process.init));
        diagnostics.extend(check_remote_operation_authority(&process.step));
        diagnostics.extend(check_ifc_callable(&process.init, module.ifc_enabled));
        diagnostics.extend(check_ifc_callable(&process.step, module.ifc_enabled));
        diagnostics.extend(check_callable_body(
            &process.init,
            &function_signatures,
            module.ifc_enabled,
        ));
        diagnostics.extend(check_callable_body(
            &process.step,
            &function_signatures,
            module.ifc_enabled,
        ));
    }

    for remote in &module.remotes {
        diagnostics.extend(validate_type(
            &remote.remote_type,
            &known_named_types,
            &profile,
        ));
        if !matches!(remote.remote_type, Type::RemotePid(_)) {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!(
                    "remote declaration `{}` must use RemotePid<T> in full-target-1",
                    remote.name
                ),
            ));
        }
        match &remote.required_authority {
            Some(authority) => {
                diagnostics.extend(validate_type(authority, &known_named_types, &profile))
            }
            None => diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "remote declaration `{}` is missing source-visible remote authority",
                    remote.name
                ),
            )),
        }
        match &remote.artifact_identity {
            Some(artifact) => {
                diagnostics.extend(validate_type(artifact, &known_named_types, &profile))
            }
            None => diagnostics.push(Diagnostic::error(
                DiagnosticCode::FeatureDeclarationMismatch,
                format!(
                    "remote declaration `{}` is missing artifact identity",
                    remote.name
                ),
            )),
        }
    }

    for protocol in &module.protocols {
        if protocol.required_authority.is_none() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "protocol `{}` is missing exported-boundary authority",
                    protocol.name
                ),
            ));
        }
    }

    for port in &module.ports {
        if !module
            .protocols
            .iter()
            .any(|protocol| protocol.name == port.protocol)
        {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!(
                    "port `{}` references unknown protocol `{}`",
                    port.name, port.protocol
                ),
            ));
        }
        if port.required_authority.is_none() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!("port `{}` is missing connection authority", port.name),
            ));
        }
    }

    for component in &module.components {
        if !module
            .ports
            .iter()
            .any(|port| port.name == component.export)
        {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::FeatureDeclarationMismatch,
                format!(
                    "component `{}` exports unknown or unadmitted port `{}`",
                    component.name, component.export
                ),
            ));
        }
        if component.required_authority.is_none() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::FeatureDeclarationMismatch,
                format!(
                    "component `{}` is missing component-composition authority",
                    component.name
                ),
            ));
        }
    }

    for supervisor in &module.supervisors {
        let known_process = module
            .processes
            .iter()
            .any(|process| process.name == supervisor.root_process)
            && module
                .processes
                .iter()
                .any(|process| process.name == supervisor.child_process);
        if !known_process {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::FeatureDeclarationMismatch,
                format!(
                    "supervisor `{}` references a process outside the admitted module",
                    supervisor.name
                ),
            ));
        }
        if supervisor.strategy != "one_for_one" {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                format!(
                    "supervisor `{}` uses unsupported restart strategy `{}`",
                    supervisor.name, supervisor.strategy
                ),
            ));
        }
        if supervisor.child_node == 0 {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!("supervisor `{}` uses invalid child node 0", supervisor.name),
            ));
        }
        if supervisor.cross_cluster {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                format!(
                    "supervisor `{}` crosses a cluster boundary without federation",
                    supervisor.name
                ),
            ));
        }
        if !supervisor.partition_visible || !supervisor.reconciliation_required {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "supervisor `{}` must expose partition visibility and reconciliation evidence",
                    supervisor.name
                ),
            ));
        }
    }

    for upgrade in &module.upgrades {
        if upgrade.profile.as_deref() != Some("strata.upgrade.v1") {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                format!(
                    "upgrade `{}` is missing required `strata.upgrade.v1` profile",
                    upgrade.process
                ),
            ));
        }
        if upgrade.to_version <= upgrade.from_version {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` must move from an older version to a newer version",
                    upgrade.process
                ),
            ));
        }
        if upgrade.admitted_states.is_empty() || upgrade.arms.is_empty() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` must name covered states and migration arms",
                    upgrade.process
                ),
            ));
        }
        diagnostics.extend(check_upgrade_migration_arms(upgrade, &record_schemas));
        if !upgrade.repository_admitted {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "upgrade `{}` lacks repository admission evidence",
                    upgrade.process
                ),
            ));
        }
        if !upgrade.archive_compatible {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::ArchiveValidationFailed,
                format!(
                    "upgrade `{}` lacks archive compatibility evidence",
                    upgrade.process
                ),
            ));
        }
        if !upgrade.authority_preserved_or_narrowed {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "upgrade `{}` widens authority during migration",
                    upgrade.process
                ),
            ));
        }
        if !upgrade.protocol_boundary_admitted {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::FeatureDeclarationMismatch,
                format!(
                    "upgrade `{}` crosses a protocol boundary without admission",
                    upgrade.process
                ),
            ));
        }
        if upgrade.replays_accepted_messages {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` replays accepted messages as recovery",
                    upgrade.process
                ),
            ));
        }
    }

    for federation in &module.federations {
        if federation.profile.as_deref() != Some("strata.dist.federation.v1") {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                format!(
                    "federation {} -> {} is missing required `strata.dist.federation.v1` profile",
                    federation.from_cluster, federation.to_cluster
                ),
            ));
        }
        match &federation.required_authority {
            Some(authority) => {
                diagnostics.extend(validate_type(authority, &known_named_types, &profile));
                if !matches!(authority, Type::Capability(kind) if is_cross_cluster_capability(kind))
                {
                    diagnostics.push(Diagnostic::error(
                        DiagnosticCode::AuthorityDenied,
                        format!(
                            "federation {} -> {} lacks Cap<CrossCluster<From, To>> authority",
                            federation.from_cluster, federation.to_cluster
                        ),
                    ));
                }
            }
            None => diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "federation {} -> {} is missing cross-cluster authority",
                    federation.from_cluster, federation.to_cluster
                ),
            )),
        }
        if !federation.policy_admitted || !federation.authority_preserved_or_attenuated {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "federation {} -> {} lacks policy admission or authority attenuation",
                    federation.from_cluster, federation.to_cluster
                ),
            ));
        }
        if !federation.ifc_flow_permitted {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::IfcViolation,
                format!(
                    "federation {} -> {} permits an IFC-disallowed flow",
                    federation.from_cluster, federation.to_cluster
                ),
            ));
        }
        if !federation.revocation_visible {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RevocationObservedDenied,
                format!(
                    "federation {} -> {} lacks revocation visibility at the boundary",
                    federation.from_cluster, federation.to_cluster
                ),
            ));
        }
        if !federation.protocol_negotiated || !federation.transport_authenticated {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::FeatureDeclarationMismatch,
                format!(
                    "federation {} -> {} lacks protocol negotiation or authenticated transport",
                    federation.from_cluster, federation.to_cluster
                ),
            ));
        }
    }

    for profile_decl in &module.ct_profiles {
        if profile_decl.profile != "strata.ct.attested.v1" {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!(
                    "ct profile `{}` is outside the admitted full-target CT surface",
                    profile_decl.profile
                ),
            ));
        }
        if profile_decl.backend != "full-target-rust-interpreter-profile-v1" {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!(
                    "ct backend `{}` is outside the full-target backend model",
                    profile_decl.backend
                ),
            ));
        }
        match &profile_decl.evidence {
            Some(evidence) => {
                diagnostics.extend(validate_type(evidence, &known_named_types, &profile))
            }
            None => diagnostics.push(Diagnostic::error(
                DiagnosticCode::AttestationVerificationFailed,
                "attested constant-time profile requires evidence",
            )),
        }
    }

    for propagation in &module.revocation_propagations {
        if propagation.mode != "full-target.causal-revocation-v1" {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!(
                    "revocation mode `{}` is outside the full-target revocation surface",
                    propagation.mode
                ),
            ));
        }
        if !propagation.evidence_present || propagation.observed_by.is_empty() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                format!(
                    "revocation propagation for capability {} lacks causal evidence",
                    propagation.capability_id
                ),
            ));
        }
    }

    diagnostics
}

fn check_upgrade_migration_arms(
    upgrade: &UpgradeDecl,
    record_schemas: &BTreeMap<String, BTreeMap<String, Type>>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let admitted = upgrade
        .admitted_states
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let mut covered = BTreeSet::new();
    let target_version_suffix = format!("V{}", upgrade.to_version);

    for arm in &upgrade.arms {
        if !admitted.contains(&arm.source_state) {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` has an arm for state `{}` outside the admitted state set",
                    upgrade.process, arm.source_state
                ),
            ));
        }
        if !covered.insert(arm.source_state.clone()) {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` has duplicate migration arms for state `{}`",
                    upgrade.process, arm.source_state
                ),
            ));
        }
        if arm.target_state == arm.source_state
            || !arm.target_state.ends_with(&target_version_suffix)
        {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` arm `{}` must construct a version-{} target state",
                    upgrade.process, arm.source_state, upgrade.to_version
                ),
            ));
        }
        if arm.field_mappings.is_empty() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` arm `{}` must bind at least one target field",
                    upgrade.process, arm.source_state
                ),
            ));
        }
        let source_schema = record_schemas.get(&arm.source_state);
        let target_schema = record_schemas.get(&arm.target_state);
        if source_schema.is_none() || target_schema.is_none() {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::ArchiveValidationFailed,
                format!(
                    "upgrade `{}` arm `{}` must reference declared source and target state schemas",
                    upgrade.process, arm.source_state
                ),
            ));
        }
        for mapping in &arm.field_mappings {
            if mapping.source_binding != arm.binding {
                diagnostics.push(Diagnostic::error(
                    DiagnosticCode::RuntimeInvariantFailed,
                    format!(
                        "upgrade `{}` arm `{}` reads field `{}` from the wrong binding",
                        upgrade.process, arm.source_state, mapping.source_field
                    ),
                ));
            }
            let source_ty = source_schema.and_then(|schema| schema.get(&mapping.source_field));
            let target_ty = target_schema.and_then(|schema| schema.get(&mapping.target_field));
            match (source_ty, target_ty) {
                (Some(source_ty), Some(target_ty)) if source_ty == target_ty => {}
                (Some(_), Some(_)) => diagnostics.push(Diagnostic::error(
                    DiagnosticCode::ArchiveValidationFailed,
                    format!(
                        "upgrade `{}` arm `{}` maps incompatible source and target fields",
                        upgrade.process, arm.source_state
                    ),
                )),
                _ => diagnostics.push(Diagnostic::error(
                    DiagnosticCode::ArchiveValidationFailed,
                    format!(
                        "upgrade `{}` arm `{}` maps fields outside the declared state schemas",
                        upgrade.process, arm.source_state
                    ),
                )),
            }
        }
        if target_schema.is_some_and(|schema| schema.len() != arm.field_mappings.len()) {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::RuntimeInvariantFailed,
                format!(
                    "upgrade `{}` arm `{}` must construct every target state field",
                    upgrade.process, arm.source_state
                ),
            ));
        }
    }

    if !admitted.is_empty() && covered != admitted {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::RuntimeInvariantFailed,
            format!(
                "upgrade `{}` migration arms must cover exactly the admitted state set",
                upgrade.process
            ),
        ));
    }

    diagnostics
}

fn validate_signature_types(
    signature: &CallableSignature,
    known_named_types: &BTreeSet<String>,
    profile: &Prototype0Profile,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for parameter in &signature.parameters {
        diagnostics.extend(validate_type(parameter, known_named_types, profile));
    }
    diagnostics.extend(validate_type(
        &signature.return_type,
        known_named_types,
        profile,
    ));

    diagnostics
}

fn validate_type(
    ty: &Type,
    known_named_types: &BTreeSet<String>,
    profile: &Prototype0Profile,
) -> Vec<Diagnostic> {
    match ty {
        Type::Primitive(
            PrimitiveType::Bool
            | PrimitiveType::Unit
            | PrimitiveType::U32
            | PrimitiveType::I32
            | PrimitiveType::U64
            | PrimitiveType::String
            | PrimitiveType::Bytes
            | PrimitiveType::ProcessId,
        ) => Vec::new(),
        Type::Tuple(elements) => elements
            .iter()
            .flat_map(|element| validate_type(element, known_named_types, profile))
            .collect(),
        Type::Named(name) => {
            if known_named_types.contains(name) {
                Vec::new()
            } else {
                vec![Diagnostic::error(
                    DiagnosticCode::UnsupportedClaimSurface,
                    format!("unknown named type `{name}` in prototype-0 admitted type surface"),
                )]
            }
        }
        Type::Option(inner) | Type::Lease(inner) | Type::Revoker(inner) => {
            validate_type(inner, known_named_types, profile)
        }
        Type::Archive(inner) => {
            let mut diagnostics = validate_type(inner, known_named_types, profile);
            diagnostics.extend(validate_archive_inner_type(inner, profile));
            diagnostics
        }
        Type::Result(ok, err) => {
            let mut diagnostics = validate_type(ok, known_named_types, profile);
            diagnostics.extend(validate_type(err, known_named_types, profile));
            diagnostics
        }
        Type::ProcResult(state) => validate_type(state, known_named_types, profile),
        Type::LocalPid(_) | Type::RemotePid(_) => Vec::new(),
        Type::Capability(capability) => validate_capability_kind(capability),
        Type::Labeled {
            inner,
            confidentiality: _,
            integrity: _,
        } => validate_type(inner, known_named_types, profile),
    }
}

fn validate_capability_kind(kind: &str) -> Vec<Diagnostic> {
    if is_admitted_capability_kind(kind) {
        Vec::new()
    } else {
        vec![Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!("capability kind `{kind}` is outside the prototype-0 admitted capability set"),
        )]
    }
}

fn is_admitted_capability_kind(kind: &str) -> bool {
    [
        "Spawn",
        "RemoteSend",
        "RemoteSpawn",
        "ProtocolBoundary",
        "PortConnect",
        "ComponentExport",
        "CrossCluster",
    ]
    .iter()
    .any(|outer| {
        single_generic_application_inner(kind, outer).is_some_and(|inner| !inner.trim().is_empty())
    })
}

fn is_cross_cluster_capability(kind: &str) -> bool {
    single_generic_application_inner(kind, "CrossCluster").is_some_and(|inner| {
        split_top_level_commas(inner).is_some_and(|parts| {
            parts.len() == 2 && parts.iter().all(|part| !part.trim().is_empty())
        })
    })
}

fn split_top_level_commas(input: &str) -> Option<Vec<&str>> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    for (index, ch) in input.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.checked_sub(1)?,
            ',' if depth == 0 => {
                parts.push(input[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return None;
    }
    parts.push(input[start..].trim());
    Some(parts)
}

fn check_remote_operation_authority(signature: &CallableSignature) -> Vec<Diagnostic> {
    let remote_processes = signature
        .parameters
        .iter()
        .chain(std::iter::once(&signature.return_type))
        .filter_map(remote_pid_process)
        .collect::<BTreeSet<_>>();
    if remote_processes.is_empty() {
        return Vec::new();
    }

    let capability_kinds = signature
        .parameters
        .iter()
        .filter_map(capability_kind)
        .collect::<BTreeSet<_>>();
    let mut diagnostics = Vec::new();
    for process in remote_processes {
        if signature.exact_effects.contains(&Effect::Send)
            && !capability_kinds.contains(&format!("RemoteSend<{process}>"))
        {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "callable `{}` uses RemotePid<{process}> with send effects but lacks Cap<RemoteSend<{process}>>",
                    signature.name
                ),
            ));
        }
        if signature.exact_effects.contains(&Effect::Spawn)
            && !capability_kinds.contains(&format!("RemoteSpawn<{process}>"))
        {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::AuthorityDenied,
                format!(
                    "callable `{}` uses RemotePid<{process}> with spawn effects but lacks Cap<RemoteSpawn<{process}>>",
                    signature.name
                ),
            ));
        }
    }
    if (signature.exact_effects.contains(&Effect::Send)
        || signature.exact_effects.contains(&Effect::Spawn))
        && !returns_result(&signature.return_type)
    {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::RuntimeInvariantFailed,
            format!(
                "callable `{}` performs a remote operation without a typed Result failure path",
                signature.name
            ),
        ));
    }

    diagnostics
}

fn remote_pid_process(ty: &Type) -> Option<String> {
    match ty {
        Type::RemotePid(process) => Some(process.clone()),
        Type::Result(ok, err) => remote_pid_process(ok).or_else(|| remote_pid_process(err)),
        Type::Option(inner)
        | Type::Archive(inner)
        | Type::Lease(inner)
        | Type::Revoker(inner)
        | Type::ProcResult(inner)
        | Type::Labeled { inner, .. } => remote_pid_process(inner),
        Type::Tuple(elements) => elements.iter().find_map(remote_pid_process),
        _ => None,
    }
}

fn capability_kind(ty: &Type) -> Option<String> {
    match ty {
        Type::Capability(kind) => Some(kind.clone()),
        _ => None,
    }
}

fn returns_result(ty: &Type) -> bool {
    matches!(ty, Type::Result(_, _))
}

fn single_generic_application_inner<'a>(raw: &'a str, outer: &str) -> Option<&'a str> {
    let raw = raw.trim();
    let prefix = format!("{outer}<");
    if !raw.starts_with(&prefix) {
        return None;
    }

    let open_index = outer.len();
    let close_index = matching_angle_close_index(raw, open_index)?;
    if close_index + 1 != raw.len() {
        return None;
    }

    Some(&raw[prefix.len()..close_index])
}

fn matching_angle_close_index(input: &str, open_index: usize) -> Option<usize> {
    if input.as_bytes().get(open_index) != Some(&b'<') {
        return None;
    }

    let mut depth = 0usize;
    for (offset, ch) in input[open_index..].char_indices() {
        let index = open_index + offset;
        match ch {
            '<' => depth += 1,
            '>' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }

    None
}

fn validate_archive_inner_type(ty: &Type, profile: &Prototype0Profile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    collect_archive_inner_diagnostics(ty, profile, &mut diagnostics);
    diagnostics
}

fn collect_archive_inner_diagnostics(
    ty: &Type,
    profile: &Prototype0Profile,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match ty {
        Type::Primitive(PrimitiveType::ProcessId) if !profile.archive_allows_process_id => {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                "Archive<ProcessId> is disabled by the prototype-0 archive profile",
            ));
        }
        Type::Primitive(_) | Type::Named(_) => {}
        Type::LocalPid(process) => diagnostics.push(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "archive boundary may not include authority-bearing runtime type LocalPid<{process}>"
            ),
        )),
        Type::RemotePid(process) => diagnostics.push(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "archive boundary may not include authority-bearing runtime type RemotePid<{process}>"
            ),
        )),
        Type::Capability(capability) => diagnostics.push(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "archive boundary may not include authority-bearing runtime type Cap<{capability}>"
            ),
        )),
        Type::Lease(inner) => {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                "archive boundary may not include authority-bearing runtime type Lease<T>",
            ));
            collect_archive_inner_diagnostics(inner, profile, diagnostics);
        }
        Type::Revoker(inner) => {
            diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedClaimSurface,
                "archive boundary may not include authority-bearing runtime type Revoker<T>",
            ));
            collect_archive_inner_diagnostics(inner, profile, diagnostics);
        }
        Type::Option(inner) | Type::Archive(inner) | Type::ProcResult(inner) => {
            collect_archive_inner_diagnostics(inner, profile, diagnostics);
        }
        Type::Tuple(elements) => {
            for element in elements {
                collect_archive_inner_diagnostics(element, profile, diagnostics);
            }
        }
        Type::Result(ok, err) => {
            collect_archive_inner_diagnostics(ok, profile, diagnostics);
            collect_archive_inner_diagnostics(err, profile, diagnostics);
        }
        Type::Labeled {
            inner,
            confidentiality: _,
            integrity: _,
        } => collect_archive_inner_diagnostics(inner, profile, diagnostics),
    }
}

fn check_ifc_callable(signature: &CallableSignature, ifc_enabled: bool) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut labeled_parameters = Vec::new();
    for parameter in &signature.parameters {
        collect_labels(parameter, &mut labeled_parameters);
    }
    let mut labeled_returns = Vec::new();
    collect_labels(&signature.return_type, &mut labeled_returns);

    if !ifc_enabled && (!labeled_parameters.is_empty() || !labeled_returns.is_empty()) {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "callable `{}` uses labeled IFC types without the local IFC subset enabled",
                signature.name
            ),
        ));
        return diagnostics;
    }

    if let Some(entry_pc) = &signature.ifc_entry_pc {
        diagnostics.extend(validate_label(
            entry_pc.confidentiality.as_str(),
            entry_pc.integrity.as_str(),
            &format!("callable `{}` entry pc", signature.name),
        ));
    }

    for label in &labeled_parameters {
        diagnostics.extend(validate_label(
            label.confidentiality,
            label.integrity,
            &signature.name,
        ));
    }

    for label in &labeled_returns {
        diagnostics.extend(validate_label(
            label.confidentiality,
            label.integrity,
            &signature.name,
        ));
    }

    if !diagnostics.is_empty() {
        return diagnostics;
    }

    if signature.body_ast.is_some() {
        return diagnostics;
    }

    if !labeled_returns.is_empty() {
        for target in &labeled_returns {
            for source in &labeled_parameters {
                if !label_flows_to(*source, *target) {
                    diagnostics.push(Diagnostic::error(
                        DiagnosticCode::IfcViolation,
                        format!(
                            "callable `{}` allows an illegal label flow from ({}, {}) to ({}, {})",
                            signature.name,
                            source.confidentiality,
                            source.integrity,
                            target.confidentiality,
                            target.integrity,
                        ),
                    ));
                }
            }
        }
    } else if !labeled_parameters.is_empty() {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::IfcViolation,
            format!(
                "callable `{}` accepts labeled input but returns an unlabeled output in the admitted IFC subset",
                signature.name
            ),
        ));
    }

    diagnostics
}

fn check_callable_body(
    signature: &CallableSignature,
    signatures: &BTreeMap<&str, &CallableSignature>,
    ifc_enabled: bool,
) -> Vec<Diagnostic> {
    let Some(statements) = &signature.body_ast else {
        return Vec::new();
    };

    let mut diagnostics = Vec::new();
    let mut env = signature
        .parameter_names
        .iter()
        .zip(&signature.parameters)
        .map(|(name, ty)| (name.clone(), type_label(ty)))
        .collect::<BTreeMap<_, _>>();
    let pc = signature
        .ifc_entry_pc
        .clone()
        .unwrap_or_else(default_body_label);
    let return_label = type_label(&signature.return_type);
    let context = BodyCheckContext {
        return_label: &return_label,
        signatures,
        in_constant_time: signature.is_constant_time_checked(),
        ifc_enabled,
        owner: &signature.name,
    };

    check_body_statements(statements, &mut env, &pc, &context, &mut diagnostics);

    diagnostics
}

struct BodyCheckContext<'a> {
    return_label: &'a SecurityLabel,
    signatures: &'a BTreeMap<&'a str, &'a CallableSignature>,
    in_constant_time: bool,
    ifc_enabled: bool,
    owner: &'a str,
}

fn check_body_statements(
    statements: &[BodyStatement],
    env: &mut BTreeMap<String, SecurityLabel>,
    pc: &SecurityLabel,
    context: &BodyCheckContext<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for statement in statements {
        match statement {
            BodyStatement::Let { name, value } => {
                let value_label = check_body_expr(value, env, pc, context, diagnostics);
                env.insert(name.clone(), join_labels(&value_label, pc));
            }
            BodyStatement::Assign { target, value } => {
                let value_label = check_body_expr(value, env, pc, context, diagnostics);
                let Some(target_label) = env.get(target) else {
                    diagnostics.push(Diagnostic::error(
                        DiagnosticCode::UnsupportedFeature,
                        format!(
                            "callable `{}` assigns to `{target}` before it is in the admitted local body scope",
                            context.owner
                        ),
                    ));
                    continue;
                };
                let effective = join_labels(&value_label, pc);
                if context.ifc_enabled && !label_flows_to_owned(&effective, target_label) {
                    diagnostics.push(ifc_flow_diagnostic(
                        context.owner,
                        "assignment",
                        &effective,
                        target_label,
                    ));
                }
            }
            BodyStatement::Expr(expr) => {
                let _ = check_body_expr(expr, env, pc, context, diagnostics);
            }
            BodyStatement::Block(statements) => {
                let mut block_env = env.clone();
                check_body_statements(statements, &mut block_env, pc, context, diagnostics);
            }
            BodyStatement::Return(expr) => {
                let expr_label = check_body_expr(expr, env, pc, context, diagnostics);
                let effective = join_labels(&expr_label, pc);
                if context.ifc_enabled && !label_flows_to_owned(&effective, context.return_label) {
                    diagnostics.push(ifc_flow_diagnostic(
                        context.owner,
                        "return",
                        &effective,
                        context.return_label,
                    ));
                }
            }
            BodyStatement::If {
                condition,
                then_body,
                else_body,
            } => {
                let condition_label = check_body_expr(condition, env, pc, context, diagnostics);
                if context.in_constant_time && is_non_public(&condition_label) {
                    diagnostics.push(Diagnostic::error(
                        DiagnosticCode::ConstantTimeViolation,
                        format!(
                            "checked constant-time callable `{}` branches on non-public data",
                            context.owner
                        ),
                    ));
                }
                let branch_pc = join_labels(pc, &condition_label);
                let mut then_env = env.clone();
                check_body_statements(then_body, &mut then_env, &branch_pc, context, diagnostics);
                let mut else_env = env.clone();
                check_body_statements(else_body, &mut else_env, &branch_pc, context, diagnostics);
            }
            BodyStatement::Match { scrutinee, arms } => {
                let scrutinee_label = check_body_expr(scrutinee, env, pc, context, diagnostics);
                if context.in_constant_time && is_non_public(&scrutinee_label) {
                    diagnostics.push(Diagnostic::error(
                        DiagnosticCode::ConstantTimeViolation,
                        format!(
                            "checked constant-time callable `{}` matches on non-public data",
                            context.owner
                        ),
                    ));
                }
                let branch_pc = join_labels(pc, &scrutinee_label);
                for arm in arms {
                    let mut arm_env = env.clone();
                    if let BodyPattern::Identifier(name) = &arm.pattern {
                        arm_env.insert(name.clone(), scrutinee_label.clone());
                    }
                    check_body_statements(
                        &arm.body,
                        &mut arm_env,
                        &branch_pc,
                        context,
                        diagnostics,
                    );
                }
            }
        }
    }
}

fn check_body_expr(
    expr: &BodyExpr,
    env: &BTreeMap<String, SecurityLabel>,
    pc: &SecurityLabel,
    context: &BodyCheckContext<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> SecurityLabel {
    match expr {
        BodyExpr::Identifier(name) => env.get(name).cloned().unwrap_or_else(default_body_label),
        BodyExpr::BoolLiteral(_) | BodyExpr::IntegerLiteral(_) | BodyExpr::StringLiteral(_) => {
            default_body_label()
        }
        BodyExpr::Tuple(elements) => {
            elements
                .iter()
                .fold(default_body_label(), |label, element| {
                    join_labels(
                        &label,
                        &check_body_expr(element, env, pc, context, diagnostics),
                    )
                })
        }
        BodyExpr::RecordLiteral { name: _, fields } => {
            fields.iter().fold(default_body_label(), |label, field| {
                join_labels(
                    &label,
                    &check_body_expr(&field.value, env, pc, context, diagnostics),
                )
            })
        }
        BodyExpr::Binary { op: _, left, right } => {
            let left_label = check_body_expr(left, env, pc, context, diagnostics);
            let right_label = check_body_expr(right, env, pc, context, diagnostics);
            join_labels(&left_label, &right_label)
        }
        BodyExpr::FieldAccess { base, field: _ } => {
            check_body_expr(base, env, pc, context, diagnostics)
        }
        BodyExpr::Index { base, index } => {
            let base_label = check_body_expr(base, env, pc, context, diagnostics);
            let index_label = check_body_expr(index, env, pc, context, diagnostics);
            if context.in_constant_time && is_non_public(&index_label) {
                diagnostics.push(Diagnostic::error(
                    DiagnosticCode::ConstantTimeViolation,
                    format!(
                        "checked constant-time callable `{}` indexes with non-public data",
                        context.owner
                    ),
                ));
            }
            join_labels(&base_label, &index_label)
        }
        BodyExpr::Call { callee, arguments } => {
            let argument_labels = arguments
                .iter()
                .map(|argument| check_body_expr(argument, env, pc, context, diagnostics))
                .collect::<Vec<_>>();

            let Some(callee_signature) = context.signatures.get(callee.as_str()) else {
                if context.in_constant_time {
                    diagnostics.push(Diagnostic::error(
                        DiagnosticCode::ConstantTimeViolation,
                        format!(
                            "checked constant-time callable `{}` calls `{callee}` without a checked local signature",
                            context.owner
                        ),
                    ));
                }
                return default_body_label();
            };

            if context.in_constant_time && !callee_signature.is_constant_time_checked() {
                diagnostics.push(Diagnostic::error(
                    DiagnosticCode::ConstantTimeViolation,
                    format!(
                        "checked constant-time callable `{}` calls non-checked callable `{callee}`",
                        context.owner
                    ),
                ));
            }

            if let Some(entry_pc) = &callee_signature.ifc_entry_pc {
                let effective_pc = join_labels(pc, &default_body_label());
                if !label_flows_to_owned(&effective_pc, entry_pc) {
                    diagnostics.push(ifc_flow_diagnostic(
                        context.owner,
                        "call entry pc",
                        &effective_pc,
                        entry_pc,
                    ));
                }
            }

            if callee_signature.parameters.len() == argument_labels.len() {
                for ((argument_label, parameter), index) in argument_labels
                    .iter()
                    .zip(&callee_signature.parameters)
                    .zip(0usize..)
                {
                    let effective = join_labels(argument_label, pc);
                    let parameter_label = type_label(parameter);
                    if !label_flows_to_owned(&effective, &parameter_label) {
                        diagnostics.push(Diagnostic::error(
                            DiagnosticCode::IfcViolation,
                            format!(
                                "callable `{}` passes argument {index} to `{callee}` with illegal label flow from ({}, {}) to ({}, {})",
                                context.owner,
                                effective.confidentiality,
                                effective.integrity,
                                parameter_label.confidentiality,
                                parameter_label.integrity,
                            ),
                        ));
                    }
                }
            } else {
                diagnostics.push(Diagnostic::error(
                    DiagnosticCode::UnsupportedFeature,
                    format!(
                        "callable `{}` calls `{callee}` with {} arguments but its local signature declares {}",
                        context.owner,
                        argument_labels.len(),
                        callee_signature.parameters.len(),
                    ),
                ));
            }

            type_label(&callee_signature.return_type)
        }
    }
}

fn ifc_flow_diagnostic(
    owner: &str,
    context: &str,
    source: &SecurityLabel,
    target: &SecurityLabel,
) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::IfcViolation,
        format!(
            "callable `{owner}` has illegal IFC {context} flow from ({}, {}) to ({}, {})",
            source.confidentiality, source.integrity, target.confidentiality, target.integrity,
        ),
    )
}

fn default_body_label() -> SecurityLabel {
    SecurityLabel {
        confidentiality: "public".to_string(),
        integrity: "trusted".to_string(),
    }
}

fn type_label(ty: &Type) -> SecurityLabel {
    let mut labels = Vec::new();
    collect_owned_labels(ty, &mut labels);
    labels
        .into_iter()
        .fold(default_body_label(), |joined, label| {
            join_labels(&joined, &label)
        })
}

fn collect_owned_labels(ty: &Type, labels: &mut Vec<SecurityLabel>) {
    match ty {
        Type::Primitive(_)
        | Type::Named(_)
        | Type::LocalPid(_)
        | Type::RemotePid(_)
        | Type::Capability(_) => {}
        Type::Tuple(elements) => {
            for element in elements {
                collect_owned_labels(element, labels);
            }
        }
        Type::Option(inner)
        | Type::Archive(inner)
        | Type::Lease(inner)
        | Type::Revoker(inner)
        | Type::ProcResult(inner) => collect_owned_labels(inner, labels),
        Type::Result(ok, err) => {
            collect_owned_labels(ok, labels);
            collect_owned_labels(err, labels);
        }
        Type::Labeled {
            inner,
            confidentiality,
            integrity,
        } => {
            labels.push(SecurityLabel {
                confidentiality: confidentiality.clone(),
                integrity: integrity.clone(),
            });
            collect_owned_labels(inner, labels);
        }
    }
}

fn join_labels(left: &SecurityLabel, right: &SecurityLabel) -> SecurityLabel {
    let confidentiality = confidentiality_label(
        confidentiality_rank(&left.confidentiality)
            .unwrap_or(0)
            .max(confidentiality_rank(&right.confidentiality).unwrap_or(0)),
    );
    let integrity = integrity_label(
        integrity_rank(&left.integrity)
            .unwrap_or(0)
            .min(integrity_rank(&right.integrity).unwrap_or(0)),
    );
    SecurityLabel {
        confidentiality: confidentiality.to_string(),
        integrity: integrity.to_string(),
    }
}

fn label_flows_to_owned(source: &SecurityLabel, target: &SecurityLabel) -> bool {
    let Some(source_conf) = confidentiality_rank(&source.confidentiality) else {
        return false;
    };
    let Some(target_conf) = confidentiality_rank(&target.confidentiality) else {
        return false;
    };
    let Some(source_int) = integrity_rank(&source.integrity) else {
        return false;
    };
    let Some(target_int) = integrity_rank(&target.integrity) else {
        return false;
    };

    source_conf <= target_conf && target_int <= source_int
}

fn is_non_public(label: &SecurityLabel) -> bool {
    confidentiality_rank(&label.confidentiality).is_some_and(|rank| rank > 0)
}

fn confidentiality_label(rank: u8) -> &'static str {
    match rank {
        0 => "public",
        1 => "internal",
        _ => "secret",
    }
}

fn integrity_label(rank: u8) -> &'static str {
    match rank {
        0 => "untrusted",
        1 => "validated",
        _ => "trusted",
    }
}

#[derive(Clone, Copy)]
struct LabelRef<'a> {
    confidentiality: &'a str,
    integrity: &'a str,
}

fn collect_labels<'a>(ty: &'a Type, labels: &mut Vec<LabelRef<'a>>) {
    match ty {
        Type::Primitive(_)
        | Type::Named(_)
        | Type::LocalPid(_)
        | Type::RemotePid(_)
        | Type::Capability(_) => {}
        Type::Tuple(elements) => {
            for element in elements {
                collect_labels(element, labels);
            }
        }
        Type::Option(inner)
        | Type::Archive(inner)
        | Type::Lease(inner)
        | Type::Revoker(inner)
        | Type::ProcResult(inner) => {
            collect_labels(inner, labels);
        }
        Type::Result(ok, err) => {
            collect_labels(ok, labels);
            collect_labels(err, labels);
        }
        Type::Labeled {
            inner,
            confidentiality,
            integrity,
        } => {
            labels.push(LabelRef {
                confidentiality,
                integrity,
            });
            collect_labels(inner, labels);
        }
    }
}

fn validate_label(confidentiality: &str, integrity: &str, context: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    if confidentiality_rank(confidentiality).is_none() {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "{} uses confidentiality label `{}` outside the admitted IFC lattice",
                context, confidentiality
            ),
        ));
    }

    if integrity_rank(integrity).is_none() {
        diagnostics.push(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "{} uses integrity label `{}` outside the admitted IFC lattice",
                context, integrity
            ),
        ));
    }

    diagnostics
}

fn label_flows_to(source: LabelRef<'_>, target: LabelRef<'_>) -> bool {
    let source_conf = confidentiality_rank(source.confidentiality)
        .expect("validated confidentiality label should have a rank");
    let target_conf = confidentiality_rank(target.confidentiality)
        .expect("validated confidentiality label should have a rank");
    let source_int =
        integrity_rank(source.integrity).expect("validated integrity label should have a rank");
    let target_int =
        integrity_rank(target.integrity).expect("validated integrity label should have a rank");

    source_conf <= target_conf && target_int <= source_int
}

fn confidentiality_rank(label: &str) -> Option<u8> {
    match label {
        "public" => Some(0),
        "internal" => Some(1),
        "secret" => Some(2),
        _ => None,
    }
}

fn integrity_rank(label: &str) -> Option<u8> {
    match label {
        "untrusted" => Some(0),
        "validated" => Some(1),
        "trusted" => Some(2),
        _ => None,
    }
}

#[cfg(test)]
fn strip_non_code_regions(body: &str) -> String {
    let mut code = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut in_string = false;
    let mut escaped_string_char = false;

    while let Some(ch) = chars.next() {
        if in_line_comment {
            if ch == '\n' {
                in_line_comment = false;
                code.push('\n');
            } else {
                code.push(' ');
            }
            continue;
        }

        if in_block_comment {
            if ch == '*' && chars.peek() == Some(&'/') {
                let _slash = chars.next().expect("peeked slash must be present");
                in_block_comment = false;
                code.push(' ');
                code.push(' ');
            } else if ch == '\n' {
                code.push('\n');
            } else {
                code.push(' ');
            }
            continue;
        }

        if in_string {
            if ch == '\n' {
                in_string = false;
                escaped_string_char = false;
                code.push('\n');
            } else if escaped_string_char {
                escaped_string_char = false;
                code.push(' ');
            } else if ch == '\\' {
                escaped_string_char = true;
                code.push(' ');
            } else if ch == '"' {
                in_string = false;
                code.push(' ');
            } else {
                code.push(' ');
            }
            continue;
        }

        if ch == '/' && chars.peek() == Some(&'/') {
            let _slash = chars.next().expect("peeked slash must be present");
            in_line_comment = true;
            code.push(' ');
            code.push(' ');
        } else if ch == '/' && chars.peek() == Some(&'*') {
            let _star = chars.next().expect("peeked star must be present");
            in_block_comment = true;
            code.push(' ');
            code.push(' ');
        } else if ch == '"' {
            in_string = true;
            code.push(' ');
        } else {
            code.push(ch);
        }
    }

    code
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{check_callable, check_module, check_process_contract};
    use strata_diagnostics::DiagnosticCode;
    use strata_typed_ir::{
        BodyExpr, BodyStatement, CallableKind, CallableSignature, ConstantTime, Determinism,
        Effect, EnumDecl, EnumVariant, MayBehavior, PrimitiveType, ProcessContract, RecordDecl,
        SecurityLabel, Type, TypedModule,
    };

    fn unit_type() -> Type {
        Type::Primitive(PrimitiveType::Unit)
    }

    fn proc_result_type(state: Type) -> Type {
        Type::ProcResult(Box::new(state))
    }

    fn module_with_return_type(return_type: Type) -> TypedModule {
        TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: false,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "archive_surface".to_string(),
                kind: CallableKind::Function,
                parameter_names: Vec::new(),
                parameters: Vec::new(),
                return_type,
                exact_effects: BTreeSet::new(),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: None,
                ifc_entry_pc: None,
                direct_recursion: false,
                mutual_recursion: false,
                body: None,
                body_ast: None,
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        }
    }

    #[test]
    fn checked_constant_time_rejects_send_effects() {
        let signature = CallableSignature {
            name: "ct_leaf".to_string(),
            kind: CallableKind::Function,
            parameter_names: Vec::new(),
            parameters: Vec::new(),
            return_type: unit_type(),
            exact_effects: BTreeSet::from([Effect::Send]),
            may_behaviors: BTreeSet::new(),
            determinism: Determinism::Det,
            constant_time: Some(ConstantTime::Checked),
            ifc_entry_pc: None,
            direct_recursion: false,
            mutual_recursion: false,
            body: None,
            body_ast: None,
        };

        let diagnostics = check_callable(&signature);

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::ConstantTimeViolation)
        );
    }

    #[test]
    fn process_contract_requires_bounded_mailbox_capacity() {
        let init = CallableSignature {
            name: "init".to_string(),
            kind: CallableKind::ProcessInit,
            parameter_names: Vec::new(),
            parameters: Vec::new(),
            return_type: unit_type(),
            exact_effects: BTreeSet::new(),
            may_behaviors: BTreeSet::new(),
            determinism: Determinism::Det,
            constant_time: None,
            ifc_entry_pc: None,
            direct_recursion: false,
            mutual_recursion: false,
            body: None,
            body_ast: None,
        };
        let step = CallableSignature {
            name: "step".to_string(),
            kind: CallableKind::ProcessStep,
            parameter_names: vec!["state".to_string(), "msg".to_string()],
            parameters: vec![unit_type(), unit_type()],
            return_type: proc_result_type(unit_type()),
            exact_effects: BTreeSet::from([Effect::Send]),
            may_behaviors: BTreeSet::from([MayBehavior::Panic]),
            determinism: Determinism::Nondet,
            constant_time: None,
            ifc_entry_pc: None,
            direct_recursion: false,
            mutual_recursion: false,
            body: None,
            body_ast: None,
        };
        let contract = ProcessContract {
            name: "worker".to_string(),
            state: unit_type(),
            message: unit_type(),
            mailbox_capacity: 0,
            init,
            step,
        };

        let diagnostics = check_process_contract(&contract);

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::RuntimeInvariantFailed)
        );
    }

    #[test]
    fn process_contract_requires_step_proc_result_matching_state() {
        let state_type = Type::Named("WorkerState".to_string());
        let message_type = Type::Named("WorkerMsg".to_string());
        let init = CallableSignature {
            name: "init".to_string(),
            kind: CallableKind::ProcessInit,
            parameter_names: Vec::new(),
            parameters: Vec::new(),
            return_type: state_type.clone(),
            exact_effects: BTreeSet::new(),
            may_behaviors: BTreeSet::new(),
            determinism: Determinism::Det,
            constant_time: None,
            ifc_entry_pc: None,
            direct_recursion: false,
            mutual_recursion: false,
            body: None,
            body_ast: None,
        };
        let step = CallableSignature {
            name: "step".to_string(),
            kind: CallableKind::ProcessStep,
            parameter_names: vec!["state".to_string(), "msg".to_string()],
            parameters: vec![state_type.clone(), message_type.clone()],
            return_type: proc_result_type(Type::Named("OtherState".to_string())),
            exact_effects: BTreeSet::from([Effect::Send]),
            may_behaviors: BTreeSet::new(),
            determinism: Determinism::Nondet,
            constant_time: None,
            ifc_entry_pc: None,
            direct_recursion: false,
            mutual_recursion: false,
            body: None,
            body_ast: None,
        };
        let contract = ProcessContract {
            name: "worker".to_string(),
            state: state_type,
            message: message_type,
            mailbox_capacity: 1,
            init,
            step,
        };

        let diagnostics = check_process_contract(&contract);

        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.code == DiagnosticCode::RuntimeInvariantFailed
                    && diagnostic.message.contains("ProcResult<state type>")
            }),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn module_check_rejects_unknown_named_types_in_the_supported_subset() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: false,
            records: vec![RecordDecl {
                name: "WorkerState".to_string(),
                fields: Vec::new(),
            }],
            enums: vec![EnumDecl {
                name: "WorkerMsg".to_string(),
                variants: vec![EnumVariant {
                    name: "Tick".to_string(),
                }],
            }],
            callables: vec![CallableSignature {
                name: "broken".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["value".to_string()],
                parameters: vec![Type::Named("MissingType".to_string())],
                return_type: unit_type(),
                exact_effects: BTreeSet::new(),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: None,
                ifc_entry_pc: None,
                direct_recursion: false,
                mutual_recursion: false,
                body: None,
                body_ast: None,
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedClaimSurface)
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("admitted type surface"))
        );
        let stale_context = ["prototype-2", "kernel"].join(" ");
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains(&stale_context))
        );
    }

    #[test]
    fn module_check_rejects_bare_proc_result_as_unknown_named_type() {
        let module = module_with_return_type(Type::Named("ProcResult".to_string()));

        let diagnostics = check_module(&module);

        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.code == DiagnosticCode::UnsupportedClaimSurface
                    && diagnostic
                        .message
                        .contains("unknown named type `ProcResult`")
            }),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn capability_kind_validation_accepts_only_admitted_spawn_kinds() {
        let admitted = module_with_return_type(Type::Capability("Spawn<Worker>".to_string()));
        let admitted_diagnostics = check_module(&admitted);
        assert!(admitted_diagnostics.is_empty(), "{admitted_diagnostics:?}");

        let rejected = module_with_return_type(Type::Capability("Filesystem<Read>".to_string()));
        let rejected_diagnostics = check_module(&rejected);

        assert!(
            rejected_diagnostics.iter().any(|diagnostic| {
                diagnostic.code == DiagnosticCode::UnsupportedClaimSurface
                    && diagnostic.message.contains("admitted capability set")
            }),
            "{rejected_diagnostics:?}"
        );

        let malformed = module_with_return_type(Type::Capability(
            "Spawn<Worker>, NodeSpawn<Foo>".to_string(),
        ));
        let malformed_diagnostics = check_module(&malformed);

        assert!(
            malformed_diagnostics.iter().any(|diagnostic| {
                diagnostic.code == DiagnosticCode::UnsupportedClaimSurface
                    && diagnostic.message.contains("admitted capability set")
            }),
            "{malformed_diagnostics:?}"
        );
    }

    #[test]
    fn ifc_accepts_label_preserving_and_narrowing_safe_flows() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "safe_flow".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["value".to_string()],
                parameters: vec![Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }],
                return_type: Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                },
                exact_effects: BTreeSet::new(),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: None,
                ifc_entry_pc: Some(SecurityLabel {
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }),
                direct_recursion: false,
                mutual_recursion: false,
                body: None,
                body_ast: None,
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn archive_admits_process_id_when_profile_allows_it() {
        let module = module_with_return_type(Type::Archive(Box::new(Type::Primitive(
            PrimitiveType::ProcessId,
        ))));

        let diagnostics = check_module(&module);

        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn archive_profile_can_disable_process_id() {
        let mut profile = super::prototype_0_profile();
        profile.archive_allows_process_id = false;

        let diagnostics = super::validate_archive_inner_type(
            &Type::Primitive(PrimitiveType::ProcessId),
            &profile,
        );

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedClaimSurface)
        );
    }

    #[test]
    fn archive_rejects_authority_bearing_runtime_values() {
        let rejected_archive_types = vec![
            ("LocalPid", Type::LocalPid("Worker".to_string())),
            ("Cap", Type::Capability("SpawnCapability".to_string())),
            (
                "Lease",
                Type::Lease(Box::new(Type::Primitive(PrimitiveType::U64))),
            ),
            (
                "Revoker",
                Type::Revoker(Box::new(Type::Primitive(PrimitiveType::U64))),
            ),
            (
                "nested Cap",
                Type::Option(Box::new(Type::Capability("SpawnCapability".to_string()))),
            ),
        ];

        for (label, inner_type) in rejected_archive_types {
            let module = module_with_return_type(Type::Archive(Box::new(inner_type)));
            let diagnostics = check_module(&module);

            assert!(
                diagnostics.iter().any(|diagnostic| {
                    diagnostic.code == DiagnosticCode::UnsupportedClaimSurface
                        && diagnostic.message.contains("archive boundary")
                }),
                "{label} archive was not rejected: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn ifc_checks_nested_labeled_types() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "nested_illegal_flow".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["value".to_string()],
                parameters: vec![Type::Option(Box::new(Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                }))],
                return_type: Type::Result(
                    Box::new(Type::Labeled {
                        inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                        confidentiality: "public".to_string(),
                        integrity: "validated".to_string(),
                    }),
                    Box::new(Type::Primitive(PrimitiveType::String)),
                ),
                exact_effects: BTreeSet::new(),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: None,
                ifc_entry_pc: Some(SecurityLabel {
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }),
                direct_recursion: false,
                mutual_recursion: false,
                body: None,
                body_ast: None,
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::IfcViolation)
        );
    }

    #[test]
    fn ifc_rejects_illegal_label_transfer_and_out_of_subset_policy() {
        let illegal_flow = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "illegal_flow".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["value".to_string()],
                parameters: vec![Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                }],
                return_type: Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "public".to_string(),
                    integrity: "validated".to_string(),
                },
                exact_effects: BTreeSet::new(),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: None,
                ifc_entry_pc: Some(SecurityLabel {
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }),
                direct_recursion: false,
                mutual_recursion: false,
                body: None,
                body_ast: None,
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let policy_out_of_subset = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "unsupported_policy".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["value".to_string()],
                parameters: vec![Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "topsecret".to_string(),
                    integrity: "validated".to_string(),
                }],
                return_type: Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                },
                exact_effects: BTreeSet::new(),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: None,
                ifc_entry_pc: Some(SecurityLabel {
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }),
                direct_recursion: false,
                mutual_recursion: false,
                body: None,
                body_ast: None,
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let illegal_diagnostics = check_module(&illegal_flow);
        assert!(
            illegal_diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::IfcViolation)
        );

        let policy_diagnostics = check_module(&policy_out_of_subset);
        assert!(
            policy_diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedClaimSurface)
        );
    }

    #[test]
    fn ct_rejects_branch_constructs_even_when_secret_is_renamed() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "ct_branch".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["renamed".to_string()],
                parameters: vec![Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                }],
                return_type: Type::Primitive(PrimitiveType::U64),
                exact_effects: BTreeSet::from([Effect::Mut]),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: Some(ConstantTime::Checked),
                ifc_entry_pc: Some(SecurityLabel {
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }),
                direct_recursion: false,
                mutual_recursion: false,
                body: Some("if renamed { return renamed; } return renamed;".to_string()),
                body_ast: Some(vec![
                    BodyStatement::If {
                        condition: BodyExpr::Identifier("renamed".to_string()),
                        then_body: vec![BodyStatement::Return(BodyExpr::Identifier(
                            "renamed".to_string(),
                        ))],
                        else_body: Vec::new(),
                    },
                    BodyStatement::Return(BodyExpr::Identifier("renamed".to_string())),
                ]),
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::ConstantTimeViolation)
        );
    }

    #[test]
    fn ct_rejects_index_constructs_even_when_secret_is_renamed() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "ct_index".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["renamed".to_string()],
                parameters: vec![Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                }],
                return_type: Type::Primitive(PrimitiveType::U64),
                exact_effects: BTreeSet::from([Effect::Mut]),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: Some(ConstantTime::Checked),
                ifc_entry_pc: Some(SecurityLabel {
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }),
                direct_recursion: false,
                mutual_recursion: false,
                body: Some("return table[renamed];".to_string()),
                body_ast: Some(vec![BodyStatement::Return(BodyExpr::Index {
                    base: Box::new(BodyExpr::Identifier("table".to_string())),
                    index: Box::new(BodyExpr::Identifier("renamed".to_string())),
                })]),
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::ConstantTimeViolation)
        );
    }

    #[test]
    fn ifc_rejects_return_under_secret_program_counter() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "pc_leak".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["secret".to_string()],
                parameters: vec![Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::Bool)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                }],
                return_type: Type::Primitive(PrimitiveType::U64),
                exact_effects: BTreeSet::new(),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: None,
                ifc_entry_pc: None,
                direct_recursion: false,
                mutual_recursion: false,
                body: Some("if secret { return 1; } else { return 2; }".to_string()),
                body_ast: Some(vec![BodyStatement::If {
                    condition: BodyExpr::Identifier("secret".to_string()),
                    then_body: vec![BodyStatement::Return(BodyExpr::IntegerLiteral(1))],
                    else_body: vec![BodyStatement::Return(BodyExpr::IntegerLiteral(2))],
                }]),
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::IfcViolation),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn ct_allows_public_control_flow_in_structured_body() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "ct_public_branch".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["flag".to_string()],
                parameters: vec![Type::Primitive(PrimitiveType::Bool)],
                return_type: Type::Primitive(PrimitiveType::U64),
                exact_effects: BTreeSet::from([Effect::Mut]),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: Some(ConstantTime::Checked),
                ifc_entry_pc: None,
                direct_recursion: false,
                mutual_recursion: false,
                body: Some("if flag { return 1; } else { return 2; }".to_string()),
                body_ast: Some(vec![BodyStatement::If {
                    condition: BodyExpr::Identifier("flag".to_string()),
                    then_body: vec![BodyStatement::Return(BodyExpr::IntegerLiteral(1))],
                    else_body: vec![BodyStatement::Return(BodyExpr::IntegerLiteral(2))],
                }]),
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);

        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn ct_body_sanitizer_masks_comments_and_strings_without_leaking_delimiters() {
        let masked = super::strip_non_code_regions(r#"live /* if [ */ "match [" // if [ match"#);

        assert!(masked.contains("live"));
        assert!(!masked.contains('/'));
        assert!(!masked.contains('*'));
        assert!(!masked.contains("if"));
        assert!(!masked.contains("match"));
        assert!(!masked.contains('['));
    }

    #[test]
    fn ct_ignores_branch_and_index_markers_inside_comments() {
        let module = TypedModule {
            name: Some("demo".to_string()),
            ifc_enabled: true,
            records: Vec::new(),
            enums: Vec::new(),
            callables: vec![CallableSignature {
                name: "ct_comments".to_string(),
                kind: CallableKind::Function,
                parameter_names: vec!["secret".to_string()],
                parameters: vec![Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                }],
                return_type: Type::Labeled {
                    inner: Box::new(Type::Primitive(PrimitiveType::U64)),
                    confidentiality: "secret".to_string(),
                    integrity: "validated".to_string(),
                },
                exact_effects: BTreeSet::from([Effect::Mut]),
                may_behaviors: BTreeSet::new(),
                determinism: Determinism::Det,
                constant_time: Some(ConstantTime::Checked),
                ifc_entry_pc: Some(SecurityLabel {
                    confidentiality: "internal".to_string(),
                    integrity: "validated".to_string(),
                }),
                direct_recursion: false,
                mutual_recursion: false,
                body: Some(
                    "/* if secret { table[secret] } */ return secret; // match secret[0]"
                        .to_string(),
                ),
                body_ast: Some(vec![BodyStatement::Return(BodyExpr::Identifier(
                    "secret".to_string(),
                ))]),
            }],
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            ..TypedModule::new(None)
        };

        let diagnostics = check_module(&module);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }
}
