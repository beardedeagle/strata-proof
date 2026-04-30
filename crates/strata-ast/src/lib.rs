#![forbid(unsafe_code)]

use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identifier(pub Arc<str>);

impl From<&str> for Identifier {
    fn from(value: &str) -> Self {
        Self(Arc::<str>::from(value))
    }
}

impl From<String> for Identifier {
    fn from(value: String) -> Self {
        Self(Arc::<str>::from(value))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: Option<Identifier>,
    pub items: Vec<Item>,
    pub source: Arc<str>,
}

impl Module {
    pub fn from_source(source: impl Into<Arc<str>>) -> Self {
        Self {
            name: None,
            items: Vec::new(),
            source: source.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Import(ImportDecl),
    Record(RecordDecl),
    Enum(EnumDecl),
    Function(FunctionDecl),
    Process(Box<ProcessDecl>),
    Remote(RemoteDecl),
    Protocol(ProtocolDecl),
    Port(PortDecl),
    Component(ComponentDecl),
    Supervisor(SupervisorDecl),
    Upgrade(UpgradeDecl),
    Federation(FederationDecl),
    CtProfile(CtProfileDecl),
    RevocationPropagation(RevocationPropagationDecl),
    Security(SecurityDecl),
    Unsupported(UnsupportedItem),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportDecl {
    pub path: Identifier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordDecl {
    pub name: Identifier,
    pub fields: Vec<RecordFieldDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFieldDecl {
    pub name: Identifier,
    pub ty: TypeRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDecl {
    pub name: Identifier,
    pub variants: Vec<EnumVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumVariant {
    pub name: Identifier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: Identifier,
    pub ty: TypeRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDecl {
    pub name: Identifier,
    pub parameters: Vec<Parameter>,
    pub return_type: TypeRef,
    pub exact_effects: Vec<EffectSpec>,
    pub may_behaviors: Vec<MayBehaviorSpec>,
    pub determinism: Option<DeterminismSpec>,
    pub direct_recursion: bool,
    pub mutual_recursion: bool,
    pub constant_time_checked: bool,
    pub ifc_entry_pc: Option<SecurityLabelRef>,
    pub body: Option<String>,
    pub body_ast: Option<Vec<Statement>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessDecl {
    pub name: Identifier,
    pub state_type: TypeRef,
    pub message_type: TypeRef,
    pub mailbox_capacity: u32,
    pub init: FunctionDecl,
    pub step: FunctionDecl,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteDecl {
    pub name: Identifier,
    pub remote_type: TypeRef,
    pub required_authority: Option<TypeRef>,
    pub artifact_identity: Option<TypeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolDecl {
    pub name: Identifier,
    pub required_authority: Option<TypeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortDecl {
    pub name: Identifier,
    pub protocol: Identifier,
    pub required_authority: Option<TypeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentDecl {
    pub name: Identifier,
    pub export: Identifier,
    pub required_authority: Option<TypeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorDecl {
    pub name: Identifier,
    pub root_process: Identifier,
    pub child_process: Identifier,
    pub child_node: u32,
    pub strategy: Identifier,
    pub partition_visible: bool,
    pub reconciliation_required: bool,
    pub cross_cluster: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeDecl {
    pub process: Identifier,
    pub from_version: u32,
    pub to_version: u32,
    pub profile: Option<Identifier>,
    pub admitted_states: Vec<Identifier>,
    pub exact_effects: Vec<EffectSpec>,
    pub may_behaviors: Vec<MayBehaviorSpec>,
    pub determinism: Option<DeterminismSpec>,
    pub repository_admitted: bool,
    pub archive_compatible: bool,
    pub authority_preserved_or_narrowed: bool,
    pub protocol_boundary_admitted: bool,
    pub replays_accepted_messages: bool,
    pub body: String,
    pub arms: Vec<UpgradeArm>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeArm {
    pub source_state: Identifier,
    pub binding: Identifier,
    pub target_state: Identifier,
    pub field_mappings: Vec<UpgradeFieldMapping>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeFieldMapping {
    pub target_field: Identifier,
    pub source_binding: Identifier,
    pub source_field: Identifier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FederationDecl {
    pub from_cluster: Identifier,
    pub to_cluster: Identifier,
    pub profile: Option<Identifier>,
    pub required_authority: Option<TypeRef>,
    pub policy_admitted: bool,
    pub authority_preserved_or_attenuated: bool,
    pub ifc_flow_permitted: bool,
    pub revocation_visible: bool,
    pub protocol_negotiated: bool,
    pub transport_authenticated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtProfileDecl {
    pub profile: Identifier,
    pub backend: Identifier,
    pub evidence: Option<TypeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevocationPropagationDecl {
    pub capability_id: u64,
    pub mode: Identifier,
    pub observed_by: Vec<Identifier>,
    pub evidence_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityDecl {
    pub enables_ifc: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedItem {
    pub keyword: Identifier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRef {
    pub name: Identifier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityLabelRef {
    pub confidentiality: Identifier,
    pub integrity: Identifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectSpec {
    Mut,
    Alloc,
    Send,
    Spawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MayBehaviorSpec {
    Panic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeterminismSpec {
    Pure,
    Det,
    Nondet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Identifier(Identifier),
    BoolLiteral(bool),
    IntegerLiteral(u64),
    StringLiteral(String),
    Tuple(Vec<Expr>),
    RecordLiteral {
        name: Identifier,
        fields: Vec<RecordFieldExpr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    FieldAccess {
        base: Box<Expr>,
        field: Identifier,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    Call {
        callee: Identifier,
        arguments: Vec<Expr>,
    },
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
    },
    Return(Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFieldExpr {
    pub name: Identifier,
    pub value: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Let {
        name: Identifier,
        value: Expr,
    },
    Assign {
        target: Identifier,
        value: Expr,
    },
    Expr(Expr),
    Block(Vec<Statement>),
    Return(Expr),
    If {
        condition: Expr,
        then_body: Vec<Statement>,
        else_body: Vec<Statement>,
    },
    Match {
        scrutinee: Expr,
        arms: Vec<StatementMatchArm>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementMatchArm {
    pub pattern: Pattern,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Expr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pattern {
    Wildcard,
    Identifier(Identifier),
    EnumVariant(Identifier),
}
