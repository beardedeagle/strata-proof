#![forbid(unsafe_code)]

use strata_ast::{
    BinaryOp, ComponentDecl, CtProfileDecl, DeterminismSpec, EffectSpec, EnumDecl, EnumVariant,
    Expr, FederationDecl, FunctionDecl, Identifier, ImportDecl, Item, MayBehaviorSpec, Module,
    Parameter, Pattern, PortDecl, ProcessDecl, ProtocolDecl, RecordDecl, RecordFieldDecl,
    RecordFieldExpr, RemoteDecl, RevocationPropagationDecl, SecurityDecl, SecurityLabelRef,
    Statement, StatementMatchArm, SupervisorDecl, TypeRef, UnsupportedItem, UpgradeArm,
    UpgradeDecl, UpgradeFieldMapping,
};
use strata_diagnostics::{Diagnostic, DiagnosticCode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseResult {
    pub module: Module,
    pub diagnostics: Vec<Diagnostic>,
}

const UNSUPPORTED_TOP_LEVEL_KEYWORDS: &[&str] = &["capability", "extern"];
const UNSUPPORTED_MARKERS: &[UnsupportedMarker] = &[
    UnsupportedMarker::substring(
        "@constant_time(trusted)",
        DiagnosticCode::UnsupportedClaimSurface,
    ),
    UnsupportedMarker::substring("trust [", DiagnosticCode::UnsupportedClaimSurface),
    UnsupportedMarker::token("spawn_remote", DiagnosticCode::UnsupportedFeature),
    UnsupportedMarker::token("send_remote", DiagnosticCode::UnsupportedFeature),
    UnsupportedMarker::token("while", DiagnosticCode::UnsupportedFeature),
    UnsupportedMarker::token("for", DiagnosticCode::UnsupportedFeature),
    UnsupportedMarker::token("unbounded", DiagnosticCode::UnsupportedFeature),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UnsupportedMarker {
    text: &'static str,
    code: DiagnosticCode,
    match_kind: MarkerMatchKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarkerMatchKind {
    Substring,
    Token,
}

impl UnsupportedMarker {
    const fn substring(text: &'static str, code: DiagnosticCode) -> Self {
        Self {
            text,
            code,
            match_kind: MarkerMatchKind::Substring,
        }
    }

    const fn token(text: &'static str, code: DiagnosticCode) -> Self {
        Self {
            text,
            code,
            match_kind: MarkerMatchKind::Token,
        }
    }

    fn matches(self, source: &str) -> bool {
        match self.match_kind {
            MarkerMatchKind::Substring => source.contains(self.text),
            MarkerMatchKind::Token => contains_identifier_token(source, self.text),
        }
    }
}

pub fn parse_prototype_0(source: &str) -> ParseResult {
    parse_prototype_2(source)
}

pub fn parse_prototype_2(source: &str) -> ParseResult {
    let mut module = Module::from_source(source);
    let mut diagnostics = Vec::new();
    let chunks = chunk_top_level(source, &mut diagnostics);

    for (chunk, line_number) in chunks {
        let trimmed = chunk.trim();
        if trimmed.is_empty() {
            continue;
        }

        let marker_source = mask_non_code_regions(trimmed);
        for marker in UNSUPPORTED_MARKERS {
            if marker.matches(&marker_source) {
                diagnostics.push(
                    Diagnostic::error(
                        marker.code,
                        format!(
                            "`{}` is outside the prototype-0 admitted source surface",
                            marker.text
                        ),
                    )
                    .with_span(line_number, 1),
                );
            }
        }

        if let Some(rest) = trimmed.strip_prefix("module ") {
            match parse_name_statement(rest, "module") {
                Ok(name) => {
                    module.name = Some(Identifier::from(name));
                }
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed == "security ifc;" {
            module
                .items
                .push(Item::Security(SecurityDecl { enables_ifc: true }));
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("import ") {
            match parse_name_statement(rest, "import") {
                Ok(path) => module.items.push(Item::Import(ImportDecl {
                    path: Identifier::from(path),
                })),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("record ") {
            match parse_record_decl(rest) {
                Ok(record) => module.items.push(Item::Record(record)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("enum ") {
            match parse_enum_decl(trimmed) {
                Ok(enum_decl) => module.items.push(Item::Enum(enum_decl)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("fn ") {
            match parse_function_decl(trimmed) {
                Ok(function) => module.items.push(Item::Function(function)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("proc ") {
            match parse_process_decl(trimmed) {
                Ok(process) => module.items.push(Item::Process(Box::new(process))),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("remote ") {
            match parse_remote_decl(trimmed) {
                Ok(remote) => module.items.push(Item::Remote(remote)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("protocol ") {
            match parse_protocol_decl(trimmed) {
                Ok(protocol) => module.items.push(Item::Protocol(protocol)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("port ") {
            match parse_port_decl(trimmed) {
                Ok(port) => module.items.push(Item::Port(port)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("component ") {
            match parse_component_decl(trimmed) {
                Ok(component) => module.items.push(Item::Component(component)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("supervisor ") {
            match parse_supervisor_decl(trimmed) {
                Ok(supervisor) => module.items.push(Item::Supervisor(supervisor)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("upgrade ") {
            match parse_upgrade_decl(trimmed) {
                Ok(upgrade) => module.items.push(Item::Upgrade(upgrade)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("federation ") {
            match parse_federation_decl(trimmed) {
                Ok(federation) => module.items.push(Item::Federation(federation)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("ct profile ") {
            match parse_ct_profile_decl(trimmed) {
                Ok(profile) => module.items.push(Item::CtProfile(profile)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if trimmed.starts_with("revocation propagation ") {
            match parse_revocation_propagation_decl(trimmed) {
                Ok(propagation) => module.items.push(Item::RevocationPropagation(propagation)),
                Err(message) => diagnostics.push(
                    Diagnostic::error(DiagnosticCode::UnsupportedFeature, message)
                        .with_span(line_number, 1),
                ),
            }
            continue;
        }

        if let Some(keyword) = trimmed.split_whitespace().next() {
            if UNSUPPORTED_TOP_LEVEL_KEYWORDS.contains(&keyword) {
                diagnostics.push(
                    Diagnostic::error(
                        DiagnosticCode::UnsupportedFeature,
                        format!(
                            "`{keyword}` is outside the prototype-0 admitted top-level surface"
                        ),
                    )
                    .with_span(line_number, 1),
                );
                module.items.push(Item::Unsupported(UnsupportedItem {
                    keyword: Identifier::from(keyword),
                }));
                continue;
            }
        }

        diagnostics.push(
            Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                format!("malformed or unsupported top-level syntax: `{trimmed}`"),
            )
            .with_span(line_number, 1),
        );
    }

    ParseResult {
        module,
        diagnostics,
    }
}

pub fn format_prototype_2(module: &Module) -> String {
    let mut lines = Vec::new();

    if let Some(name) = &module.name {
        lines.push(format!("module {};", name.0));
    }

    let mut first_after_module = module.name.is_none();
    for item in &module.items {
        if !first_after_module {
            lines.push(String::new());
        }
        first_after_module = false;

        match item {
            Item::Security(security) => {
                if security.enables_ifc {
                    lines.push("security ifc;".to_string());
                }
            }
            Item::Import(import) => lines.push(format!("import {};", import.path.0)),
            Item::Record(record) => lines.push(format_record_decl(record)),
            Item::Enum(enum_decl) => {
                let variants = enum_decl
                    .variants
                    .iter()
                    .map(|variant| variant.name.0.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                lines.push(format!("enum {} {{ {} }};", enum_decl.name.0, variants));
            }
            Item::Function(function) => lines.push(format_function_decl(function)),
            Item::Process(process) => lines.extend(format_process_decl(process)),
            Item::Remote(remote) => lines.push(format_remote_decl(remote)),
            Item::Protocol(protocol) => lines.push(format_protocol_decl(protocol)),
            Item::Port(port) => lines.push(format_port_decl(port)),
            Item::Component(component) => lines.push(format_component_decl(component)),
            Item::Supervisor(supervisor) => lines.push(format_supervisor_decl(supervisor)),
            Item::Upgrade(upgrade) => lines.extend(format_upgrade_decl(upgrade)),
            Item::Federation(federation) => lines.push(format_federation_decl(federation)),
            Item::CtProfile(profile) => lines.push(format_ct_profile_decl(profile)),
            Item::RevocationPropagation(propagation) => {
                lines.push(format_revocation_propagation_decl(propagation));
            }
            Item::Unsupported(unsupported) => lines.push(format!("{};", unsupported.keyword.0)),
        }
    }

    lines.join("\n")
}

fn format_remote_decl(remote: &RemoteDecl) -> String {
    let mut formatted = format!("remote {}: {}", remote.name.0, remote.remote_type.name.0);
    if let Some(authority) = &remote.required_authority {
        formatted.push_str(&format!(" requires {}", authority.name.0));
    }
    if let Some(artifact) = &remote.artifact_identity {
        formatted.push_str(&format!(" artifact {}", artifact.name.0));
    }
    formatted.push(';');
    formatted
}

fn format_protocol_decl(protocol: &ProtocolDecl) -> String {
    let mut formatted = format!("protocol {}", protocol.name.0);
    if let Some(authority) = &protocol.required_authority {
        formatted.push_str(&format!(" requires {}", authority.name.0));
    }
    formatted.push(';');
    formatted
}

fn format_port_decl(port: &PortDecl) -> String {
    let mut formatted = format!("port {} protocol {}", port.name.0, port.protocol.0);
    if let Some(authority) = &port.required_authority {
        formatted.push_str(&format!(" requires {}", authority.name.0));
    }
    formatted.push(';');
    formatted
}

fn format_component_decl(component: &ComponentDecl) -> String {
    let mut formatted = format!(
        "component {} exports {}",
        component.name.0, component.export.0
    );
    if let Some(authority) = &component.required_authority {
        formatted.push_str(&format!(" requires {}", authority.name.0));
    }
    formatted.push(';');
    formatted
}

fn format_supervisor_decl(supervisor: &SupervisorDecl) -> String {
    let mut formatted = format!(
        "supervisor {} root {} child {} on node {} strategy {}",
        supervisor.name.0,
        supervisor.root_process.0,
        supervisor.child_process.0,
        supervisor.child_node,
        supervisor.strategy.0
    );
    if supervisor.partition_visible {
        formatted.push_str(" partition visible");
    }
    if supervisor.reconciliation_required {
        formatted.push_str(" reconciliation required");
    }
    if supervisor.cross_cluster {
        formatted.push_str(" cross-cluster");
    }
    formatted.push(';');
    formatted
}

fn format_upgrade_decl(upgrade: &UpgradeDecl) -> Vec<String> {
    let states = upgrade
        .admitted_states
        .iter()
        .map(|state| state.0.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let effects = upgrade
        .exact_effects
        .iter()
        .map(effect_name)
        .collect::<Vec<_>>()
        .join(", ");
    let behaviors = upgrade
        .may_behaviors
        .iter()
        .map(may_behavior_name)
        .collect::<Vec<_>>()
        .join(", ");
    let mut header = format!(
        "upgrade {} from v{} to v{}",
        upgrade.process.0, upgrade.from_version, upgrade.to_version
    );
    if let Some(profile) = &upgrade.profile {
        header.push_str(&format!(" profile {}", profile.0));
    }
    header.push_str(&format!(
        " requires state in {{{states}}} ! [{effects}] ~ [{behaviors}]"
    ));
    if let Some(determinism) = upgrade.determinism {
        header.push_str(&format!(" {}", determinism_name(determinism)));
    }
    if upgrade.repository_admitted {
        header.push_str(" repository admitted");
    }
    if upgrade.archive_compatible {
        header.push_str(" archive compatible");
    }
    if upgrade.authority_preserved_or_narrowed {
        header.push_str(" authority narrowed");
    }
    if upgrade.protocol_boundary_admitted {
        header.push_str(" protocol admitted");
    }
    if upgrade.replays_accepted_messages {
        header.push_str(" replay accepted-messages");
    }
    let body = if upgrade.arms.is_empty() {
        upgrade.body.trim().to_string()
    } else {
        upgrade
            .arms
            .iter()
            .map(format_upgrade_arm)
            .collect::<Vec<_>>()
            .join("\n")
    };
    vec![format!("{header} {{"), body, "}".to_string()]
}

fn format_upgrade_arm(arm: &UpgradeArm) -> String {
    let mappings = arm
        .field_mappings
        .iter()
        .map(|mapping| {
            format!(
                "{}: {}.{}",
                mapping.target_field.0, mapping.source_binding.0, mapping.source_field.0
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "    {}({}) => {} {{ {} }}",
        arm.source_state.0, arm.binding.0, arm.target_state.0, mappings
    )
}

fn format_federation_decl(federation: &FederationDecl) -> String {
    let mut formatted = format!(
        "federation {} -> {}",
        federation.from_cluster.0, federation.to_cluster.0
    );
    if let Some(profile) = &federation.profile {
        formatted.push_str(&format!(" profile {}", profile.0));
    }
    if let Some(authority) = &federation.required_authority {
        formatted.push_str(&format!(" requires {}", authority.name.0));
    }
    if federation.policy_admitted {
        formatted.push_str(" policy admitted");
    }
    if federation.authority_preserved_or_attenuated {
        formatted.push_str(" authority attenuated");
    }
    if federation.ifc_flow_permitted {
        formatted.push_str(" ifc permitted");
    }
    if federation.revocation_visible {
        formatted.push_str(" revocation visible");
    }
    if federation.protocol_negotiated {
        formatted.push_str(" protocol negotiated");
    }
    if federation.transport_authenticated {
        formatted.push_str(" transport authenticated");
    }
    formatted.push(';');
    formatted
}

fn format_ct_profile_decl(profile: &CtProfileDecl) -> String {
    let mut formatted = format!(
        "ct profile {} backend {}",
        profile.profile.0, profile.backend.0
    );
    if let Some(evidence) = &profile.evidence {
        formatted.push_str(&format!(" evidence {}", evidence.name.0));
    }
    formatted.push(';');
    formatted
}

fn format_revocation_propagation_decl(propagation: &RevocationPropagationDecl) -> String {
    let observers = propagation
        .observed_by
        .iter()
        .map(|observer| observer.0.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    if propagation.evidence_present {
        format!(
            "revocation propagation capability {} mode {} observed by {{{observers}}};",
            propagation.capability_id, propagation.mode.0
        )
    } else {
        format!(
            "revocation propagation capability {} mode {} without evidence;",
            propagation.capability_id, propagation.mode.0
        )
    }
}

fn format_record_decl(record: &RecordDecl) -> String {
    if record.fields.is_empty() {
        return format!("record {};", record.name.0);
    }
    let fields = record
        .fields
        .iter()
        .map(|field| format!("{}: {}", field.name.0, field.ty.name.0))
        .collect::<Vec<_>>()
        .join(", ");
    format!("record {} {{ {} }};", record.name.0, fields)
}

fn format_process_decl(process: &ProcessDecl) -> Vec<String> {
    vec![
        format!(
            "proc {} mailbox bounded({}) {{",
            process.name.0, process.mailbox_capacity
        ),
        format!("    type State = {};", process.state_type.name.0),
        format!("    type Msg = {};", process.message_type.name.0),
        String::new(),
        format!("    {}", format_function_decl(&process.init)),
        format!("    {}", format_function_decl(&process.step)),
        "}".to_string(),
    ]
}

fn format_function_decl(function: &FunctionDecl) -> String {
    let params = function
        .parameters
        .iter()
        .map(|parameter| format!("{}: {}", parameter.name.0, parameter.ty.name.0))
        .collect::<Vec<_>>()
        .join(", ");
    let effects = function
        .exact_effects
        .iter()
        .map(effect_name)
        .collect::<Vec<_>>()
        .join(", ");
    let behaviors = function
        .may_behaviors
        .iter()
        .map(may_behavior_name)
        .collect::<Vec<_>>()
        .join(", ");

    let mut formatted = format!(
        "fn {}({}) -> {} ! [{}] ~ [{}]",
        function.name.0, params, function.return_type.name.0, effects, behaviors
    );

    if let Some(determinism) = function.determinism {
        formatted.push(' ');
        formatted.push_str(determinism_name(determinism));
    }

    if function.constant_time_checked {
        formatted.push_str(" @constant_time(checked)");
    }

    if let Some(label) = &function.ifc_entry_pc {
        formatted.push_str(&format!(
            " ifc pc <= ({}, {})",
            label.confidentiality.0, label.integrity.0
        ));
    }

    if let Some(body) = &function.body {
        formatted.push_str(" { ");
        formatted.push_str(body.trim());
        formatted.push_str(" }");
    } else {
        formatted.push(';');
    }
    formatted
}

fn parse_record_decl(input: &str) -> Result<RecordDecl, String> {
    let input = input.trim();
    if input.contains('{') {
        return parse_record_decl_with_fields(input);
    }

    if let Some(name) = input.strip_suffix(';') {
        let name = name.trim();
        if !is_admitted_name(name) {
            return Err(format!("record declaration has invalid name `{name}`"));
        }
        return Ok(RecordDecl {
            name: Identifier::from(name),
            fields: Vec::new(),
        });
    }

    Err("record declaration must end with `;` or include fields".to_string())
}

fn parse_record_decl_with_fields(input: &str) -> Result<RecordDecl, String> {
    let open_brace = input
        .find('{')
        .ok_or_else(|| "record declaration must end with `;` or include fields".to_string())?;
    let close_brace = find_matching_brace(input, open_brace)?;
    if !input[close_brace + 1..].trim().eq(";") {
        return Err("record declaration with fields must end with `};`".to_string());
    }
    let name = input[..open_brace].trim();
    if !is_admitted_name(name) {
        return Err(format!("record declaration has invalid name `{name}`"));
    }
    let fields = input[open_brace + 1..close_brace].trim();
    let fields = if fields.is_empty() {
        Vec::new()
    } else {
        split_top_level(fields, ',')?
            .into_iter()
            .map(|field| {
                let (name, ty) = field
                    .split_once(':')
                    .ok_or_else(|| format!("record field `{field}` is missing `:`"))?;
                let name = name.trim();
                let ty = ty.trim();
                if !is_admitted_name(name) {
                    return Err(format!("record field has invalid name `{name}`"));
                }
                if ty.is_empty() {
                    return Err(format!("record field `{name}` is missing a type"));
                }
                Ok(RecordFieldDecl {
                    name: Identifier::from(name),
                    ty: TypeRef {
                        name: Identifier::from(ty),
                    },
                })
            })
            .collect::<Result<Vec<_>, _>>()?
    };

    Ok(RecordDecl {
        name: Identifier::from(name),
        fields,
    })
}

fn parse_process_decl(input: &str) -> Result<ProcessDecl, String> {
    let open_brace = input
        .find('{')
        .ok_or_else(|| "missing `{` in proc declaration".to_string())?;
    let close_brace = input
        .rfind('}')
        .ok_or_else(|| "missing `}` in proc declaration".to_string())?;
    let header = input[..open_brace].trim();
    let body = input[open_brace + 1..close_brace].trim();

    let header = header
        .strip_prefix("proc ")
        .ok_or_else(|| "missing `proc` keyword".to_string())?;
    let mailbox_marker = " mailbox bounded(";
    let mailbox_index = header
        .find(mailbox_marker)
        .ok_or_else(|| "missing `mailbox bounded(...)` in proc declaration".to_string())?;
    let name = header[..mailbox_index].trim();
    let mailbox_tail = &header[mailbox_index + mailbox_marker.len()..];
    let mailbox_capacity = mailbox_tail
        .strip_suffix(')')
        .ok_or_else(|| "missing closing `)` in mailbox declaration".to_string())?
        .parse::<u32>()
        .map_err(|_| "mailbox capacity must be a valid u32".to_string())?;

    let mut state_type = None;
    let mut message_type = None;
    let mut init = None;
    let mut step = None;

    for statement in split_statements(body)? {
        let trimmed = statement.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("type State = ") {
            state_type = Some(TypeRef {
                name: Identifier::from(trim_statement_name(rest)?),
            });
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("type Msg = ") {
            message_type = Some(TypeRef {
                name: Identifier::from(trim_statement_name(rest)?),
            });
            continue;
        }

        if trimmed.starts_with("fn ") {
            let function = parse_function_decl(trimmed)?;
            match function.name.0.as_ref() {
                "init" => init = Some(function),
                "step" => step = Some(function),
                other => {
                    return Err(format!(
                        "only `init` and `step` callables are admitted inside proc blocks, found `{other}`"
                    ));
                }
            }
            continue;
        }

        return Err(format!(
            "unsupported statement inside proc block: `{trimmed}`"
        ));
    }

    Ok(ProcessDecl {
        name: Identifier::from(name),
        state_type: state_type
            .ok_or_else(|| "missing `type State = ...;` in proc block".to_string())?,
        message_type: message_type
            .ok_or_else(|| "missing `type Msg = ...;` in proc block".to_string())?,
        mailbox_capacity,
        init: init.ok_or_else(|| "missing `fn init(...) ...;` in proc block".to_string())?,
        step: step.ok_or_else(|| "missing `fn step(...) ...;` in proc block".to_string())?,
    })
}

fn parse_remote_decl(input: &str) -> Result<RemoteDecl, String> {
    let body = input
        .strip_prefix("remote ")
        .ok_or_else(|| "missing `remote` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "remote declaration must end with `;`".to_string())?
        .trim();
    let (name, rest) = body
        .split_once(':')
        .ok_or_else(|| "remote declaration must use `remote name: RemotePid<T>`".to_string())?;
    let name = name.trim();
    if !is_admitted_name(name) {
        return Err(format!("remote declaration has invalid name `{name}`"));
    }

    let (type_part, tail) = split_decl_type_and_tail(rest.trim());
    if type_part.is_empty() {
        return Err("remote declaration is missing a remote type".to_string());
    }
    let (required_authority, tail) = parse_optional_requires(tail)?;
    let artifact_identity = parse_optional_artifact(tail)?;

    Ok(RemoteDecl {
        name: Identifier::from(name),
        remote_type: TypeRef {
            name: Identifier::from(type_part),
        },
        required_authority,
        artifact_identity,
    })
}

fn parse_protocol_decl(input: &str) -> Result<ProtocolDecl, String> {
    let body = input
        .strip_prefix("protocol ")
        .ok_or_else(|| "missing `protocol` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "protocol declaration must end with `;`".to_string())?
        .trim();
    let (name, tail) = split_name_and_tail(body)?;
    let (required_authority, tail) = parse_optional_requires(tail)?;
    if !tail.trim().is_empty() {
        return Err(format!("unexpected protocol declaration tail `{tail}`"));
    }

    Ok(ProtocolDecl {
        name: Identifier::from(name),
        required_authority,
    })
}

fn parse_port_decl(input: &str) -> Result<PortDecl, String> {
    let body = input
        .strip_prefix("port ")
        .ok_or_else(|| "missing `port` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "port declaration must end with `;`".to_string())?
        .trim();
    let (name, tail) = split_name_and_tail(body)?;
    let tail = tail
        .trim()
        .strip_prefix("protocol ")
        .ok_or_else(|| "port declaration must name `protocol <ProtocolName>`".to_string())?
        .trim();
    let (protocol, tail) = split_name_and_tail(tail)?;
    let (required_authority, tail) = parse_optional_requires(tail)?;
    if !tail.trim().is_empty() {
        return Err(format!("unexpected port declaration tail `{tail}`"));
    }

    Ok(PortDecl {
        name: Identifier::from(name),
        protocol: Identifier::from(protocol),
        required_authority,
    })
}

fn parse_component_decl(input: &str) -> Result<ComponentDecl, String> {
    let body = input
        .strip_prefix("component ")
        .ok_or_else(|| "missing `component` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "component declaration must end with `;`".to_string())?
        .trim();
    let (name, tail) = split_name_and_tail(body)?;
    let tail = tail
        .trim()
        .strip_prefix("exports ")
        .ok_or_else(|| "component declaration must name `exports <PortName>`".to_string())?
        .trim();
    let (export, tail) = split_name_and_tail(tail)?;
    let (required_authority, tail) = parse_optional_requires(tail)?;
    if !tail.trim().is_empty() {
        return Err(format!("unexpected component declaration tail `{tail}`"));
    }

    Ok(ComponentDecl {
        name: Identifier::from(name),
        export: Identifier::from(export),
        required_authority,
    })
}

fn parse_supervisor_decl(input: &str) -> Result<SupervisorDecl, String> {
    let mut tail = input
        .strip_prefix("supervisor ")
        .ok_or_else(|| "missing `supervisor` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "supervisor declaration must end with `;`".to_string())?
        .trim();

    let (name, rest) = split_name_and_tail(tail)?;
    tail = rest
        .strip_prefix("root ")
        .ok_or_else(|| "supervisor declaration must name a root process".to_string())?;
    let (root_process, rest) = split_name_and_tail(tail)?;
    tail = rest
        .strip_prefix("child ")
        .ok_or_else(|| "supervisor declaration must name a child process".to_string())?;
    let (child_process, rest) = split_name_and_tail(tail)?;
    tail = rest
        .strip_prefix("on node ")
        .ok_or_else(|| "supervisor declaration must name a child node".to_string())?;
    let (child_node, rest) = split_token_and_tail(tail)?;
    let child_node = child_node
        .parse::<u32>()
        .map_err(|_| format!("supervisor child node `{child_node}` is not a valid u32"))?;
    tail = rest
        .strip_prefix("strategy ")
        .ok_or_else(|| "supervisor declaration must name a restart strategy".to_string())?;
    let (strategy, rest) = split_token_and_tail(tail)?;
    tail = rest;

    Ok(SupervisorDecl {
        name: Identifier::from(name),
        root_process: Identifier::from(root_process),
        child_process: Identifier::from(child_process),
        child_node,
        strategy: Identifier::from(strategy),
        partition_visible: contains_word_sequence(tail, "partition visible"),
        reconciliation_required: contains_word_sequence(tail, "reconciliation required"),
        cross_cluster: contains_word_sequence(tail, "cross-cluster"),
    })
}

fn parse_upgrade_decl(input: &str) -> Result<UpgradeDecl, String> {
    let body_open = find_last_top_level_open(input, '{')
        .ok_or_else(|| "upgrade declaration must include a migration body".to_string())?;
    let body_close = find_matching_brace(input, body_open)?;
    if !input[body_close + 1..].trim().is_empty() {
        return Err("upgrade declaration has trailing text after migration body".to_string());
    }

    let header = input[..body_open]
        .trim()
        .strip_prefix("upgrade ")
        .ok_or_else(|| "missing `upgrade` keyword".to_string())?;
    let body = input[body_open + 1..body_close].trim().to_string();
    let arms = parse_upgrade_arms(&body)?;

    let (process, tail) = split_name_and_tail(header)?;
    let tail = tail
        .strip_prefix("from ")
        .ok_or_else(|| "upgrade declaration must use `from vN`".to_string())?;
    let (from_version, tail) = split_token_and_tail(tail)?;
    let from_version = parse_version_token(from_version)?;
    let tail = tail
        .strip_prefix("to ")
        .ok_or_else(|| "upgrade declaration must use `to vN`".to_string())?;
    let (to_version, mut tail) = split_token_and_tail(tail)?;
    let to_version = parse_version_token(to_version)?;

    let profile = if let Some(rest) = tail.strip_prefix("profile ") {
        let (profile, rest) = split_token_and_tail(rest)?;
        tail = rest;
        Some(Identifier::from(profile))
    } else {
        None
    };

    tail = tail
        .strip_prefix("requires state in ")
        .ok_or_else(|| "upgrade declaration must name admitted source states".to_string())?;
    let state_close = find_matching_brace(tail, 0)?;
    let admitted_states = parse_braced_identifiers(&tail[..=state_close])?;
    tail = tail[state_close + 1..].trim_start();

    tail = tail
        .strip_prefix('!')
        .ok_or_else(|| "upgrade declaration must name exact migration effects".to_string())?
        .trim_start();
    let (effects, rest) = parse_bracketed_clause(tail, '[', ']')?;
    tail = rest.trim_start();

    tail = tail
        .strip_prefix('~')
        .ok_or_else(|| "upgrade declaration must name migration may-behaviors".to_string())?
        .trim_start();
    let (may_behaviors, rest) = parse_bracketed_clause(tail, '[', ']')?;
    tail = rest.trim_start();

    let (determinism, rest) = parse_optional_determinism(tail)?;
    tail = rest;

    Ok(UpgradeDecl {
        process: Identifier::from(process),
        from_version,
        to_version,
        profile,
        admitted_states,
        exact_effects: parse_effects(&effects)?,
        may_behaviors: parse_may_behaviors(&may_behaviors)?,
        determinism,
        repository_admitted: contains_word_sequence(tail, "repository admitted"),
        archive_compatible: contains_word_sequence(tail, "archive compatible"),
        authority_preserved_or_narrowed: contains_word_sequence(tail, "authority narrowed"),
        protocol_boundary_admitted: contains_word_sequence(tail, "protocol admitted"),
        replays_accepted_messages: contains_word_sequence(tail, "replay accepted-messages"),
        body,
        arms,
    })
}

fn parse_upgrade_arms(body: &str) -> Result<Vec<UpgradeArm>, String> {
    body.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(parse_upgrade_arm)
        .collect()
}

fn parse_upgrade_arm(line: &str) -> Result<UpgradeArm, String> {
    let (source_state, rest) = line
        .split_once('(')
        .ok_or_else(|| "upgrade migration arm must bind a source state".to_string())?;
    let (binding, rest) = rest
        .split_once(')')
        .ok_or_else(|| "upgrade migration arm must close its source binding".to_string())?;
    let rest = rest
        .trim_start()
        .strip_prefix("=>")
        .ok_or_else(|| "upgrade migration arm must use `=>`".to_string())?
        .trim_start();
    let record_open = rest
        .find('{')
        .ok_or_else(|| "upgrade migration arm must construct a target state".to_string())?;
    let target_state = rest[..record_open].trim();
    let record_close = rest
        .rfind('}')
        .ok_or_else(|| "upgrade migration arm must close its target state".to_string())?;
    if !rest[record_close + 1..].trim().is_empty() {
        return Err("upgrade migration arm has trailing text".to_string());
    }
    let fields = rest[record_open + 1..record_close].trim();

    if !is_admitted_name(source_state.trim())
        || !is_admitted_name(binding.trim())
        || !is_admitted_name(target_state)
    {
        return Err("upgrade migration arm contains an invalid identifier".to_string());
    }

    let field_mappings = if fields.is_empty() {
        Vec::new()
    } else {
        fields
            .split(',')
            .map(str::trim)
            .filter(|mapping| !mapping.is_empty())
            .map(|mapping| parse_upgrade_field_mapping(mapping, binding.trim()))
            .collect::<Result<Vec<_>, _>>()?
    };

    Ok(UpgradeArm {
        source_state: Identifier::from(source_state.trim()),
        binding: Identifier::from(binding.trim()),
        target_state: Identifier::from(target_state),
        field_mappings,
    })
}

fn parse_upgrade_field_mapping(
    mapping: &str,
    expected_binding: &str,
) -> Result<UpgradeFieldMapping, String> {
    let (target_field, source) = mapping
        .split_once(':')
        .ok_or_else(|| "upgrade migration field must use `target: source.field`".to_string())?;
    let (source_binding, source_field) = source.trim().split_once('.').ok_or_else(|| {
        "upgrade migration field must read from the bound source state".to_string()
    })?;
    let target_field = target_field.trim();
    let source_binding = source_binding.trim();
    let source_field = source_field.trim();

    if source_binding != expected_binding {
        return Err("upgrade migration field must read from the arm binding".to_string());
    }
    if !is_admitted_name(target_field)
        || !is_admitted_name(source_binding)
        || !is_admitted_name(source_field)
    {
        return Err("upgrade migration field contains an invalid identifier".to_string());
    }

    Ok(UpgradeFieldMapping {
        target_field: Identifier::from(target_field),
        source_binding: Identifier::from(source_binding),
        source_field: Identifier::from(source_field),
    })
}

fn parse_federation_decl(input: &str) -> Result<FederationDecl, String> {
    let mut body = input
        .strip_prefix("federation ")
        .ok_or_else(|| "missing `federation` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "federation declaration must end with `;`".to_string())?
        .trim();
    let (from_cluster, tail) = body
        .split_once(" -> ")
        .ok_or_else(|| "federation declaration must use `From -> To`".to_string())?;
    if !is_admitted_name(from_cluster.trim()) {
        return Err(format!("invalid source cluster name `{from_cluster}`"));
    }

    let (to_cluster, tail) = split_name_and_tail(tail)?;
    body = tail;
    let profile = if let Some(rest) = body.strip_prefix("profile ") {
        let (profile, rest) = split_token_and_tail(rest)?;
        body = rest;
        Some(Identifier::from(profile))
    } else {
        None
    };
    let (required_authority, tail) = parse_optional_requires(body)?;
    body = tail;

    Ok(FederationDecl {
        from_cluster: Identifier::from(from_cluster.trim()),
        to_cluster: Identifier::from(to_cluster),
        profile,
        required_authority,
        policy_admitted: contains_word_sequence(body, "policy admitted"),
        authority_preserved_or_attenuated: contains_word_sequence(body, "authority attenuated"),
        ifc_flow_permitted: contains_word_sequence(body, "ifc permitted"),
        revocation_visible: contains_word_sequence(body, "revocation visible"),
        protocol_negotiated: contains_word_sequence(body, "protocol negotiated"),
        transport_authenticated: contains_word_sequence(body, "transport authenticated"),
    })
}

fn parse_ct_profile_decl(input: &str) -> Result<CtProfileDecl, String> {
    let body = input
        .strip_prefix("ct profile ")
        .ok_or_else(|| "missing `ct profile` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "ct profile declaration must end with `;`".to_string())?
        .trim();
    let (profile, tail) = split_token_and_tail(body)?;
    let tail = tail
        .strip_prefix("backend ")
        .ok_or_else(|| "ct profile declaration must name a backend".to_string())?;
    let (backend, tail) = split_token_and_tail(tail)?;
    let evidence = if let Some(rest) = tail.strip_prefix("evidence ") {
        let (evidence, tail) = split_decl_type_and_tail(rest);
        if evidence.is_empty() || !tail.trim().is_empty() {
            return Err("ct profile evidence must be a single type".to_string());
        }
        Some(TypeRef {
            name: Identifier::from(evidence),
        })
    } else if tail.trim().is_empty() {
        None
    } else {
        return Err(format!("unexpected ct profile declaration tail `{tail}`"));
    };

    Ok(CtProfileDecl {
        profile: Identifier::from(profile),
        backend: Identifier::from(backend),
        evidence,
    })
}

fn parse_revocation_propagation_decl(input: &str) -> Result<RevocationPropagationDecl, String> {
    let body = input
        .strip_prefix("revocation propagation capability ")
        .ok_or_else(|| "missing `revocation propagation capability` keyword".to_string())?
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "revocation propagation declaration must end with `;`".to_string())?
        .trim();
    let (capability_id, tail) = split_token_and_tail(body)?;
    let capability_id = capability_id
        .parse::<u64>()
        .map_err(|_| "revocation capability id must be a valid u64".to_string())?;
    let tail = tail
        .strip_prefix("mode ")
        .ok_or_else(|| "revocation propagation declaration must name a mode".to_string())?;
    let (mode, tail) = split_token_and_tail(tail)?;
    let tail = tail.trim();

    if let Some(rest) = tail.strip_prefix("observed by ") {
        let observed_by = parse_braced_identifiers(rest.trim())?;
        return Ok(RevocationPropagationDecl {
            capability_id,
            mode: Identifier::from(mode),
            observed_by,
            evidence_present: true,
        });
    }

    if tail == "without evidence" {
        return Ok(RevocationPropagationDecl {
            capability_id,
            mode: Identifier::from(mode),
            observed_by: Vec::new(),
            evidence_present: false,
        });
    }

    Err(format!("unexpected revocation propagation tail `{tail}`"))
}

fn split_decl_type_and_tail(input: &str) -> (&str, &str) {
    let mut depth = 0usize;
    for (index, ch) in input.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            ' ' if depth == 0 => return (input[..index].trim(), input[index..].trim()),
            _ => {}
        }
    }
    (input.trim(), "")
}

fn split_name_and_tail(input: &str) -> Result<(&str, &str), String> {
    let trimmed = input.trim();
    let Some((name, tail)) = trimmed.split_once(char::is_whitespace) else {
        if is_admitted_name(trimmed) {
            return Ok((trimmed, ""));
        }
        return Err(format!("invalid declaration name `{trimmed}`"));
    };
    let name = name.trim();
    if !is_admitted_name(name) {
        return Err(format!("invalid declaration name `{name}`"));
    }
    Ok((name, tail.trim()))
}

fn split_token_and_tail(input: &str) -> Result<(&str, &str), String> {
    let trimmed = input.trim();
    let Some((token, tail)) = trimmed.split_once(char::is_whitespace) else {
        if trimmed.is_empty() {
            return Err("expected token, found empty input".to_string());
        }
        return Ok((trimmed, ""));
    };
    if token.trim().is_empty() {
        return Err("expected token, found empty input".to_string());
    }
    Ok((token.trim(), tail.trim()))
}

fn parse_version_token(input: &str) -> Result<u32, String> {
    let version = input
        .strip_prefix('v')
        .ok_or_else(|| format!("version `{input}` must use vN syntax"))?;
    version
        .parse::<u32>()
        .map_err(|_| format!("version `{input}` is not a valid u32 version"))
}

fn parse_braced_identifiers(input: &str) -> Result<Vec<Identifier>, String> {
    let input = input.trim();
    if !input.starts_with('{') {
        return Err("identifier list must start with `{`".to_string());
    }
    let close = find_matching_brace(input, 0)?;
    if !input[close + 1..].trim().is_empty() {
        return Err(format!(
            "unexpected text after identifier list `{}`",
            &input[close + 1..]
        ));
    }
    let inner = input[1..close].trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    split_top_level(inner, ',')?
        .into_iter()
        .map(|name| {
            if is_admitted_name(name) {
                Ok(Identifier::from(name))
            } else {
                Err(format!("invalid identifier `{name}` in list"))
            }
        })
        .collect()
}

fn parse_optional_determinism(input: &str) -> Result<(Option<DeterminismSpec>, &str), String> {
    let input = input.trim_start();
    for (prefix, determinism) in [
        ("@pure", DeterminismSpec::Pure),
        ("@det", DeterminismSpec::Det),
        ("@nondet", DeterminismSpec::Nondet),
    ] {
        if let Some(rest) = input.strip_prefix(prefix) {
            return Ok((Some(determinism), rest.trim_start()));
        }
    }
    Ok((None, input))
}

fn contains_word_sequence(input: &str, sequence: &str) -> bool {
    let normalized = input.split_whitespace().collect::<Vec<_>>().join(" ");
    normalized
        .split("  ")
        .any(|candidate| candidate.contains(sequence))
        || normalized.contains(sequence)
}

fn parse_optional_requires(input: &str) -> Result<(Option<TypeRef>, &str), String> {
    let input = input.trim();
    let Some(rest) = input.strip_prefix("requires ") else {
        return Ok((None, input));
    };
    let (authority, tail) = split_decl_type_and_tail(rest);
    if authority.is_empty() {
        return Err("requires clause must name an authority type".to_string());
    }
    Ok((
        Some(TypeRef {
            name: Identifier::from(authority),
        }),
        tail,
    ))
}

fn parse_optional_artifact(input: &str) -> Result<Option<TypeRef>, String> {
    let input = input.trim();
    let Some(rest) = input.strip_prefix("artifact ") else {
        if input.is_empty() {
            return Ok(None);
        }
        return Err(format!("unexpected remote declaration tail `{input}`"));
    };
    let (artifact, tail) = split_decl_type_and_tail(rest);
    if artifact.is_empty() {
        return Err("artifact clause must name an artifact identity type".to_string());
    }
    if !tail.trim().is_empty() {
        return Err(format!("unexpected remote declaration tail `{tail}`"));
    }
    Ok(Some(TypeRef {
        name: Identifier::from(artifact),
    }))
}

fn parse_enum_decl(input: &str) -> Result<EnumDecl, String> {
    let without_semicolon = input
        .strip_suffix(';')
        .ok_or_else(|| "enum declaration must end with `;`".to_string())?;
    let body_start = without_semicolon
        .find('{')
        .ok_or_else(|| "missing `{` in enum declaration".to_string())?;
    let body_end = without_semicolon
        .rfind('}')
        .ok_or_else(|| "missing `}` in enum declaration".to_string())?;
    let name = without_semicolon["enum ".len()..body_start].trim();
    let variants = without_semicolon[body_start + 1..body_end]
        .split(',')
        .map(str::trim)
        .filter(|variant| !variant.is_empty())
        .map(|variant| EnumVariant {
            name: Identifier::from(variant),
        })
        .collect::<Vec<_>>();

    if variants.is_empty() {
        return Err("enum declaration must declare at least one variant".to_string());
    }

    Ok(EnumDecl {
        name: Identifier::from(name),
        variants,
    })
}

fn parse_function_decl(input: &str) -> Result<FunctionDecl, String> {
    let (input, body, body_ast) = if let Some(body_start) = input.find('{') {
        let body_end = input
            .rfind('}')
            .ok_or_else(|| "function body is missing closing `}`".to_string())?;
        let body = input[body_start + 1..body_end].trim().to_string();
        let parsed_body = parse_body_statements(&body)?;
        (input[..body_start].trim(), Some(body), Some(parsed_body))
    } else {
        (
            input
                .strip_suffix(';')
                .ok_or_else(|| "function declaration must end with `;`".to_string())?
                .trim(),
            None,
            None,
        )
    };
    let function = input
        .strip_prefix("fn ")
        .ok_or_else(|| "function declaration must start with `fn`".to_string())?;

    let params_open = function
        .find('(')
        .ok_or_else(|| "missing `(` in function declaration".to_string())?;
    let params_close = find_matching_paren(function, params_open)?;
    let name = function[..params_open].trim();
    let params_source = &function[params_open + 1..params_close];
    let after_params = function[params_close + 1..].trim();

    let after_arrow = after_params
        .strip_prefix("->")
        .ok_or_else(|| "function declaration must contain `->`".to_string())?
        .trim();
    let effect_marker = after_arrow
        .find('!')
        .ok_or_else(|| "function declaration must contain an exact effect clause".to_string())?;
    let return_type = after_arrow[..effect_marker].trim();
    let after_effect_marker = &after_arrow[effect_marker + 1..];
    let (exact_effects, after_effects) = parse_bracketed_clause(after_effect_marker, '[', ']')?;
    let after_behaviors = after_effects
        .trim_start()
        .strip_prefix('~')
        .ok_or_else(|| "function declaration must contain a may-behavior clause".to_string())?;
    let (may_behaviors, remainder) = parse_bracketed_clause(after_behaviors, '[', ']')?;
    let remainder = remainder.trim();

    let modifiers = parse_function_modifiers(remainder)?;

    Ok(FunctionDecl {
        name: Identifier::from(name),
        parameters: parse_parameters(params_source)?,
        return_type: TypeRef {
            name: Identifier::from(return_type),
        },
        exact_effects: parse_effects(&exact_effects)?,
        may_behaviors: parse_may_behaviors(&may_behaviors)?,
        determinism: modifiers.determinism,
        direct_recursion: false,
        mutual_recursion: false,
        constant_time_checked: modifiers.constant_time_checked,
        ifc_entry_pc: modifiers.ifc_entry_pc,
        body,
        body_ast,
    })
}

fn parse_body_statements(body: &str) -> Result<Vec<Statement>, String> {
    let stripped = strip_comments(body);
    split_statements(&stripped)?
        .into_iter()
        .map(parse_body_statement)
        .collect()
}

fn parse_body_statement(input: &str) -> Result<Statement, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("empty body statement".to_string());
    }

    if trimmed.starts_with("if ") {
        return parse_if_statement(trimmed);
    }

    if trimmed.starts_with("match ") {
        return parse_match_statement(trimmed);
    }

    if trimmed.starts_with('{') {
        let close = find_matching_brace(trimmed, 0)?;
        if !trimmed[close + 1..].trim().is_empty() {
            return Err("unexpected tokens after block statement".to_string());
        }
        return Ok(Statement::Block(parse_body_statements(&trimmed[1..close])?));
    }

    let statement = trimmed.strip_suffix(';').map(str::trim).unwrap_or(trimmed);
    if let Some(rest) = statement.strip_prefix("let ") {
        let (name, value) = rest
            .split_once('=')
            .ok_or_else(|| format!("let statement `{statement}` is missing `=`"))?;
        let name = name.trim();
        if !is_admitted_name(name) {
            return Err(format!("unsupported let binding target `{name}`"));
        }
        return Ok(Statement::Let {
            name: Identifier::from(name),
            value: parse_expr(value)?,
        });
    }

    if let Some(rest) = statement.strip_prefix("return ") {
        return Ok(Statement::Return(parse_expr(rest)?));
    }

    if let Some((target, value)) = split_assignment(statement)? {
        let target = target.trim();
        if !is_admitted_name(target) {
            return Err(format!("unsupported assignment target `{target}`"));
        }
        return Ok(Statement::Assign {
            target: Identifier::from(target),
            value: parse_expr(value)?,
        });
    }

    Ok(Statement::Expr(parse_expr(statement)?))
}

fn parse_if_statement(input: &str) -> Result<Statement, String> {
    let open = input
        .find('{')
        .ok_or_else(|| "if statement is missing `{`".to_string())?;
    let condition = input["if ".len()..open].trim();
    if condition.is_empty() {
        return Err("if statement is missing a condition".to_string());
    }
    let close = find_matching_brace(input, open)?;
    let then_body = parse_body_statements(&input[open + 1..close])?;
    let rest = input[close + 1..].trim();
    let else_body = if rest.is_empty() {
        Vec::new()
    } else if let Some(rest) = rest.strip_prefix("else") {
        let rest = rest.trim_start();
        if !rest.starts_with('{') {
            return Err("else clause is missing `{`".to_string());
        }
        let else_close = find_matching_brace(rest, 0)?;
        if !rest[else_close + 1..].trim().is_empty() {
            return Err("unexpected tokens after else clause".to_string());
        }
        parse_body_statements(&rest[1..else_close])?
    } else {
        return Err(format!("unexpected tokens after if statement: `{rest}`"));
    };

    Ok(Statement::If {
        condition: parse_expr(condition)?,
        then_body,
        else_body,
    })
}

fn parse_match_statement(input: &str) -> Result<Statement, String> {
    let open = input
        .find('{')
        .ok_or_else(|| "match statement is missing `{`".to_string())?;
    let scrutinee = input["match ".len()..open].trim();
    if scrutinee.is_empty() {
        return Err("match statement is missing a scrutinee".to_string());
    }
    let close = find_matching_brace(input, open)?;
    if !input[close + 1..].trim().is_empty() {
        return Err("unexpected tokens after match statement".to_string());
    }

    let arms = split_top_level_with_braces(&input[open + 1..close], ',')?
        .into_iter()
        .filter(|arm| !arm.trim().is_empty())
        .map(parse_match_arm)
        .collect::<Result<Vec<_>, _>>()?;
    if arms.is_empty() {
        return Err("match statement must contain at least one arm".to_string());
    }

    Ok(Statement::Match {
        scrutinee: parse_expr(scrutinee)?,
        arms,
    })
}

fn parse_match_arm(input: &str) -> Result<StatementMatchArm, String> {
    let (pattern, body) = input
        .split_once("=>")
        .ok_or_else(|| format!("match arm `{}` is missing `=>`", input.trim()))?;
    let pattern = parse_pattern(pattern.trim())?;
    let body = body.trim();
    let body = if body.starts_with('{') {
        let close = find_matching_brace(body, 0)?;
        if !body[close + 1..].trim().is_empty() {
            return Err("unexpected tokens after match arm body".to_string());
        }
        parse_body_statements(&body[1..close])?
    } else {
        vec![parse_body_statement(body)?]
    };

    Ok(StatementMatchArm { pattern, body })
}

fn parse_pattern(input: &str) -> Result<Pattern, String> {
    if input == "_" {
        return Ok(Pattern::Wildcard);
    }
    if input.contains("::") {
        return Ok(Pattern::EnumVariant(Identifier::from(input)));
    }
    if is_admitted_name(input) {
        return Ok(Pattern::Identifier(Identifier::from(input)));
    }
    Err(format!("unsupported match pattern `{input}`"))
}

fn parse_expr(input: &str) -> Result<Expr, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("empty expression".to_string());
    }

    if input.starts_with('"') {
        let literal = parse_string_literal(input)?;
        return Ok(Expr::StringLiteral(literal));
    }
    if input == "true" {
        return Ok(Expr::BoolLiteral(true));
    }
    if input == "false" {
        return Ok(Expr::BoolLiteral(false));
    }
    if let Some(number) = parse_integer_literal(input)? {
        return Ok(Expr::IntegerLiteral(number));
    }
    if input.starts_with('(') && input.ends_with(')') {
        let close = find_matching_paren(input, 0)?;
        if close + 1 == input.len() {
            let inner = &input[1..close];
            let elements = split_top_level(inner, ',')?
                .into_iter()
                .map(parse_expr)
                .collect::<Result<Vec<_>, _>>()?;
            if elements.len() >= 2 {
                return Ok(Expr::Tuple(elements));
            }
        }
    }
    if let Some((name, fields)) = split_record_literal(input)? {
        let name = name.trim();
        if !is_admitted_path(name) {
            return Err(format!("unsupported record literal name `{name}`"));
        }
        return Ok(Expr::RecordLiteral {
            name: Identifier::from(name),
            fields: parse_record_fields(fields)?,
        });
    }
    if let Some((left, op, right)) = split_binary_expr(input)? {
        return Ok(Expr::Binary {
            op,
            left: Box::new(parse_expr(left)?),
            right: Box::new(parse_expr(right)?),
        });
    }
    if let Some((base, index)) = split_index_expr(input)? {
        return Ok(Expr::Index {
            base: Box::new(parse_expr(base)?),
            index: Box::new(parse_expr(index)?),
        });
    }
    if let Some((base, field)) = split_field_access(input)? {
        return Ok(Expr::FieldAccess {
            base: Box::new(parse_expr(base)?),
            field: Identifier::from(field.trim()),
        });
    }
    if let Some((callee, arguments)) = split_call_expr(input)? {
        if !is_admitted_path(callee) {
            return Err(format!("unsupported callee `{callee}`"));
        }
        let arguments = if arguments.trim().is_empty() {
            Vec::new()
        } else {
            split_top_level(arguments, ',')?
                .into_iter()
                .map(parse_expr)
                .collect::<Result<Vec<_>, _>>()?
        };
        return Ok(Expr::Call {
            callee: Identifier::from(callee.trim()),
            arguments,
        });
    }
    if is_admitted_path(input) {
        return Ok(Expr::Identifier(Identifier::from(input)));
    }

    Err(format!("unsupported expression `{input}`"))
}

fn parse_record_fields(input: &str) -> Result<Vec<RecordFieldExpr>, String> {
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }

    split_top_level_with_braces(input, ',')?
        .into_iter()
        .map(|field| {
            let colon = find_top_level_char(field, ':')
                .ok_or_else(|| format!("record field `{field}` is missing `:`"))?;
            let name = field[..colon].trim();
            if !is_admitted_name(name) {
                return Err(format!("unsupported record field name `{name}`"));
            }
            Ok(RecordFieldExpr {
                name: Identifier::from(name),
                value: parse_expr(&field[colon + 1..])?,
            })
        })
        .collect()
}

fn parse_string_literal(input: &str) -> Result<String, String> {
    if !input.ends_with('"') || input.len() < 2 {
        return Err("unterminated string literal".to_string());
    }
    let mut output = String::new();
    let mut chars = input[1..input.len() - 1].chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            let escaped = chars
                .next()
                .ok_or_else(|| "unterminated string escape".to_string())?;
            output.push(escaped);
        } else {
            output.push(ch);
        }
    }
    Ok(output)
}

fn parse_integer_literal(input: &str) -> Result<Option<u64>, String> {
    let Some(first) = input.chars().next() else {
        return Ok(None);
    };
    if !first.is_ascii_digit() {
        return Ok(None);
    }
    if !input
        .chars()
        .all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
    {
        return Ok(None);
    }

    let (digits, suffix) = if let Some((digits, suffix)) = input.split_once('_') {
        if suffix.is_empty() || suffix.contains('_') {
            return Err(format!("malformed integer literal `{input}`"));
        }
        (digits, Some(suffix))
    } else {
        (input, None)
    };

    if digits.is_empty() || !digits.chars().all(|ch| ch.is_ascii_digit()) {
        return Err(format!("malformed integer literal `{input}`"));
    }

    let value = digits
        .parse::<u64>()
        .map_err(|_| format!("integer literal `{input}` is out of range for U64"))?;

    match suffix {
        None | Some("u64") => Ok(Some(value)),
        Some("u32") if value <= u32::MAX as u64 => Ok(Some(value)),
        Some("u32") => Err(format!("integer literal `{input}` is out of range for U32")),
        Some("i32") if value <= i32::MAX as u64 => Ok(Some(value)),
        Some("i32") => Err(format!("integer literal `{input}` is out of range for I32")),
        Some(other) => Err(format!(
            "unsupported integer literal suffix `_{other}` in `{input}`"
        )),
    }
}

fn split_assignment(input: &str) -> Result<Option<(&str, &str)>, String> {
    let mut depth_paren = 0usize;
    let mut depth_angle = 0usize;
    let mut depth_brace = 0usize;
    for (index, ch) in input.char_indices() {
        match ch {
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '<' => depth_angle += 1,
            '>' => depth_angle = depth_angle.saturating_sub(1),
            '{' => depth_brace += 1,
            '}' => depth_brace = depth_brace.saturating_sub(1),
            '=' if depth_paren == 0 && depth_angle == 0 && depth_brace == 0 => {
                if input[index..].starts_with("=>") {
                    continue;
                }
                return Ok(Some((&input[..index], &input[index + 1..])));
            }
            _ => {}
        }
    }
    Ok(None)
}

fn split_binary_expr(input: &str) -> Result<Option<(&str, BinaryOp, &str)>, String> {
    let mut depth_paren = 0usize;
    let mut depth_angle = 0usize;
    let mut depth_brace = 0usize;
    let mut depth_bracket = 0usize;
    let mut in_string = false;
    let mut escaped_string_char = false;

    for (index, ch) in input.char_indices() {
        if in_string {
            if escaped_string_char {
                escaped_string_char = false;
            } else if ch == '\\' {
                escaped_string_char = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        match ch {
            '"' => in_string = true,
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '<' => depth_angle += 1,
            '>' => depth_angle = depth_angle.saturating_sub(1),
            '{' => depth_brace += 1,
            '}' => depth_brace = depth_brace.saturating_sub(1),
            '[' => depth_bracket += 1,
            ']' => depth_bracket = depth_bracket.saturating_sub(1),
            '+' | '-'
                if depth_paren == 0
                    && depth_angle == 0
                    && depth_brace == 0
                    && depth_bracket == 0 =>
            {
                let left = input[..index].trim();
                let right = input[index + ch.len_utf8()..].trim();
                if left.is_empty() || right.is_empty() {
                    return Err(format!("binary expression `{input}` is missing an operand"));
                }
                let op = if ch == '+' {
                    BinaryOp::Add
                } else {
                    BinaryOp::Sub
                };
                return Ok(Some((left, op, right)));
            }
            _ => {}
        }
    }

    Ok(None)
}

fn split_record_literal(input: &str) -> Result<Option<(&str, &str)>, String> {
    if !input.ends_with('}') {
        return Ok(None);
    }
    let Some(open) = find_top_level_char(input, '{') else {
        return Ok(None);
    };
    let close = find_matching_brace(input, open)?;
    if close + 1 != input.len() {
        return Ok(None);
    }
    Ok(Some((&input[..open], &input[open + 1..close])))
}

fn split_index_expr(input: &str) -> Result<Option<(&str, &str)>, String> {
    if !input.ends_with(']') {
        return Ok(None);
    }
    let Some(open) = find_top_level_char(input, '[') else {
        return Ok(None);
    };
    Ok(Some((&input[..open], &input[open + 1..input.len() - 1])))
}

fn split_field_access(input: &str) -> Result<Option<(&str, &str)>, String> {
    let Some(index) = find_top_level_char(input, '.') else {
        return Ok(None);
    };
    let field = input[index + 1..].trim();
    if !is_admitted_name(field) {
        return Err(format!("unsupported field name `{field}`"));
    }
    Ok(Some((&input[..index], field)))
}

fn split_call_expr(input: &str) -> Result<Option<(&str, &str)>, String> {
    if !input.ends_with(')') {
        return Ok(None);
    }
    let Some(open) = find_top_level_char(input, '(') else {
        return Ok(None);
    };
    let close = find_matching_paren(input, open)?;
    if close + 1 != input.len() {
        return Ok(None);
    }
    Ok(Some((&input[..open], &input[open + 1..close])))
}

#[derive(Debug, Default)]
struct FunctionModifiers {
    determinism: Option<DeterminismSpec>,
    constant_time_checked: bool,
    ifc_entry_pc: Option<SecurityLabelRef>,
}

fn parse_function_modifiers(input: &str) -> Result<FunctionModifiers, String> {
    let mut rest = input.trim();
    let mut modifiers = FunctionModifiers::default();

    while !rest.is_empty() {
        if let Some(next) = rest.strip_prefix("@pure") {
            modifiers.determinism = Some(DeterminismSpec::Pure);
            rest = next.trim_start();
        } else if let Some(next) = rest.strip_prefix("@det") {
            modifiers.determinism = Some(DeterminismSpec::Det);
            rest = next.trim_start();
        } else if let Some(next) = rest.strip_prefix("@nondet") {
            modifiers.determinism = Some(DeterminismSpec::Nondet);
            rest = next.trim_start();
        } else if let Some(next) = rest.strip_prefix("@constant_time(checked)") {
            modifiers.constant_time_checked = true;
            rest = next.trim_start();
        } else if let Some(next) = rest.strip_prefix("ifc pc <=") {
            let next = next.trim_start();
            if !next.starts_with('(') {
                return Err("IFC clause is missing `(`".to_string());
            }
            let label_end = find_matching_paren(next, 0)?;
            modifiers.ifc_entry_pc = Some(parse_security_label(&next[1..label_end])?);
            rest = next[label_end + 1..].trim_start();
        } else {
            return Err(format!("unsupported function modifier syntax: `{rest}`"));
        }
    }

    Ok(modifiers)
}

fn parse_parameters(input: &str) -> Result<Vec<Parameter>, String> {
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }

    split_top_level(input, ',')?
        .into_iter()
        .map(|parameter| {
            let (name, ty) = parameter
                .split_once(':')
                .ok_or_else(|| format!("parameter `{parameter}` is missing `:`"))?;
            Ok(Parameter {
                name: Identifier::from(name.trim()),
                ty: TypeRef {
                    name: Identifier::from(ty.trim()),
                },
            })
        })
        .collect()
}

fn parse_effects(input: &str) -> Result<Vec<EffectSpec>, String> {
    parse_symbol_list(input)?
        .into_iter()
        .map(|effect| match effect {
            "mut" => Ok(EffectSpec::Mut),
            "alloc" => Ok(EffectSpec::Alloc),
            "send" => Ok(EffectSpec::Send),
            "spawn" => Ok(EffectSpec::Spawn),
            other => Err(format!("unsupported exact effect `{other}`")),
        })
        .collect()
}

fn parse_may_behaviors(input: &str) -> Result<Vec<MayBehaviorSpec>, String> {
    parse_symbol_list(input)?
        .into_iter()
        .map(|behavior| match behavior {
            "panic" => Ok(MayBehaviorSpec::Panic),
            other => Err(format!("unsupported may-behavior `{other}`")),
        })
        .collect()
}

fn parse_symbol_list(input: &str) -> Result<Vec<&str>, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    split_top_level(trimmed, ',')
}

fn parse_security_label(input: &str) -> Result<SecurityLabelRef, String> {
    let (confidentiality, integrity) = input
        .split_once(',')
        .ok_or_else(|| "security label must contain exactly one comma".to_string())?;
    Ok(SecurityLabelRef {
        confidentiality: Identifier::from(confidentiality.trim()),
        integrity: Identifier::from(integrity.trim()),
    })
}

fn parse_bracketed_clause(input: &str, open: char, close: char) -> Result<(String, &str), String> {
    let input = input.trim_start();
    let input = input
        .strip_prefix(open)
        .ok_or_else(|| format!("expected `{open}` to open clause"))?;
    let end = input
        .find(close)
        .ok_or_else(|| format!("expected `{close}` to close clause"))?;
    Ok((input[..end].trim().to_string(), &input[end + 1..]))
}

fn split_statements(body: &str) -> Result<Vec<&str>, String> {
    let mut statements = Vec::new();
    let mut start = 0usize;
    let mut depth_paren = 0usize;
    let mut depth_brace = 0usize;
    let mut chars = body.char_indices().peekable();
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut in_string = false;
    let mut escaped_string_char = false;

    while let Some((index, ch)) = chars.next() {
        if in_line_comment {
            if ch == '\n' {
                in_line_comment = false;
            }
            continue;
        }

        if in_block_comment {
            if ch == '*' && chars.peek().is_some_and(|(_, next)| *next == '/') {
                let _slash = chars.next().expect("peeked slash must be present");
                in_block_comment = false;
            }
            continue;
        }

        if in_string {
            if ch == '\n' {
                return Err("unterminated string literal in proc block".to_string());
            } else if escaped_string_char {
                escaped_string_char = false;
            } else if ch == '\\' {
                escaped_string_char = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        if ch == '/' && chars.peek().is_some_and(|(_, next)| *next == '/') {
            let _slash = chars.next().expect("peeked slash must be present");
            in_line_comment = true;
            continue;
        }

        if ch == '/' && chars.peek().is_some_and(|(_, next)| *next == '*') {
            let _star = chars.next().expect("peeked star must be present");
            in_block_comment = true;
            continue;
        }

        match ch {
            '"' => in_string = true,
            '(' => depth_paren += 1,
            ')' => {
                if depth_paren == 0 {
                    return Err("unbalanced `)` in proc block".to_string());
                }
                depth_paren -= 1;
            }
            '{' => depth_brace += 1,
            '}' => {
                if depth_brace == 0 {
                    return Err("unbalanced `}` in proc block".to_string());
                }
                depth_brace -= 1;
                let end = index + ch.len_utf8();
                if depth_paren == 0
                    && depth_brace == 0
                    && next_non_whitespace(body, end) != Some(';')
                {
                    let statement = body[start..end].trim();
                    if !statement.is_empty() {
                        statements.push(statement);
                    }
                    start = end;
                }
            }
            ';' if depth_paren == 0 && depth_brace == 0 => {
                statements.push(body[start..=index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }

    if in_block_comment {
        return Err("unterminated block comment in proc block".to_string());
    }
    if in_string {
        return Err("unterminated string literal in proc block".to_string());
    }
    if depth_paren != 0 {
        return Err("unbalanced `(` in proc block".to_string());
    }
    if depth_brace != 0 {
        return Err("unbalanced `{` in proc block".to_string());
    }

    if body[start..].trim().is_empty() {
        Ok(statements)
    } else {
        Err("proc block contains an unterminated statement".to_string())
    }
}

fn next_non_whitespace(input: &str, start: usize) -> Option<char> {
    input[start..].chars().find(|ch| !ch.is_whitespace())
}

fn split_top_level(input: &str, separator: char) -> Result<Vec<&str>, String> {
    split_top_level_with_braces(input, separator)
}

fn find_last_top_level_open(input: &str, open: char) -> Option<usize> {
    let close = match open {
        '{' => '}',
        '(' => ')',
        '[' => ']',
        '<' => '>',
        _ => return None,
    };
    let mut last = None;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped_string_char = false;

    for (index, ch) in input.char_indices() {
        if in_string {
            if escaped_string_char {
                escaped_string_char = false;
            } else if ch == '\\' {
                escaped_string_char = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        if ch == '"' {
            in_string = true;
        } else if ch == open {
            if depth == 0 {
                last = Some(index);
            }
            depth += 1;
        } else if ch == close && depth > 0 {
            depth -= 1;
        }
    }

    last
}

fn split_top_level_with_braces(input: &str, separator: char) -> Result<Vec<&str>, String> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth_paren = 0usize;
    let mut depth_angle = 0usize;
    let mut depth_brace = 0usize;
    let mut depth_bracket = 0usize;
    let mut in_string = false;
    let mut escaped_string_char = false;

    for (index, ch) in input.char_indices() {
        if in_string {
            if escaped_string_char {
                escaped_string_char = false;
            } else if ch == '\\' {
                escaped_string_char = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        match ch {
            '"' => in_string = true,
            '(' => depth_paren += 1,
            ')' => {
                if depth_paren == 0 {
                    return Err("unbalanced `)` in list".to_string());
                }
                depth_paren -= 1;
            }
            '[' => depth_bracket += 1,
            ']' => {
                if depth_bracket == 0 {
                    return Err("unbalanced `]` in list".to_string());
                }
                depth_bracket -= 1;
            }
            '{' => depth_brace += 1,
            '}' => {
                if depth_brace == 0 {
                    return Err("unbalanced `}` in list".to_string());
                }
                depth_brace -= 1;
            }
            '<' => depth_angle += 1,
            '>' => {
                if depth_angle == 0 {
                    return Err("unbalanced `>` in list".to_string());
                }
                depth_angle -= 1;
            }
            _ if ch == separator
                && depth_paren == 0
                && depth_angle == 0
                && depth_brace == 0
                && depth_bracket == 0 =>
            {
                parts.push(input[start..index].trim());
                start = index + separator.len_utf8();
            }
            _ => {}
        }
    }

    if depth_paren != 0 {
        return Err("unbalanced `(` in list".to_string());
    }

    if depth_angle != 0 {
        return Err("unbalanced `<` in list".to_string());
    }

    if depth_brace != 0 {
        return Err("unbalanced `{` in list".to_string());
    }

    if depth_bracket != 0 {
        return Err("unbalanced `[` in list".to_string());
    }

    if in_string {
        return Err("unterminated string literal in list".to_string());
    }

    let tail = input[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }

    Ok(parts)
}

fn find_matching_brace(input: &str, open_index: usize) -> Result<usize, String> {
    find_matching_delimiter(input, open_index, '{', '}', "body block")
}

fn find_matching_paren(input: &str, open_index: usize) -> Result<usize, String> {
    find_matching_delimiter(input, open_index, '(', ')', "function declaration")
}

fn find_matching_delimiter(
    input: &str,
    open_index: usize,
    open: char,
    close: char,
    context: &str,
) -> Result<usize, String> {
    if !input[open_index..].starts_with(open) {
        return Err(format!("expected `{open}` in {context}"));
    }

    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped_string_char = false;

    for (offset, ch) in input[open_index..].char_indices() {
        if in_string {
            if escaped_string_char {
                escaped_string_char = false;
            } else if ch == '\\' {
                escaped_string_char = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        match ch {
            '"' => in_string = true,
            _ if ch == open => depth += 1,
            _ if ch == close => {
                if depth == 0 {
                    return Err(format!("unbalanced `{close}` in {context}"));
                }
                depth -= 1;
                if depth == 0 {
                    return Ok(open_index + offset);
                }
            }
            _ => {}
        }
    }
    Err(format!("unbalanced `{open}` in {context}"))
}

fn find_top_level_char(input: &str, target: char) -> Option<usize> {
    let mut depth_paren = 0usize;
    let mut depth_angle = 0usize;
    let mut depth_brace = 0usize;
    let mut depth_bracket = 0usize;
    let mut in_string = false;
    let mut escaped_string_char = false;

    for (index, ch) in input.char_indices() {
        if in_string {
            if escaped_string_char {
                escaped_string_char = false;
            } else if ch == '\\' {
                escaped_string_char = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        let top_level =
            depth_paren == 0 && depth_angle == 0 && depth_brace == 0 && depth_bracket == 0;
        if ch == target && top_level {
            return Some(index);
        }

        match ch {
            '"' => in_string = true,
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '<' => depth_angle += 1,
            '>' => depth_angle = depth_angle.saturating_sub(1),
            '{' => depth_brace += 1,
            '}' => depth_brace = depth_brace.saturating_sub(1),
            '[' => depth_bracket += 1,
            ']' => depth_bracket = depth_bracket.saturating_sub(1),
            _ => {}
        }
    }

    None
}

fn is_admitted_name(input: &str) -> bool {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic()) && chars.all(is_identifier_char)
}

fn is_admitted_path(input: &str) -> bool {
    input
        .split("::")
        .all(|segment| !segment.is_empty() && is_admitted_name(segment))
}

fn trim_statement_name(input: &str) -> Result<&str, String> {
    input
        .trim()
        .strip_suffix(';')
        .map(str::trim)
        .ok_or_else(|| "statement must end with `;`".to_string())
}

fn parse_name_statement<'a>(input: &'a str, kind: &str) -> Result<&'a str, String> {
    input
        .trim()
        .strip_suffix(';')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| format!("{kind} declaration must end with `;` and include a name"))
}

fn chunk_top_level(source: &str, diagnostics: &mut Vec<Diagnostic>) -> Vec<(String, usize)> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut chunk_start_line = 1usize;
    let mut brace_depth = 0usize;
    let comment_stripped_source = strip_comments(source);

    for (line_index, line) in comment_stripped_source.lines().enumerate() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() && current.trim().is_empty() {
            continue;
        }

        if current.trim().is_empty() {
            chunk_start_line = line_index + 1;
        }

        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(trimmed);

        let depth_source = mask_string_literals(trimmed);
        for ch in depth_source.chars() {
            match ch {
                '{' => brace_depth += 1,
                '}' => {
                    if brace_depth == 0 {
                        diagnostics.push(
                            Diagnostic::error(
                                DiagnosticCode::UnsupportedFeature,
                                "unexpected `}` while parsing top-level declarations",
                            )
                            .with_span(line_index + 1, 1),
                        );
                    } else {
                        brace_depth -= 1;
                    }
                }
                _ => {}
            }
        }

        let trimmed_chunk = current.trim();
        let top_level_complete = brace_depth == 0
            && (trimmed.ends_with(';')
                || trimmed_chunk.ends_with('}')
                || trimmed_chunk.ends_with("};"));

        if top_level_complete {
            chunks.push((std::mem::take(&mut current), chunk_start_line));
        }
    }

    if !current.trim().is_empty() {
        diagnostics.push(
            Diagnostic::error(
                DiagnosticCode::UnsupportedFeature,
                "unterminated top-level declaration",
            )
            .with_span(chunk_start_line, 1),
        );
    }

    chunks
}

fn strip_comments(source: &str) -> String {
    let mut stripped = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut in_string = false;
    let mut escaped_string_char = false;

    while let Some(ch) = chars.next() {
        if in_line_comment {
            if ch == '\n' {
                in_line_comment = false;
                stripped.push('\n');
            } else {
                stripped.push(' ');
            }
            continue;
        }

        if in_block_comment {
            if ch == '*' && chars.peek() == Some(&'/') {
                let _slash = chars.next().expect("peeked slash must be present");
                in_block_comment = false;
                stripped.push(' ');
                stripped.push(' ');
            } else if ch == '\n' {
                stripped.push('\n');
            } else {
                stripped.push(' ');
            }
            continue;
        }

        if in_string {
            stripped.push(ch);
            if escaped_string_char {
                escaped_string_char = false;
            } else if ch == '\\' {
                escaped_string_char = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        if ch == '/' && chars.peek() == Some(&'/') {
            let _slash = chars.next().expect("peeked slash must be present");
            in_line_comment = true;
            stripped.push(' ');
            stripped.push(' ');
            continue;
        }

        if ch == '/' && chars.peek() == Some(&'*') {
            let _star = chars.next().expect("peeked star must be present");
            in_block_comment = true;
            stripped.push(' ');
            stripped.push(' ');
            continue;
        }

        stripped.push(ch);
        if ch == '"' {
            in_string = true;
        }
    }

    stripped
}

fn mask_non_code_regions(source: &str) -> String {
    mask_string_literals(&strip_comments(source))
}

fn mask_string_literals(source: &str) -> String {
    let mut masked = String::with_capacity(source.len());
    let mut in_string = false;
    let mut escaped_string_char = false;

    for ch in source.chars() {
        if in_string {
            if ch == '\n' {
                in_string = false;
                escaped_string_char = false;
                masked.push('\n');
            } else if escaped_string_char {
                escaped_string_char = false;
                masked.push(' ');
            } else if ch == '\\' {
                escaped_string_char = true;
                masked.push(' ');
            } else if ch == '"' {
                in_string = false;
                masked.push(' ');
            } else {
                masked.push(' ');
            }
            continue;
        }

        if ch == '"' {
            in_string = true;
            masked.push(' ');
        } else {
            masked.push(ch);
        }
    }

    masked
}

fn contains_identifier_token(source: &str, token: &str) -> bool {
    source.match_indices(token).any(|(index, _)| {
        let before = source[..index].chars().next_back();
        let after = source[index + token.len()..].chars().next();
        !before.is_some_and(is_identifier_char) && !after.is_some_and(is_identifier_char)
    })
}

fn is_identifier_char(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

fn effect_name(effect: &EffectSpec) -> &'static str {
    match effect {
        EffectSpec::Mut => "mut",
        EffectSpec::Alloc => "alloc",
        EffectSpec::Send => "send",
        EffectSpec::Spawn => "spawn",
    }
}

fn may_behavior_name(behavior: &MayBehaviorSpec) -> &'static str {
    match behavior {
        MayBehaviorSpec::Panic => "panic",
    }
}

fn determinism_name(determinism: DeterminismSpec) -> &'static str {
    match determinism {
        DeterminismSpec::Pure => "@pure",
        DeterminismSpec::Det => "@det",
        DeterminismSpec::Nondet => "@nondet",
    }
}

#[cfg(test)]
mod tests {
    use super::{format_prototype_2, parse_integer_literal, parse_prototype_0, parse_prototype_2};
    use strata_ast::{Expr, Item, Statement};
    use strata_diagnostics::DiagnosticCode;

    fn roundtrip_items(source: &str) -> Vec<Item> {
        let parsed = parse_prototype_2(source);
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let formatted = format_prototype_2(&parsed.module);
        let reparsed = parse_prototype_2(&formatted);
        assert!(
            reparsed.diagnostics.is_empty(),
            "{:?}",
            reparsed.diagnostics
        );
        reparsed.module.items
    }

    #[test]
    fn flags_unsupported_top_level_items() {
        let parsed = parse_prototype_0("module demo;\ncapability AmbientRoot;");

        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(
            parsed.diagnostics[0].code,
            DiagnosticCode::UnsupportedFeature
        );
    }

    #[test]
    fn parses_and_formats_supported_subset_roundtrip() {
        let source = r#"
module demo;

import local.runtime;

security ifc;

record WorkerState;
enum WorkerMsg { Tick, Crash };

fn build_value(value: U64) -> U64 ! [alloc] ~ [] @det;

proc Worker mailbox bounded(64) {
    type State = WorkerState;
    type Msg = WorkerMsg;

    fn init(cfg: Archive<Result<U64, ProcessId>>) -> WorkerState ! [] ~ [] @det;
    fn step(state: WorkerState, msg: WorkerMsg) -> ProcResult<WorkerState> ! [send] ~ [panic] @nondet ifc pc <= (internal, validated);
}
"#;

        let items = roundtrip_items(source);
        assert_eq!(items.len(), 6);
    }

    #[test]
    fn rejects_malformed_function_syntax() {
        let parsed = parse_prototype_2("fn broken(value: U64 -> U64 ! [] ~ [] @det;");

        assert!(
            parsed
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature)
        );
    }

    #[test]
    fn rejects_trailing_tokens_after_function_modifiers() {
        let parsed = parse_prototype_2("fn broken() -> U64 ! [] ~ [] @det );");

        assert!(
            parsed
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature)
        );
    }

    #[test]
    fn rejects_unsupported_loop_tokens_without_requiring_trailing_space() {
        for source in [
            "fn broken() -> U64 ! [] ~ [] @det { while(true) { return 1; } }",
            "fn broken() -> U64 ! [] ~ [] @det { for(item) { return item; } }",
        ] {
            let parsed = parse_prototype_2(source);

            assert!(
                parsed
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature),
                "{source} should reject unsupported loop syntax"
            );
        }
    }

    #[test]
    fn ignores_comment_markers_and_braces_inside_string_literals() {
        let parsed = parse_prototype_2(
            r#"fn url() -> String ! [] ~ [] @det { return "https://example.test/{path}//tail"; }"#,
        );

        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        assert_eq!(parsed.module.items.len(), 1);
    }

    #[test]
    fn ignores_unsupported_markers_inside_block_comments() {
        let parsed = parse_prototype_2(
            r#"/* RemotePid<Worker> @constant_time(trusted) while(true) */
fn ok() -> U64 ! [] ~ [] @det { /* RemotePid<Worker> @constant_time(trusted) */ return 1; }"#,
        );

        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        assert_eq!(parsed.module.items.len(), 1);
    }

    #[test]
    fn parses_proc_functions_with_bodies_containing_semicolons_braces_strings_and_comments() {
        let parsed = parse_prototype_2(
            r#"
module demo;

record WorkerState;
enum WorkerMsg { Tick };

proc Worker mailbox bounded(4) {
    type State = WorkerState;
    type Msg = WorkerMsg;
    fn init() -> WorkerState ! [] ~ [] @det {
        let text = "literal ; { } // not a comment";
        if ready { return WorkerState; }
    }
    fn step(state: WorkerState, msg: WorkerMsg) -> ProcResult<WorkerState> ! [send] ~ [panic] @nondet {
        /* ignored ; } */
        return state;
    }
}
"#,
        );

        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        assert_eq!(parsed.module.items.len(), 3);
        let Some(Item::Process(process)) = parsed.module.items.last() else {
            panic!("expected proc item after record and enum declarations");
        };
        assert!(
            process.init.body.as_deref().is_some_and(|body| {
                body.contains("literal ; { }") && body.contains("if ready")
            })
        );
        assert!(
            process
                .step
                .body
                .as_deref()
                .is_some_and(|body| body.contains("return state;"))
        );
        assert!(matches!(
            process.init.body_ast.as_deref(),
            Some([
                Statement::Let { .. },
                Statement::If {
                    condition: Expr::Identifier(_),
                    then_body,
                    else_body,
                },
            ]) if then_body.len() == 1 && else_body.is_empty()
        ));
    }

    #[test]
    fn rejects_unsupported_body_syntax_outside_admitted_statement_subset() {
        let parsed = parse_prototype_2("fn broken() -> U64 ! [] ~ [] @det { async { return 1; } }");

        assert!(
            parsed
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature),
            "{:?}",
            parsed.diagnostics
        );
    }

    #[test]
    fn parses_record_literals_and_standalone_blocks_in_bodies() {
        let parsed = parse_prototype_2(
            r#"
record WorkerState;
fn make() -> WorkerState ! [] ~ [] @det {
    {
        let state = WorkerState { count: 1 + 1 };
        return state;
    }
}
"#,
        );

        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let Some(Item::Function(function)) = parsed.module.items.last() else {
            panic!("expected function item");
        };
        assert!(matches!(
            function.body_ast.as_deref(),
            Some([Statement::Block(statements)])
                if matches!(
                    statements.as_slice(),
                    [
                        Statement::Let {
                            value: Expr::RecordLiteral { .. },
                            ..
                        },
                        Statement::Return(_),
                    ]
                )
        ));
    }

    #[test]
    fn parses_integer_literals_with_admitted_suffixes() {
        for (raw, expected) in [
            ("0", 0),
            ("42", 42),
            ("1024_u32", 1024),
            ("2147483647_i32", 2_147_483_647),
            ("0_u64", 0),
            ("18446744073709551615_u64", u64::MAX),
        ] {
            assert_eq!(parse_integer_literal(raw), Ok(Some(expected)), "{raw}");
        }

        assert_eq!(parse_integer_literal("worker"), Ok(None));

        let parsed =
            parse_prototype_2("fn ok() -> U64 ! [] ~ [] @det { return 1024_u32 + 1_u64; }");
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    }

    #[test]
    fn rejects_malformed_or_unsupported_integer_literals() {
        for raw in [
            "1024_bad",
            "1024_u128",
            "1024_U32",
            "1024_",
            "1024__u32",
            "1_000_u64",
            "4294967296_u32",
            "2147483648_i32",
            "18446744073709551616_u64",
        ] {
            assert!(
                parse_integer_literal(raw).is_err(),
                "{raw} should reject as an integer literal"
            );
        }

        let parsed = parse_prototype_2("fn bad() -> U64 ! [] ~ [] @det { return 1_bad; }");
        assert!(
            parsed
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature),
            "{:?}",
            parsed.diagnostics
        );
    }

    #[test]
    fn rejects_unbalanced_generic_argument_lists() {
        for source in [
            "fn broken(value: Result<U64>, String>) -> U64 ! [] ~ [] @det;",
            "fn broken(value: Result<U64, String) -> U64 ! [] ~ [] @det;",
        ] {
            let parsed = parse_prototype_2(source);

            assert!(
                parsed
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == DiagnosticCode::UnsupportedFeature),
                "{source} should reject with unsupported_feature"
            );
        }
    }
}
