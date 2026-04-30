#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use strata_ast::{
    BinaryOp as AstBinaryOp, DeterminismSpec, EffectSpec, EnumDecl as AstEnumDecl, Expr as AstExpr,
    FunctionDecl, Item, MayBehaviorSpec, Module as AstModule, Pattern as AstPattern, ProcessDecl,
    RecordDecl as AstRecordDecl, SecurityLabelRef, Statement as AstStatement,
    StatementMatchArm as AstStatementMatchArm, SupervisorDecl as AstSupervisorDecl, TypeRef,
    UpgradeArm as AstUpgradeArm, UpgradeFieldMapping as AstUpgradeFieldMapping,
};
use strata_diagnostics::{Diagnostic, DiagnosticCode};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PrimitiveType {
    Bool,
    Unit,
    U32,
    I32,
    U64,
    String,
    Bytes,
    ProcessId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Primitive(PrimitiveType),
    Tuple(Vec<Type>),
    Named(String),
    Option(Box<Type>),
    Result(Box<Type>, Box<Type>),
    ProcResult(Box<Type>),
    LocalPid(String),
    RemotePid(String),
    Capability(String),
    Archive(Box<Type>),
    Lease(Box<Type>),
    Revoker(Box<Type>),
    Labeled {
        inner: Box<Type>,
        confidentiality: String,
        integrity: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Effect {
    Mut,
    Alloc,
    Send,
    Spawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MayBehavior {
    Panic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Determinism {
    Pure,
    Det,
    Nondet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstantTime {
    Checked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityLabel {
    pub confidentiality: String,
    pub integrity: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallableKind {
    Function,
    ProcessInit,
    ProcessStep,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallableSignature {
    pub name: String,
    pub kind: CallableKind,
    pub parameter_names: Vec<String>,
    pub parameters: Vec<Type>,
    pub return_type: Type,
    pub exact_effects: BTreeSet<Effect>,
    pub may_behaviors: BTreeSet<MayBehavior>,
    pub determinism: Determinism,
    pub constant_time: Option<ConstantTime>,
    pub ifc_entry_pc: Option<SecurityLabel>,
    pub direct_recursion: bool,
    pub mutual_recursion: bool,
    pub body: Option<String>,
    pub body_ast: Option<Vec<BodyStatement>>,
}

impl CallableSignature {
    pub fn is_constant_time_checked(&self) -> bool {
        matches!(self.constant_time, Some(ConstantTime::Checked))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyExpr {
    Identifier(String),
    BoolLiteral(bool),
    IntegerLiteral(u64),
    StringLiteral(String),
    Tuple(Vec<BodyExpr>),
    RecordLiteral {
        name: String,
        fields: Vec<BodyRecordField>,
    },
    Binary {
        op: BodyBinaryOp,
        left: Box<BodyExpr>,
        right: Box<BodyExpr>,
    },
    FieldAccess {
        base: Box<BodyExpr>,
        field: String,
    },
    Index {
        base: Box<BodyExpr>,
        index: Box<BodyExpr>,
    },
    Call {
        callee: String,
        arguments: Vec<BodyExpr>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyRecordField {
    pub name: String,
    pub value: BodyExpr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyBinaryOp {
    Add,
    Sub,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyStatement {
    Let {
        name: String,
        value: BodyExpr,
    },
    Assign {
        target: String,
        value: BodyExpr,
    },
    Expr(BodyExpr),
    Block(Vec<BodyStatement>),
    Return(BodyExpr),
    If {
        condition: BodyExpr,
        then_body: Vec<BodyStatement>,
        else_body: Vec<BodyStatement>,
    },
    Match {
        scrutinee: BodyExpr,
        arms: Vec<BodyMatchArm>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyMatchArm {
    pub pattern: BodyPattern,
    pub body: Vec<BodyStatement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyPattern {
    Wildcard,
    Identifier(String),
    EnumVariant(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessContract {
    pub name: String,
    pub state: Type,
    pub message: Type,
    pub mailbox_capacity: u32,
    pub init: CallableSignature,
    pub step: CallableSignature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteDecl {
    pub name: String,
    pub remote_type: Type,
    pub required_authority: Option<Type>,
    pub artifact_identity: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolDecl {
    pub name: String,
    pub required_authority: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortDecl {
    pub name: String,
    pub protocol: String,
    pub required_authority: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentDecl {
    pub name: String,
    pub export: String,
    pub required_authority: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorDecl {
    pub name: String,
    pub root_process: String,
    pub child_process: String,
    pub child_node: u32,
    pub strategy: String,
    pub partition_visible: bool,
    pub reconciliation_required: bool,
    pub cross_cluster: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeDecl {
    pub process: String,
    pub from_version: u32,
    pub to_version: u32,
    pub profile: Option<String>,
    pub admitted_states: Vec<String>,
    pub exact_effects: BTreeSet<Effect>,
    pub may_behaviors: BTreeSet<MayBehavior>,
    pub determinism: Determinism,
    pub repository_admitted: bool,
    pub archive_compatible: bool,
    pub authority_preserved_or_narrowed: bool,
    pub protocol_boundary_admitted: bool,
    pub replays_accepted_messages: bool,
    pub arms: Vec<UpgradeMigrationArm>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeMigrationArm {
    pub source_state: String,
    pub binding: String,
    pub target_state: String,
    pub field_mappings: Vec<UpgradeFieldMapping>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeFieldMapping {
    pub target_field: String,
    pub source_binding: String,
    pub source_field: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FederationDecl {
    pub from_cluster: String,
    pub to_cluster: String,
    pub profile: Option<String>,
    pub required_authority: Option<Type>,
    pub policy_admitted: bool,
    pub authority_preserved_or_attenuated: bool,
    pub ifc_flow_permitted: bool,
    pub revocation_visible: bool,
    pub protocol_negotiated: bool,
    pub transport_authenticated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtProfileDecl {
    pub profile: String,
    pub backend: String,
    pub evidence: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevocationPropagationDecl {
    pub capability_id: u64,
    pub mode: String,
    pub observed_by: Vec<String>,
    pub evidence_present: bool,
}

impl ProcessContract {
    pub fn bounded_mailbox(&self) -> bool {
        self.mailbox_capacity > 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordDecl {
    pub name: String,
    pub fields: Vec<RecordFieldDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFieldDecl {
    pub name: String,
    pub ty: Type,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumVariant {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDecl {
    pub name: String,
    pub variants: Vec<EnumVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedModule {
    pub name: Option<String>,
    pub ifc_enabled: bool,
    pub records: Vec<RecordDecl>,
    pub enums: Vec<EnumDecl>,
    pub callables: Vec<CallableSignature>,
    pub processes: Vec<ProcessContract>,
    pub remotes: Vec<RemoteDecl>,
    pub protocols: Vec<ProtocolDecl>,
    pub ports: Vec<PortDecl>,
    pub components: Vec<ComponentDecl>,
    pub supervisors: Vec<SupervisorDecl>,
    pub upgrades: Vec<UpgradeDecl>,
    pub federations: Vec<FederationDecl>,
    pub ct_profiles: Vec<CtProfileDecl>,
    pub revocation_propagations: Vec<RevocationPropagationDecl>,
}

impl TypedModule {
    pub fn new(name: Option<String>) -> Self {
        Self {
            name,
            ifc_enabled: false,
            records: Vec::new(),
            enums: Vec::new(),
            callables: Vec::new(),
            processes: Vec::new(),
            remotes: Vec::new(),
            protocols: Vec::new(),
            ports: Vec::new(),
            components: Vec::new(),
            supervisors: Vec::new(),
            upgrades: Vec::new(),
            federations: Vec::new(),
            ct_profiles: Vec::new(),
            revocation_propagations: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweringResult {
    pub module: TypedModule,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn lower_module(module: &AstModule) -> LoweringResult {
    let ifc_enabled = module
        .items
        .iter()
        .any(|item| matches!(item, Item::Security(security) if security.enables_ifc));
    let mut lowered = TypedModule::new(module.name.as_ref().map(identifier_text));
    lowered.ifc_enabled = ifc_enabled;
    let mut diagnostics = Vec::new();

    for item in &module.items {
        match item {
            Item::Import(_) => {}
            Item::Security(_) => {}
            Item::Record(record) => lowered.records.push(lower_record(record)),
            Item::Enum(enum_decl) => lowered.enums.push(lower_enum(enum_decl)),
            Item::Function(function) => {
                match lower_callable(function, CallableKind::Function, ifc_enabled) {
                    Ok(callable) => lowered.callables.push(callable),
                    Err(diagnostic) => diagnostics.push(diagnostic),
                }
            }
            Item::Process(process) => match lower_process(process, ifc_enabled) {
                Ok(contract) => lowered.processes.push(contract),
                Err(process_diagnostics) => diagnostics.extend(process_diagnostics),
            },
            Item::Remote(remote) => {
                let remote_type = lower_type_ref(&remote.remote_type);
                let required_authority = remote
                    .required_authority
                    .as_ref()
                    .map(lower_type_ref)
                    .transpose();
                let artifact_identity = remote
                    .artifact_identity
                    .as_ref()
                    .map(lower_type_ref)
                    .transpose();
                match (remote_type, required_authority, artifact_identity) {
                    (Ok(remote_type), Ok(required_authority), Ok(artifact_identity)) => {
                        lowered.remotes.push(RemoteDecl {
                            name: identifier_text(&remote.name),
                            remote_type,
                            required_authority,
                            artifact_identity,
                        });
                    }
                    (Err(diagnostic), _, _) | (_, Err(diagnostic), _) | (_, _, Err(diagnostic)) => {
                        diagnostics.push(diagnostic)
                    }
                }
            }
            Item::Protocol(protocol) => {
                match protocol
                    .required_authority
                    .as_ref()
                    .map(lower_type_ref)
                    .transpose()
                {
                    Ok(required_authority) => lowered.protocols.push(ProtocolDecl {
                        name: identifier_text(&protocol.name),
                        required_authority,
                    }),
                    Err(diagnostic) => diagnostics.push(diagnostic),
                }
            }
            Item::Port(port) => match port
                .required_authority
                .as_ref()
                .map(lower_type_ref)
                .transpose()
            {
                Ok(required_authority) => lowered.ports.push(PortDecl {
                    name: identifier_text(&port.name),
                    protocol: identifier_text(&port.protocol),
                    required_authority,
                }),
                Err(diagnostic) => diagnostics.push(diagnostic),
            },
            Item::Component(component) => {
                match component
                    .required_authority
                    .as_ref()
                    .map(lower_type_ref)
                    .transpose()
                {
                    Ok(required_authority) => lowered.components.push(ComponentDecl {
                        name: identifier_text(&component.name),
                        export: identifier_text(&component.export),
                        required_authority,
                    }),
                    Err(diagnostic) => diagnostics.push(diagnostic),
                }
            }
            Item::Supervisor(supervisor) => lowered.supervisors.push(lower_supervisor(supervisor)),
            Item::Upgrade(upgrade) => {
                let exact_effects = upgrade
                    .exact_effects
                    .iter()
                    .copied()
                    .map(lower_effect)
                    .collect::<BTreeSet<_>>();
                let may_behaviors = upgrade
                    .may_behaviors
                    .iter()
                    .copied()
                    .map(lower_may_behavior)
                    .collect::<BTreeSet<_>>();
                lowered.upgrades.push(UpgradeDecl {
                    process: identifier_text(&upgrade.process),
                    from_version: upgrade.from_version,
                    to_version: upgrade.to_version,
                    profile: upgrade.profile.as_ref().map(identifier_text),
                    admitted_states: upgrade
                        .admitted_states
                        .iter()
                        .map(identifier_text)
                        .collect(),
                    exact_effects,
                    may_behaviors,
                    determinism: upgrade
                        .determinism
                        .map_or(Determinism::Nondet, lower_determinism),
                    repository_admitted: upgrade.repository_admitted,
                    archive_compatible: upgrade.archive_compatible,
                    authority_preserved_or_narrowed: upgrade.authority_preserved_or_narrowed,
                    protocol_boundary_admitted: upgrade.protocol_boundary_admitted,
                    replays_accepted_messages: upgrade.replays_accepted_messages,
                    arms: upgrade.arms.iter().map(lower_upgrade_arm).collect(),
                });
            }
            Item::Federation(federation) => {
                let required_authority = federation
                    .required_authority
                    .as_ref()
                    .map(lower_type_ref)
                    .transpose();
                match required_authority {
                    Ok(required_authority) => lowered.federations.push(FederationDecl {
                        from_cluster: identifier_text(&federation.from_cluster),
                        to_cluster: identifier_text(&federation.to_cluster),
                        profile: federation.profile.as_ref().map(identifier_text),
                        required_authority,
                        policy_admitted: federation.policy_admitted,
                        authority_preserved_or_attenuated: federation
                            .authority_preserved_or_attenuated,
                        ifc_flow_permitted: federation.ifc_flow_permitted,
                        revocation_visible: federation.revocation_visible,
                        protocol_negotiated: federation.protocol_negotiated,
                        transport_authenticated: federation.transport_authenticated,
                    }),
                    Err(diagnostic) => diagnostics.push(diagnostic),
                }
            }
            Item::CtProfile(profile) => {
                let evidence = profile.evidence.as_ref().map(lower_type_ref).transpose();
                match evidence {
                    Ok(evidence) => lowered.ct_profiles.push(CtProfileDecl {
                        profile: identifier_text(&profile.profile),
                        backend: identifier_text(&profile.backend),
                        evidence,
                    }),
                    Err(diagnostic) => diagnostics.push(diagnostic),
                }
            }
            Item::RevocationPropagation(propagation) => {
                lowered
                    .revocation_propagations
                    .push(RevocationPropagationDecl {
                        capability_id: propagation.capability_id,
                        mode: identifier_text(&propagation.mode),
                        observed_by: propagation
                            .observed_by
                            .iter()
                            .map(identifier_text)
                            .collect(),
                        evidence_present: propagation.evidence_present,
                    });
            }
            Item::Unsupported(unsupported) => diagnostics.push(Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                format!(
                    "`{}` is outside the prototype-0 admitted source surface",
                    unsupported.keyword.0
                ),
            )),
        }
    }

    LoweringResult {
        module: lowered,
        diagnostics,
    }
}

fn lower_record(record: &AstRecordDecl) -> RecordDecl {
    RecordDecl {
        name: identifier_text(&record.name),
        fields: record
            .fields
            .iter()
            .filter_map(|field| {
                lower_type_ref(&field.ty).ok().map(|ty| RecordFieldDecl {
                    name: identifier_text(&field.name),
                    ty,
                })
            })
            .collect(),
    }
}

fn lower_supervisor(supervisor: &AstSupervisorDecl) -> SupervisorDecl {
    SupervisorDecl {
        name: identifier_text(&supervisor.name),
        root_process: identifier_text(&supervisor.root_process),
        child_process: identifier_text(&supervisor.child_process),
        child_node: supervisor.child_node,
        strategy: identifier_text(&supervisor.strategy),
        partition_visible: supervisor.partition_visible,
        reconciliation_required: supervisor.reconciliation_required,
        cross_cluster: supervisor.cross_cluster,
    }
}

fn lower_upgrade_arm(arm: &AstUpgradeArm) -> UpgradeMigrationArm {
    UpgradeMigrationArm {
        source_state: identifier_text(&arm.source_state),
        binding: identifier_text(&arm.binding),
        target_state: identifier_text(&arm.target_state),
        field_mappings: arm
            .field_mappings
            .iter()
            .map(lower_upgrade_field_mapping)
            .collect(),
    }
}

fn lower_upgrade_field_mapping(mapping: &AstUpgradeFieldMapping) -> UpgradeFieldMapping {
    UpgradeFieldMapping {
        target_field: identifier_text(&mapping.target_field),
        source_binding: identifier_text(&mapping.source_binding),
        source_field: identifier_text(&mapping.source_field),
    }
}

fn lower_enum(enum_decl: &AstEnumDecl) -> EnumDecl {
    EnumDecl {
        name: identifier_text(&enum_decl.name),
        variants: enum_decl
            .variants
            .iter()
            .map(|variant| EnumVariant {
                name: identifier_text(&variant.name),
            })
            .collect(),
    }
}

fn lower_process(
    process: &ProcessDecl,
    ifc_enabled: bool,
) -> Result<ProcessContract, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();

    let state = match lower_type_ref(&process.state_type) {
        Ok(ty) => ty,
        Err(diagnostic) => {
            diagnostics.push(diagnostic);
            Type::Named(identifier_text(&process.state_type.name))
        }
    };
    let message = match lower_type_ref(&process.message_type) {
        Ok(ty) => ty,
        Err(diagnostic) => {
            diagnostics.push(diagnostic);
            Type::Named(identifier_text(&process.message_type.name))
        }
    };

    let init = match lower_callable(&process.init, CallableKind::ProcessInit, ifc_enabled) {
        Ok(callable) => callable,
        Err(diagnostic) => {
            diagnostics.push(diagnostic);
            return Err(diagnostics);
        }
    };
    let step = match lower_callable(&process.step, CallableKind::ProcessStep, ifc_enabled) {
        Ok(callable) => callable,
        Err(diagnostic) => {
            diagnostics.push(diagnostic);
            return Err(diagnostics);
        }
    };

    if diagnostics.is_empty() {
        Ok(ProcessContract {
            name: identifier_text(&process.name),
            state,
            message,
            mailbox_capacity: process.mailbox_capacity,
            init,
            step,
        })
    } else {
        Err(diagnostics)
    }
}

fn lower_callable(
    function: &FunctionDecl,
    kind: CallableKind,
    ifc_enabled: bool,
) -> Result<CallableSignature, Diagnostic> {
    if function.ifc_entry_pc.is_some() && !ifc_enabled {
        return Err(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "callable `{}` uses an IFC entry-pc bound without enabling IFC",
                function.name.0
            ),
        ));
    }

    if function.constant_time_checked && !ifc_enabled {
        return Err(Diagnostic::error(
            DiagnosticCode::UnsupportedClaimSurface,
            format!(
                "callable `{}` cannot claim checked constant-time without IFC enabled",
                function.name.0
            ),
        ));
    }

    let parameters = function
        .parameters
        .iter()
        .map(|parameter| lower_type_ref(&parameter.ty))
        .collect::<Result<Vec<_>, _>>()?;
    let parameter_names = function
        .parameters
        .iter()
        .map(|parameter| identifier_text(&parameter.name))
        .collect::<Vec<_>>();

    let return_type = lower_type_ref(&function.return_type)?;
    let body_ast = function
        .body_ast
        .as_ref()
        .map(|statements| lower_body_statements(statements, function.constant_time_checked))
        .transpose()?;

    Ok(CallableSignature {
        name: identifier_text(&function.name),
        kind,
        parameter_names,
        parameters,
        return_type,
        exact_effects: function
            .exact_effects
            .iter()
            .copied()
            .map(lower_effect)
            .collect(),
        may_behaviors: function
            .may_behaviors
            .iter()
            .copied()
            .map(lower_may_behavior)
            .collect(),
        determinism: function
            .determinism
            .map(lower_determinism)
            .unwrap_or(Determinism::Det),
        constant_time: function
            .constant_time_checked
            .then_some(ConstantTime::Checked),
        ifc_entry_pc: function.ifc_entry_pc.as_ref().map(lower_security_label),
        direct_recursion: function.direct_recursion,
        mutual_recursion: function.mutual_recursion,
        body: function.body.clone(),
        body_ast,
    })
}

fn lower_body_statements(
    statements: &[AstStatement],
    allow_index_expr: bool,
) -> Result<Vec<BodyStatement>, Diagnostic> {
    statements
        .iter()
        .map(|statement| lower_body_statement(statement, allow_index_expr))
        .collect()
}

fn lower_body_statement(
    statement: &AstStatement,
    allow_index_expr: bool,
) -> Result<BodyStatement, Diagnostic> {
    match statement {
        AstStatement::Let { name, value } => Ok(BodyStatement::Let {
            name: identifier_text(name),
            value: lower_body_expr(value, allow_index_expr)?,
        }),
        AstStatement::Assign { target, value } => Ok(BodyStatement::Assign {
            target: identifier_text(target),
            value: lower_body_expr(value, allow_index_expr)?,
        }),
        AstStatement::Expr(expr) => Ok(BodyStatement::Expr(lower_body_expr(
            expr,
            allow_index_expr,
        )?)),
        AstStatement::Block(statements) => Ok(BodyStatement::Block(lower_body_statements(
            statements,
            allow_index_expr,
        )?)),
        AstStatement::Return(expr) => Ok(BodyStatement::Return(lower_body_expr(
            expr,
            allow_index_expr,
        )?)),
        AstStatement::If {
            condition,
            then_body,
            else_body,
        } => Ok(BodyStatement::If {
            condition: lower_body_expr(condition, allow_index_expr)?,
            then_body: lower_body_statements(then_body, allow_index_expr)?,
            else_body: lower_body_statements(else_body, allow_index_expr)?,
        }),
        AstStatement::Match { scrutinee, arms } => Ok(BodyStatement::Match {
            scrutinee: lower_body_expr(scrutinee, allow_index_expr)?,
            arms: arms
                .iter()
                .map(|arm| lower_body_match_arm(arm, allow_index_expr))
                .collect::<Result<_, _>>()?,
        }),
    }
}

fn lower_body_match_arm(
    arm: &AstStatementMatchArm,
    allow_index_expr: bool,
) -> Result<BodyMatchArm, Diagnostic> {
    Ok(BodyMatchArm {
        pattern: lower_body_pattern(&arm.pattern),
        body: lower_body_statements(&arm.body, allow_index_expr)?,
    })
}

fn lower_body_pattern(pattern: &AstPattern) -> BodyPattern {
    match pattern {
        AstPattern::Wildcard => BodyPattern::Wildcard,
        AstPattern::Identifier(identifier) => BodyPattern::Identifier(identifier_text(identifier)),
        AstPattern::EnumVariant(identifier) => {
            BodyPattern::EnumVariant(identifier_text(identifier))
        }
    }
}

fn lower_body_expr(expr: &AstExpr, allow_index_expr: bool) -> Result<BodyExpr, Diagnostic> {
    match expr {
        AstExpr::Identifier(identifier) => Ok(BodyExpr::Identifier(identifier_text(identifier))),
        AstExpr::BoolLiteral(value) => Ok(BodyExpr::BoolLiteral(*value)),
        AstExpr::IntegerLiteral(value) => Ok(BodyExpr::IntegerLiteral(*value)),
        AstExpr::StringLiteral(value) => Ok(BodyExpr::StringLiteral(value.clone())),
        AstExpr::Tuple(elements) => Ok(BodyExpr::Tuple(
            elements
                .iter()
                .map(|element| lower_body_expr(element, allow_index_expr))
                .collect::<Result<Vec<_>, _>>()?,
        )),
        AstExpr::RecordLiteral { name, fields } => Ok(BodyExpr::RecordLiteral {
            name: identifier_text(name),
            fields: fields
                .iter()
                .map(|field| {
                    Ok(BodyRecordField {
                        name: identifier_text(&field.name),
                        value: lower_body_expr(&field.value, allow_index_expr)?,
                    })
                })
                .collect::<Result<Vec<_>, Diagnostic>>()?,
        }),
        AstExpr::Binary { op, left, right } => Ok(BodyExpr::Binary {
            op: lower_body_binary_op(*op),
            left: Box::new(lower_body_expr(left, allow_index_expr)?),
            right: Box::new(lower_body_expr(right, allow_index_expr)?),
        }),
        AstExpr::FieldAccess { base, field } => Ok(BodyExpr::FieldAccess {
            base: Box::new(lower_body_expr(base, allow_index_expr)?),
            field: identifier_text(field),
        }),
        AstExpr::Index { base, index } if allow_index_expr => Ok(BodyExpr::Index {
            base: Box::new(lower_body_expr(base, allow_index_expr)?),
            index: Box::new(lower_body_expr(index, allow_index_expr)?),
        }),
        AstExpr::Index { .. } => Err(Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            "index expressions are outside the prototype-0 admitted body subset",
        )),
        AstExpr::Call { callee, arguments } => Ok(BodyExpr::Call {
            callee: identifier_text(callee),
            arguments: arguments
                .iter()
                .map(|argument| lower_body_expr(argument, allow_index_expr))
                .collect::<Result<Vec<_>, _>>()?,
        }),
        AstExpr::If { .. } | AstExpr::Match { .. } | AstExpr::Return(_) => Err(Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            "expression-level control flow is outside the prototype-0 admitted body subset",
        )),
    }
}

fn lower_body_binary_op(op: AstBinaryOp) -> BodyBinaryOp {
    match op {
        AstBinaryOp::Add => BodyBinaryOp::Add,
        AstBinaryOp::Sub => BodyBinaryOp::Sub,
    }
}

fn lower_type_ref(type_ref: &TypeRef) -> Result<Type, Diagnostic> {
    lower_type_name(&type_ref.name.0)
}

fn lower_type_name(raw: &str) -> Result<Type, Diagnostic> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            "empty type name is not valid in the prototype-0 type surface",
        ));
    }

    match raw {
        "Bool" => Ok(Type::Primitive(PrimitiveType::Bool)),
        "Unit" => Ok(Type::Primitive(PrimitiveType::Unit)),
        "U32" => Ok(Type::Primitive(PrimitiveType::U32)),
        "I32" => Ok(Type::Primitive(PrimitiveType::I32)),
        "U64" => Ok(Type::Primitive(PrimitiveType::U64)),
        "String" => Ok(Type::Primitive(PrimitiveType::String)),
        "Bytes" => Ok(Type::Primitive(PrimitiveType::Bytes)),
        "ProcessId" => Ok(Type::Primitive(PrimitiveType::ProcessId)),
        _ => {
            if let Some(inner) = unwrap_generic(raw, "LocalPid")? {
                return Ok(Type::LocalPid(
                    validate_named_generic_argument(raw, "LocalPid", inner)?.to_string(),
                ));
            }
            if let Some(inner) = unwrap_generic(raw, "RemotePid")? {
                return Ok(Type::RemotePid(
                    validate_named_generic_argument(raw, "RemotePid", inner)?.to_string(),
                ));
            }
            if let Some(inner) = unwrap_generic(raw, "Cap")? {
                return Ok(Type::Capability(
                    validate_capability_kind_argument(raw, inner)?.to_string(),
                ));
            }
            if let Some(inner) = unwrap_generic(raw, "Archive")? {
                return Ok(Type::Archive(Box::new(lower_single_type_argument(
                    raw, "Archive", inner,
                )?)));
            }
            if let Some(inner) = unwrap_generic(raw, "Lease")? {
                return Ok(Type::Lease(Box::new(lower_single_type_argument(
                    raw, "Lease", inner,
                )?)));
            }
            if let Some(inner) = unwrap_generic(raw, "Revoker")? {
                return Ok(Type::Revoker(Box::new(lower_single_type_argument(
                    raw, "Revoker", inner,
                )?)));
            }
            if let Some(inner) = unwrap_generic(raw, "Option")? {
                return Ok(Type::Option(Box::new(lower_single_type_argument(
                    raw, "Option", inner,
                )?)));
            }
            if let Some(inner) = unwrap_generic(raw, "Tuple")? {
                let parts = split_generic_arguments(inner, raw)?;
                if !(2..=3).contains(&parts.len()) {
                    return Err(Diagnostic::error(
                        DiagnosticCode::UnsupportedFeature,
                        format!("`{raw}` is not a valid prototype-0 tuple arity"),
                    ));
                }
                let lowered = parts
                    .into_iter()
                    .map(lower_type_name)
                    .collect::<Result<Vec<_>, _>>()?;
                return Ok(Type::Tuple(lowered));
            }
            if let Some(inner) = unwrap_generic(raw, "Result")? {
                let parts = split_generic_arguments(inner, raw)?;
                if parts.len() != 2 {
                    return Err(Diagnostic::error(
                        DiagnosticCode::UnsupportedFeature,
                        format!("`{raw}` is not a valid two-argument Result type"),
                    ));
                }
                return Ok(Type::Result(
                    Box::new(lower_type_name(parts[0])?),
                    Box::new(lower_type_name(parts[1])?),
                ));
            }
            if let Some(inner) = unwrap_generic(raw, "ProcResult")? {
                let parts = split_generic_arguments(inner, raw)?;
                if parts.len() != 1 {
                    return Err(Diagnostic::error(
                        DiagnosticCode::UnsupportedFeature,
                        format!("`{raw}` is not a valid one-argument ProcResult type"),
                    ));
                }
                return Ok(Type::ProcResult(Box::new(lower_type_name(parts[0])?)));
            }
            if let Some(inner) = unwrap_generic(raw, "Labeled")? {
                let parts = split_generic_arguments(inner, raw)?;
                if parts.len() != 3 {
                    return Err(Diagnostic::error(
                        DiagnosticCode::UnsupportedFeature,
                        format!("`{raw}` is not a valid three-argument Labeled type"),
                    ));
                }
                return Ok(Type::Labeled {
                    inner: Box::new(lower_type_name(parts[0])?),
                    confidentiality: parts[1].trim().to_string(),
                    integrity: parts[2].trim().to_string(),
                });
            }

            if raw.contains('<') || raw.contains('>') {
                return Err(Diagnostic::error(
                    DiagnosticCode::UnsupportedClaimSurface,
                    format!("`{raw}` is outside the prototype-0 admitted generic type surface"),
                ));
            }

            Ok(Type::Named(raw.to_string()))
        }
    }
}

fn unwrap_generic<'a>(raw: &'a str, outer: &str) -> Result<Option<&'a str>, Diagnostic> {
    let prefix = format!("{outer}<");
    if !raw.starts_with(&prefix) {
        return Ok(None);
    }
    if !raw.ends_with('>') {
        return Err(Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            format!("`{raw}` has an unterminated generic type application"),
        ));
    }

    Ok(Some(&raw[prefix.len()..raw.len() - 1]))
}

fn validate_named_generic_argument<'a>(
    raw: &str,
    outer: &str,
    inner: &'a str,
) -> Result<&'a str, Diagnostic> {
    let inner = inner.trim();
    if !is_identifier_name(inner) {
        return Err(invalid_generic_argument(raw, outer));
    }

    Ok(inner)
}

fn validate_capability_kind_argument<'a>(raw: &str, inner: &'a str) -> Result<&'a str, Diagnostic> {
    let inner = inner.trim();
    if inner.is_empty() {
        return Err(invalid_generic_argument(raw, "Cap"));
    }

    if let Some(open_index) = inner.find('<') {
        let kind_name = inner[..open_index].trim();
        let Some(close_index) = matching_angle_close_index(inner, open_index) else {
            return Err(invalid_generic_argument(raw, "Cap"));
        };

        if !is_identifier_name(kind_name) || close_index + 1 != inner.len() {
            return Err(invalid_generic_argument(raw, "Cap"));
        }

        let kind_inner = inner[open_index + 1..close_index].trim();
        if kind_name == "CrossCluster" {
            let parts = split_generic_arguments(kind_inner, raw)?;
            if parts.len() != 2 || parts.iter().any(|part| !is_identifier_name(part.trim())) {
                return Err(invalid_generic_argument(raw, "Cap"));
            }
        } else {
            validate_named_generic_argument(raw, "Cap", kind_inner)?;
        }
    } else if !is_identifier_name(inner) {
        return Err(invalid_generic_argument(raw, "Cap"));
    }

    Ok(inner)
}

fn invalid_generic_argument(raw: &str, outer: &str) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::UnsupportedClaimSurface,
        format!("`{raw}` is not a valid prototype-0 `{outer}` type application"),
    )
}

fn lower_single_type_argument(raw: &str, outer: &str, inner: &str) -> Result<Type, Diagnostic> {
    let parts = split_generic_arguments(inner, raw)?;
    if parts.len() != 1 {
        return Err(Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            format!("`{raw}` is not a valid one-argument `{outer}` type"),
        ));
    }

    lower_type_name(parts[0])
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

fn is_identifier_char(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

fn is_identifier_name(raw: &str) -> bool {
    let mut chars = raw.chars();
    let Some(first) = chars.next() else {
        return false;
    };

    (first == '_' || first.is_ascii_alphabetic()) && chars.all(is_identifier_char)
}

fn split_generic_arguments<'a>(raw: &'a str, source: &str) -> Result<Vec<&'a str>, Diagnostic> {
    if raw.trim().is_empty() {
        return Err(invalid_generic_argument_list(source));
    }

    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;

    for (index, ch) in raw.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => {
                if depth == 0 {
                    return Err(Diagnostic::error(
                        DiagnosticCode::UnsupportedFeature,
                        format!("`{source}` contains an unmatched `>` in a generic argument list"),
                    ));
                }
                depth -= 1;
            }
            ',' if depth == 0 => {
                let part = raw[start..index].trim();
                if part.is_empty() {
                    return Err(invalid_generic_argument_list(source));
                }
                parts.push(part);
                start = index + 1;
            }
            _ => {}
        }
    }

    if depth != 0 {
        return Err(Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            format!("`{source}` contains an unbalanced generic argument list"),
        ));
    }

    let tail = raw[start..].trim();
    if tail.is_empty() {
        return Err(invalid_generic_argument_list(source));
    }
    parts.push(tail);

    Ok(parts)
}

fn invalid_generic_argument_list(source: &str) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::UnsupportedFeature,
        format!("`{source}` contains an empty generic argument"),
    )
}

fn lower_effect(effect: EffectSpec) -> Effect {
    match effect {
        EffectSpec::Mut => Effect::Mut,
        EffectSpec::Alloc => Effect::Alloc,
        EffectSpec::Send => Effect::Send,
        EffectSpec::Spawn => Effect::Spawn,
    }
}

fn lower_may_behavior(behavior: MayBehaviorSpec) -> MayBehavior {
    match behavior {
        MayBehaviorSpec::Panic => MayBehavior::Panic,
    }
}

fn lower_determinism(determinism: DeterminismSpec) -> Determinism {
    match determinism {
        DeterminismSpec::Pure => Determinism::Pure,
        DeterminismSpec::Det => Determinism::Det,
        DeterminismSpec::Nondet => Determinism::Nondet,
    }
}

fn lower_security_label(label: &SecurityLabelRef) -> SecurityLabel {
    SecurityLabel {
        confidentiality: identifier_text(&label.confidentiality),
        integrity: identifier_text(&label.integrity),
    }
}

fn identifier_text(identifier: &strata_ast::Identifier) -> String {
    identifier.0.to_string()
}

#[cfg(test)]
mod tests {
    use strata_ast::{
        DeterminismSpec, EffectSpec, EnumVariant, Expr, FunctionDecl, Item, Module, Parameter,
        ProcessDecl, RecordDecl, SecurityDecl, SecurityLabelRef, Statement, TypeRef,
        UnsupportedItem,
    };
    use strata_diagnostics::DiagnosticCode;

    use super::{
        BodyExpr, BodyStatement, CallableKind, ConstantTime, Determinism, Effect, PrimitiveType,
        Type, lower_module,
    };

    fn ident(name: &str) -> strata_ast::Identifier {
        strata_ast::Identifier::from(name)
    }

    fn type_ref(name: &str) -> TypeRef {
        TypeRef { name: ident(name) }
    }

    fn function(name: &str) -> FunctionDecl {
        FunctionDecl {
            name: ident(name),
            parameters: vec![Parameter {
                name: ident("value"),
                ty: type_ref("U64"),
            }],
            return_type: type_ref("U64"),
            exact_effects: vec![EffectSpec::Alloc],
            may_behaviors: vec![],
            determinism: Some(DeterminismSpec::Det),
            direct_recursion: true,
            mutual_recursion: true,
            constant_time_checked: false,
            ifc_entry_pc: None,
            body: None,
            body_ast: None,
        }
    }

    #[test]
    fn lowers_records_enums_and_functions() {
        let mut module = Module::from_source("module demo;");
        module.name = Some(ident("demo"));
        module.items = vec![
            Item::Record(RecordDecl {
                name: ident("WorkerState"),
                fields: Vec::new(),
            }),
            Item::Enum(strata_ast::EnumDecl {
                name: ident("WorkerMsg"),
                variants: vec![EnumVariant {
                    name: ident("Tick"),
                }],
            }),
            Item::Function(function("build_value")),
        ];

        let lowered = lower_module(&module);

        assert!(lowered.diagnostics.is_empty());
        assert_eq!(lowered.module.name.as_deref(), Some("demo"));
        assert_eq!(lowered.module.records.len(), 1);
        assert_eq!(lowered.module.enums.len(), 1);
        assert_eq!(lowered.module.callables.len(), 1);

        let callable = &lowered.module.callables[0];
        assert_eq!(callable.kind, CallableKind::Function);
        assert_eq!(callable.parameter_names, vec!["value"]);
        assert_eq!(callable.return_type, Type::Primitive(PrimitiveType::U64));
        assert!(callable.exact_effects.contains(&Effect::Alloc));
        assert_eq!(callable.determinism, Determinism::Det);
    }

    #[test]
    fn lowers_structured_function_bodies() {
        let mut module = Module::from_source("module demo;");
        let mut function = function("identity");
        function.body = Some("return value;".to_string());
        function.body_ast = Some(vec![Statement::Return(Expr::Identifier(ident("value")))]);
        module.items = vec![Item::Function(function)];

        let lowered = lower_module(&module);

        assert!(lowered.diagnostics.is_empty(), "{:?}", lowered.diagnostics);
        assert_eq!(
            lowered.module.callables[0].body_ast,
            Some(vec![BodyStatement::Return(BodyExpr::Identifier(
                "value".to_string()
            ))])
        );
    }

    #[test]
    fn lower_module_rejects_index_expressions_from_source_bodies() {
        let mut module = Module::from_source("module demo;");
        let mut function = function("lookup");
        function.body = Some("return table[value];".to_string());
        function.body_ast = Some(vec![Statement::Return(Expr::Index {
            base: Box::new(Expr::Identifier(ident("table"))),
            index: Box::new(Expr::Identifier(ident("value"))),
        })]);
        module.items = vec![Item::Function(function)];

        let lowered = lower_module(&module);

        assert!(lowered.module.callables.is_empty());
        assert!(
            lowered
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature),
            "index expressions should stay outside the admitted body subset"
        );
    }

    #[test]
    fn lowers_process_contracts_with_ifc_and_ct_metadata() {
        let mut module = Module::from_source("module demo;");
        module.items = vec![
            Item::Security(SecurityDecl { enables_ifc: true }),
            Item::Process(Box::new(ProcessDecl {
                name: ident("Worker"),
                state_type: type_ref("WorkerState"),
                message_type: type_ref("WorkerMsg"),
                mailbox_capacity: 64,
                init: FunctionDecl {
                    name: ident("init"),
                    parameters: vec![Parameter {
                        name: ident("cfg"),
                        ty: type_ref("Archive<Result<U64, ProcessId>>"),
                    }],
                    return_type: type_ref("WorkerState"),
                    exact_effects: vec![],
                    may_behaviors: vec![],
                    determinism: Some(DeterminismSpec::Det),
                    direct_recursion: false,
                    mutual_recursion: false,
                    constant_time_checked: false,
                    ifc_entry_pc: None,
                    body: None,
                    body_ast: None,
                },
                step: FunctionDecl {
                    name: ident("step"),
                    parameters: vec![
                        Parameter {
                            name: ident("state"),
                            ty: type_ref("WorkerState"),
                        },
                        Parameter {
                            name: ident("msg"),
                            ty: type_ref("WorkerMsg"),
                        },
                    ],
                    return_type: type_ref("ProcResult<WorkerState>"),
                    exact_effects: vec![EffectSpec::Send],
                    may_behaviors: vec![strata_ast::MayBehaviorSpec::Panic],
                    determinism: Some(DeterminismSpec::Nondet),
                    direct_recursion: false,
                    mutual_recursion: false,
                    constant_time_checked: false,
                    ifc_entry_pc: Some(SecurityLabelRef {
                        confidentiality: ident("internal"),
                        integrity: ident("validated"),
                    }),
                    body: None,
                    body_ast: None,
                },
            })),
            Item::Function(FunctionDecl {
                name: ident("ct_leaf"),
                parameters: vec![Parameter {
                    name: ident("secret"),
                    ty: type_ref("Labeled<U64, secret, validated>"),
                }],
                return_type: type_ref("U64"),
                exact_effects: vec![EffectSpec::Mut],
                may_behaviors: vec![],
                determinism: Some(DeterminismSpec::Det),
                direct_recursion: false,
                mutual_recursion: false,
                constant_time_checked: true,
                ifc_entry_pc: Some(SecurityLabelRef {
                    confidentiality: ident("internal"),
                    integrity: ident("validated"),
                }),
                body: None,
                body_ast: None,
            }),
        ];

        let lowered = lower_module(&module);

        assert!(lowered.diagnostics.is_empty());
        assert!(lowered.module.ifc_enabled);
        assert_eq!(lowered.module.processes.len(), 1);
        assert_eq!(lowered.module.callables.len(), 1);

        let process = &lowered.module.processes[0];
        assert_eq!(process.mailbox_capacity, 64);
        assert_eq!(
            process.init.parameters[0],
            Type::Archive(Box::new(Type::Result(
                Box::new(Type::Primitive(PrimitiveType::U64)),
                Box::new(Type::Primitive(PrimitiveType::ProcessId)),
            )))
        );
        assert_eq!(
            process.step.return_type,
            Type::ProcResult(Box::new(Type::Named("WorkerState".to_string())))
        );

        let ct = &lowered.module.callables[0];
        assert_eq!(ct.constant_time, Some(ConstantTime::Checked));
    }

    #[test]
    fn lower_module_treats_ifc_as_module_wide_regardless_of_order() {
        let mut module = Module::from_source("module demo;");
        module.items = vec![
            Item::Function(FunctionDecl {
                name: ident("flow"),
                parameters: vec![Parameter {
                    name: ident("value"),
                    ty: type_ref("Labeled<U64, internal, validated>"),
                }],
                return_type: type_ref("Labeled<U64, secret, validated>"),
                exact_effects: Vec::new(),
                may_behaviors: Vec::new(),
                determinism: Some(DeterminismSpec::Det),
                direct_recursion: false,
                mutual_recursion: false,
                constant_time_checked: false,
                ifc_entry_pc: Some(SecurityLabelRef {
                    confidentiality: ident("internal"),
                    integrity: ident("validated"),
                }),
                body: None,
                body_ast: None,
            }),
            Item::Security(SecurityDecl { enables_ifc: true }),
        ];

        let lowered = lower_module(&module);

        assert!(lowered.diagnostics.is_empty(), "{:?}", lowered.diagnostics);
        assert!(lowered.module.ifc_enabled);
        assert_eq!(lowered.module.callables.len(), 1);
        assert!(lowered.module.callables[0].ifc_entry_pc.is_some());
    }

    #[test]
    fn reports_unsupported_items_and_ct_without_ifc() {
        let mut module = Module::from_source("module demo;");
        module.items = vec![
            Item::Unsupported(UnsupportedItem {
                keyword: ident("protocol"),
            }),
            Item::Function(FunctionDecl {
                name: ident("ct_leaf"),
                parameters: Vec::new(),
                return_type: type_ref("U64"),
                exact_effects: vec![EffectSpec::Mut],
                may_behaviors: Vec::new(),
                determinism: Some(DeterminismSpec::Det),
                direct_recursion: false,
                mutual_recursion: false,
                constant_time_checked: true,
                ifc_entry_pc: None,
                body: None,
                body_ast: None,
            }),
        ];

        let lowered = lower_module(&module);

        assert_eq!(lowered.diagnostics.len(), 2);
        assert!(
            lowered
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature)
        );
        assert!(
            lowered
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedClaimSurface)
        );
    }

    #[test]
    fn generic_type_argument_splitting_handles_nesting() {
        let ty = super::lower_type_name(
            "Result<Archive<U64>, Tuple<ProcessId, ProcResult<WorkerState>>>",
        )
        .expect("nested generic type should lower");

        assert_eq!(
            ty,
            Type::Result(
                Box::new(Type::Archive(Box::new(Type::Primitive(PrimitiveType::U64)))),
                Box::new(Type::Tuple(vec![
                    Type::Primitive(PrimitiveType::ProcessId),
                    Type::ProcResult(Box::new(Type::Named("WorkerState".to_string()))),
                ])),
            )
        );
    }

    #[test]
    fn generic_type_argument_splitting_rejects_empty_arguments() {
        for raw in [
            "",
            "Option<>",
            "Option<, U64>",
            "Option<U64,>",
            "Result<, U64>",
            "Result<U64,>",
            "Result<U64,, ProcessId>",
            "Tuple<U64, >",
            "ProcResult<>",
            "Labeled<U64, secret,>",
            "Archive<>",
            "Lease<>",
            "Revoker<>",
        ] {
            let diagnostic =
                super::lower_type_name(raw).expect_err("empty generic arguments should fail");

            assert_eq!(diagnostic.code, DiagnosticCode::UnsupportedFeature);
        }
    }

    #[test]
    fn lower_module_rejects_empty_generic_arguments_in_signatures() {
        for raw in ["Option<>", "Result<, U64>"] {
            let mut function = function("bad_type");
            function.return_type = type_ref(raw);

            let mut module = Module::from_source(format!("fn bad_type() -> {raw};"));
            module.items = vec![Item::Function(function)];

            let lowered = lower_module(&module);

            assert!(lowered.module.callables.is_empty());
            assert!(
                lowered
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature),
                "{raw} should reject with unsupported_feature"
            );
        }
    }

    #[test]
    fn proc_result_lowering_requires_one_state_type_argument() {
        assert_eq!(
            super::lower_type_name("ProcResult<WorkerState>")
                .expect("valid process result should lower"),
            Type::ProcResult(Box::new(Type::Named("WorkerState".to_string())))
        );

        for raw in ["ProcResult<>", "ProcResult<WorkerState, OtherState>"] {
            let diagnostic =
                super::lower_type_name(raw).expect_err("malformed ProcResult should fail");

            assert_eq!(diagnostic.code, DiagnosticCode::UnsupportedFeature);
        }
    }

    #[test]
    fn tuple_lowering_rejects_out_of_subset_arities() {
        for raw in ["Tuple<U64>", "Tuple<U64, U64, U64, U64>"] {
            let diagnostic =
                super::lower_type_name(raw).expect_err("out-of-subset tuple arity should fail");

            assert_eq!(diagnostic.code, DiagnosticCode::UnsupportedFeature);
        }
    }

    #[test]
    fn lower_type_rejects_unknown_generic_type_applications() {
        let diagnostic = super::lower_type_name("UnknownGeneric<Worker>")
            .expect_err("unknown generic type application should fail during lowering");

        assert_eq!(diagnostic.code, DiagnosticCode::UnsupportedClaimSurface);
        assert!(
            diagnostic
                .message
                .contains("prototype-0 admitted generic type surface")
        );
    }

    #[test]
    fn lower_type_validates_string_wrapper_arguments() {
        assert_eq!(
            super::lower_type_name("LocalPid<Worker>").expect("valid local pid should lower"),
            Type::LocalPid("Worker".to_string())
        );
        assert_eq!(
            super::lower_type_name("Cap<Spawn<Worker>>").expect("valid capability should lower"),
            Type::Capability("Spawn<Worker>".to_string())
        );

        for raw in [
            "LocalPid<>",
            "LocalPid<Worker>>",
            "LocalPid<Option<Worker>>",
            "LocalPid<1Worker>",
            "Cap<>",
            "Cap<1Spawn<Worker>>",
            "Cap<Spawn<Worker>>>",
            "Cap<Spawn<Worker>, NodeSpawn<Foo>>",
            "Cap<Spawn<>>",
            "Cap<Spawn<Option<Worker>>>",
            "Cap<Spawn<Worker, Supervisor>>",
            "Cap<Spawn<Worker Foo>>",
        ] {
            let diagnostic =
                super::lower_type_name(raw).expect_err("malformed string wrapper should fail");
            assert_eq!(diagnostic.code, DiagnosticCode::UnsupportedClaimSurface);
        }
    }
}
