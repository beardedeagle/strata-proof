#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::string::FromUtf8Error;

use strata_diagnostics::{DiagnosticCode, Severity};

const FEATURE_DECLARATION_SCHEMA_ID: &str = "strata.feature_declaration.prototype-0.v2";
const MVP_FEATURE_DECLARATION_SCHEMA_ID: &str = "strata.feature_declaration.mvp-single-cluster.v1";
const FULL_TARGET_FEATURE_DECLARATION_SCHEMA_ID: &str = "strata.feature_declaration.full-target.v1";
const FEATURE_DECLARATION_ACCEPTED_SCHEMA_IDS: &str = "strata.feature_declaration.prototype-0.v2, strata.feature_declaration.mvp-single-cluster.v1, or strata.feature_declaration.full-target.v1";
const FULL_TARGET_PROVENANCE_SCHEMA_ID: &str = "strata.provenance.full-target.v1";
const FULL_TARGET_ATTESTATION_SCHEMA_ID: &str = "strata.attestation_bundle.full-target.v1";
const FULL_TARGET_SIGNATURE_PROFILE: &str = "full-target.reference-bundle.sha384.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashSubjectFormat {
    ScborV1,
}

impl HashSubjectFormat {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ScborV1 => "scbor-v1",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    SubsetManifest,
    ScopeLock,
    FeatureDeclaration,
    StdlibClassification,
    FailureCodeMap,
    DiagnosticCatalog,
    ArchiveEnvelope,
    Provenance,
    AttestationBundle,
}

impl ArtifactKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SubsetManifest => "subset_manifest",
            Self::ScopeLock => "scope_lock",
            Self::FeatureDeclaration => "feature_declaration",
            Self::StdlibClassification => "stdlib_classification",
            Self::FailureCodeMap => "failure_code_map",
            Self::DiagnosticCatalog => "diagnostic_catalog",
            Self::ArchiveEnvelope => "archive_envelope",
            Self::Provenance => "provenance",
            Self::AttestationBundle => "attestation_bundle",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactHeader {
    pub kind: ArtifactKind,
    pub schema_id: String,
    pub hash_subject_format: HashSubjectFormat,
}

impl ArtifactHeader {
    pub fn new(kind: ArtifactKind, schema_id: impl Into<String>) -> Self {
        Self {
            kind,
            schema_id: schema_id.into(),
            hash_subject_format: HashSubjectFormat::ScborV1,
        }
    }

    fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            (
                "hash_subject_format".to_string(),
                CanonicalValue::Text(self.hash_subject_format.as_str().to_string()),
            ),
            (
                "kind".to_string(),
                CanonicalValue::Text(self.kind.as_str().to_string()),
            ),
            (
                "schema_id".to_string(),
                CanonicalValue::Text(self.schema_id.clone()),
            ),
        ]))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanonicalValue {
    Unsigned(u64),
    Bool(bool),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<CanonicalValue>),
    Map(BTreeMap<String, CanonicalValue>),
}

impl CanonicalValue {
    pub fn encode_scbor(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        encode_value(self, &mut bytes);
        bytes
    }

    pub fn decode_scbor(bytes: &[u8]) -> Result<Self, DecodeError> {
        let (value, consumed) = decode_value(bytes)?;
        if consumed != bytes.len() {
            return Err(DecodeError::TrailingBytes);
        }
        Ok(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sha384Digest([u8; 48]);

impl Sha384Digest {
    pub const fn from_bytes(bytes: [u8; 48]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 48] {
        &self.0
    }

    pub fn to_hex(self) -> String {
        let mut hex = String::with_capacity(96);
        for byte in self.0 {
            use fmt::Write as _;
            let _ = write!(hex, "{byte:02x}");
        }
        hex
    }
}

impl fmt::Display for Sha384Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticCatalogEntry {
    pub code: DiagnosticCode,
    pub severity: Severity,
    pub message_template: String,
}

impl DiagnosticCatalogEntry {
    fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            (
                "code".to_string(),
                CanonicalValue::Text(self.code.as_str().to_string()),
            ),
            (
                "message_template".to_string(),
                CanonicalValue::Text(self.message_template.clone()),
            ),
            (
                "severity".to_string(),
                CanonicalValue::Text(
                    match self.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                        Severity::Note => "note",
                    }
                    .to_string(),
                ),
            ),
        ]))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticCatalog {
    pub header: ArtifactHeader,
    pub entries: Vec<DiagnosticCatalogEntry>,
}

impl DiagnosticCatalog {
    pub fn prototype_0(entries: Vec<DiagnosticCatalogEntry>) -> Self {
        Self {
            header: ArtifactHeader::new(
                ArtifactKind::DiagnosticCatalog,
                "strata.diagnostic_catalog.prototype-0.v1",
            ),
            entries,
        }
    }

    pub const fn hash_subject_format(&self) -> HashSubjectFormat {
        self.header.hash_subject_format
    }

    pub fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            ("header".to_string(), self.header.canonical_value()),
            (
                "entries".to_string(),
                CanonicalValue::Array(
                    self.entries
                        .iter()
                        .map(DiagnosticCatalogEntry::canonical_value)
                        .collect(),
                ),
            ),
        ]))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_value().encode_scbor()
    }

    pub fn canonical_hash(&self) -> Sha384Digest {
        sha384_digest(&self.canonical_bytes())
    }

    pub fn informational_json(&self) -> String {
        let entries = self
            .entries
            .iter()
            .map(|entry| {
                format!(
                    "    {{\n      \"code\": \"{}\",\n      \"severity\": \"{}\",\n      \"message_template\": \"{}\"\n    }}",
                    entry.code.as_str(),
                    severity_str(entry.severity),
                    json_escape(&entry.message_template),
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");

        format!(
            "{{\n  \"schema_id\": \"{}\",\n  \"kind\": \"{}\",\n  \"hash_subject_format\": \"{}\",\n  \"canonical_hash_sha384\": \"{}\",\n  \"entries\": [\n{}\n  ]\n}}\n",
            self.header.schema_id,
            self.header.kind.as_str(),
            self.header.hash_subject_format.as_str(),
            self.canonical_hash(),
            entries
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FeatureDeclaration {
    schema: FeatureDeclarationSchema,
    pub implementation_label: String,
    pub reference_language: String,
    pub runtime_label: String,
    pub supported_claim_families: Vec<String>,
    pub rejected_claim_families: Vec<String>,
    pub ifc_profile: String,
    pub constant_time_backend_model: String,
    pub revocation_mode: String,
    pub archive_format: String,
    pub source_content_type: String,
    pub attestation_profile: String,
    pub local_only: bool,
    pub remote_support: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FeatureDeclarationSchema {
    Prototype0V2,
    MvpSingleClusterV1,
    FullTargetV1,
}

impl FeatureDeclarationSchema {
    const fn schema_id(self) -> &'static str {
        match self {
            Self::Prototype0V2 => FEATURE_DECLARATION_SCHEMA_ID,
            Self::MvpSingleClusterV1 => MVP_FEATURE_DECLARATION_SCHEMA_ID,
            Self::FullTargetV1 => FULL_TARGET_FEATURE_DECLARATION_SCHEMA_ID,
        }
    }

    fn from_schema_id(schema_id: &str) -> Option<Self> {
        match schema_id {
            FEATURE_DECLARATION_SCHEMA_ID => Some(Self::Prototype0V2),
            MVP_FEATURE_DECLARATION_SCHEMA_ID => Some(Self::MvpSingleClusterV1),
            FULL_TARGET_FEATURE_DECLARATION_SCHEMA_ID => Some(Self::FullTargetV1),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEnvelope {
    pub header: ArtifactHeader,
    pub type_descriptor: String,
    pub typehash: Sha384Digest,
    pub payload: Vec<u8>,
}

impl ArchiveEnvelope {
    pub fn derive(type_descriptor: impl Into<String>, payload: &CanonicalValue) -> Self {
        let type_descriptor = type_descriptor.into();
        let typehash = typehash_for_descriptor(&type_descriptor);

        Self {
            header: ArtifactHeader::new(
                ArtifactKind::ArchiveEnvelope,
                "strata.archive_envelope.prototype-3.v1",
            ),
            type_descriptor,
            typehash,
            payload: payload.encode_scbor(),
        }
    }

    pub fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            ("header".to_string(), self.header.canonical_value()),
            (
                "payload".to_string(),
                CanonicalValue::Bytes(self.payload.clone()),
            ),
            (
                "type_descriptor".to_string(),
                CanonicalValue::Text(self.type_descriptor.clone()),
            ),
            (
                "typehash".to_string(),
                CanonicalValue::Bytes(self.typehash.as_bytes().to_vec()),
            ),
        ]))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_value().encode_scbor()
    }

    pub fn decode_canonical_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let value = CanonicalValue::decode_scbor(bytes)?;
        let map = value.as_map()?;
        let header = decode_artifact_header(
            map_required_map(map, "header")?,
            ArtifactKind::ArchiveEnvelope,
            "strata.archive_envelope.prototype-3.v1",
        )?;

        Ok(Self {
            header,
            type_descriptor: map_required_text(map, "type_descriptor")?.to_string(),
            typehash: map_required_digest(map, "typehash")?,
            payload: map
                .get("payload")
                .ok_or(DecodeError::MissingField("payload"))?
                .as_bytes()?
                .to_vec(),
        })
    }

    pub fn validate_for_type(
        bytes: &[u8],
        expected_type_descriptor: &str,
    ) -> Result<CanonicalValue, ArchiveValidationError> {
        let envelope = Self::decode_canonical_bytes(bytes)
            .map_err(ArchiveValidationError::MalformedArchive)?;
        let expected = typehash_for_descriptor(expected_type_descriptor);
        if envelope.typehash != expected {
            return Err(ArchiveValidationError::TypehashMismatch {
                expected,
                actual: envelope.typehash,
            });
        }

        CanonicalValue::decode_scbor(&envelope.payload)
            .map_err(ArchiveValidationError::MalformedArchive)
    }

    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"{}\",\n  \"kind\": \"{}\",\n  \"hash_subject_format\": \"{}\",\n  \"type_descriptor\": \"{}\",\n  \"typehash\": \"{}\",\n  \"payload_len\": {},\n  \"canonical_hash_sha384\": \"{}\"\n}}\n",
            self.header.schema_id,
            self.header.kind.as_str(),
            self.header.hash_subject_format.as_str(),
            json_escape(&self.type_descriptor),
            self.typehash,
            self.payload.len(),
            sha384_digest(&self.canonical_bytes()),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveValidationError {
    MalformedArchive(DecodeError),
    TypehashMismatch {
        expected: Sha384Digest,
        actual: Sha384Digest,
    },
}

impl ArchiveValidationError {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::MalformedArchive(_) => "archive_validation_failed",
            Self::TypehashMismatch { .. } => "typehash_mismatch",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveValidationRecord {
    pub status: VerificationStatus,
    pub error_kind: Option<String>,
    pub expected_typehash: String,
    pub actual_typehash: Option<String>,
}

impl ArchiveValidationRecord {
    pub fn from_result(
        expected_type_descriptor: &str,
        result: Result<CanonicalValue, ArchiveValidationError>,
        actual_typehash: Option<Sha384Digest>,
    ) -> Self {
        match result {
            Ok(_) => Self {
                status: VerificationStatus::Verified,
                error_kind: None,
                expected_typehash: typehash_for_descriptor(expected_type_descriptor).to_string(),
                actual_typehash: actual_typehash.map(|digest| digest.to_string()),
            },
            Err(error) => Self {
                status: VerificationStatus::Rejected,
                error_kind: Some(error.kind().to_string()),
                expected_typehash: typehash_for_descriptor(expected_type_descriptor).to_string(),
                actual_typehash: actual_typehash.map(|digest| digest.to_string()),
            },
        }
    }

    pub fn informational_json(&self) -> String {
        match (&self.error_kind, &self.actual_typehash) {
            (Some(error_kind), Some(actual)) => format!(
                "{{\n  \"status\": \"rejected\",\n  \"error_kind\": \"{}\",\n  \"expected_typehash\": \"{}\",\n  \"actual_typehash\": \"{}\"\n}}\n",
                json_escape(error_kind),
                self.expected_typehash,
                actual,
            ),
            (Some(error_kind), None) => format!(
                "{{\n  \"status\": \"rejected\",\n  \"error_kind\": \"{}\",\n  \"expected_typehash\": \"{}\"\n}}\n",
                json_escape(error_kind),
                self.expected_typehash,
            ),
            (None, Some(actual)) => format!(
                "{{\n  \"status\": \"verified\",\n  \"expected_typehash\": \"{}\",\n  \"actual_typehash\": \"{}\"\n}}\n",
                self.expected_typehash, actual,
            ),
            (None, None) => format!(
                "{{\n  \"status\": \"verified\",\n  \"expected_typehash\": \"{}\"\n}}\n",
                self.expected_typehash,
            ),
        }
    }
}

impl FeatureDeclaration {
    pub fn prototype_0() -> Self {
        Self {
            schema: FeatureDeclarationSchema::Prototype0V2,
            implementation_label: "Prototype-local implementation".to_string(),
            reference_language: "Rust".to_string(),
            runtime_label: "mantle-runtime-local".to_string(),
            supported_claim_families: vec![
                "core_integrity_claims".to_string(),
                "confidentiality_claims".to_string(),
                "side_channel_claims".to_string(),
                "revocable_authority_claims".to_string(),
            ],
            rejected_claim_families: vec!["distributed_trust_claims".to_string()],
            ifc_profile: "prototype.local-ifc-v1".to_string(),
            constant_time_backend_model: "prototype-local-rust-interpreter-v1".to_string(),
            revocation_mode: "prototype.local-future-use-lease-v1".to_string(),
            archive_format: "scbor-v1".to_string(),
            source_content_type: "text/x-strata".to_string(),
            attestation_profile: VerificationProfile::PrototypeIntegritySha384V1
                .as_str()
                .to_string(),
            local_only: true,
            remote_support: false,
        }
    }

    pub fn mvp_single_cluster() -> Self {
        Self {
            schema: FeatureDeclarationSchema::MvpSingleClusterV1,
            implementation_label: "MVP single-cluster implementation".to_string(),
            reference_language: "Rust".to_string(),
            runtime_label: "mantle-runtime-local-single-cluster".to_string(),
            supported_claim_families: vec![
                "core_integrity_claims".to_string(),
                "confidentiality_claims".to_string(),
                "side_channel_claims".to_string(),
                "revocable_authority_claims".to_string(),
                "distributed_trust_claims".to_string(),
            ],
            rejected_claim_families: vec![
                "upgrade_claims".to_string(),
                "federation_claims".to_string(),
                "performance_claims".to_string(),
            ],
            ifc_profile: "mvp.single-cluster-archive-boundary-ifc-v1".to_string(),
            constant_time_backend_model: "mvp-local-rust-interpreter-distributed-boundary-v1"
                .to_string(),
            revocation_mode: "mvp.cluster-observed-future-use-v1".to_string(),
            archive_format: "scbor-v1".to_string(),
            source_content_type: "text/x-strata".to_string(),
            attestation_profile: VerificationProfile::PrototypeIntegritySha384V1
                .as_str()
                .to_string(),
            local_only: false,
            remote_support: true,
        }
    }

    pub fn full_target() -> Self {
        Self::full_target_milestone("full-target-7")
    }

    pub fn full_target_milestone(milestone: &str) -> Self {
        if milestone == "full-target-0" {
            let mut declaration = Self::mvp_single_cluster();
            declaration.schema = FeatureDeclarationSchema::FullTargetV1;
            declaration.implementation_label = "full-target-0 scoping baseline".to_string();
            declaration.runtime_label = "mantle-runtime-mvp-single-cluster".to_string();
            return declaration;
        }

        let supported_claim_families = match milestone {
            "full-target-1" => vec!["core_integrity_claims", "distributed_trust_claims"],
            "full-target-2" => vec!["core_integrity_claims", "distributed_trust_claims"],
            "full-target-3" => vec![
                "core_integrity_claims",
                "distributed_trust_claims",
                "performance_claims",
            ],
            "full-target-4" => vec![
                "core_integrity_claims",
                "confidentiality_claims",
                "side_channel_claims",
                "revocable_authority_claims",
                "distributed_trust_claims",
                "performance_claims",
            ],
            "full-target-5" => vec![
                "core_integrity_claims",
                "confidentiality_claims",
                "side_channel_claims",
                "revocable_authority_claims",
                "distributed_trust_claims",
                "upgrade_claims",
                "performance_claims",
            ],
            "full-target-6" => vec![
                "core_integrity_claims",
                "confidentiality_claims",
                "side_channel_claims",
                "revocable_authority_claims",
                "distributed_trust_claims",
                "upgrade_claims",
                "federation_claims",
                "performance_claims",
            ],
            "full-target-7" => vec![
                "core_integrity_claims",
                "confidentiality_claims",
                "side_channel_claims",
                "revocable_authority_claims",
                "distributed_trust_claims",
                "upgrade_claims",
                "federation_claims",
                "performance_claims",
            ],
            other => panic!("unknown full-target milestone `{other}`"),
        }
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
        let all_claim_families = [
            "core_integrity_claims",
            "confidentiality_claims",
            "side_channel_claims",
            "revocable_authority_claims",
            "distributed_trust_claims",
            "upgrade_claims",
            "federation_claims",
            "performance_claims",
        ];
        let rejected_claim_families = all_claim_families
            .into_iter()
            .filter(|claim| {
                !supported_claim_families
                    .iter()
                    .any(|supported| supported == claim)
            })
            .map(str::to_string)
            .collect::<Vec<_>>();

        Self {
            schema: FeatureDeclarationSchema::FullTargetV1,
            implementation_label: format!("{milestone} implementation"),
            reference_language: "Rust".to_string(),
            runtime_label: format!("mantle-runtime-{milestone}"),
            supported_claim_families,
            rejected_claim_families,
            ifc_profile: "full-target.broader-ifc-v1".to_string(),
            constant_time_backend_model: "full-target-rust-interpreter-profile-v1".to_string(),
            revocation_mode: "full-target.causal-revocation-v1".to_string(),
            archive_format: "scbor-v1".to_string(),
            source_content_type: "text/x-strata".to_string(),
            attestation_profile: VerificationProfile::FullTargetReferenceBundleSha384V1
                .as_str()
                .to_string(),
            local_only: false,
            remote_support: true,
        }
    }

    pub fn header(&self) -> ArtifactHeader {
        ArtifactHeader::new(ArtifactKind::FeatureDeclaration, self.schema.schema_id())
    }

    pub fn schema_id(&self) -> &'static str {
        self.schema.schema_id()
    }

    pub fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            ("header".to_string(), self.header().canonical_value()),
            (
                "archive_format".to_string(),
                CanonicalValue::Text(self.archive_format.clone()),
            ),
            (
                "attestation_profile".to_string(),
                CanonicalValue::Text(self.attestation_profile.clone()),
            ),
            (
                "constant_time_backend_model".to_string(),
                CanonicalValue::Text(self.constant_time_backend_model.clone()),
            ),
            (
                "implementation_label".to_string(),
                CanonicalValue::Text(self.implementation_label.clone()),
            ),
            (
                "ifc_profile".to_string(),
                CanonicalValue::Text(self.ifc_profile.clone()),
            ),
            (
                "local_only".to_string(),
                CanonicalValue::Bool(self.local_only),
            ),
            (
                "reference_language".to_string(),
                CanonicalValue::Text(self.reference_language.clone()),
            ),
            (
                "rejected_claim_families".to_string(),
                string_array_value(&self.rejected_claim_families),
            ),
            (
                "remote_support".to_string(),
                CanonicalValue::Bool(self.remote_support),
            ),
            (
                "revocation_mode".to_string(),
                CanonicalValue::Text(self.revocation_mode.clone()),
            ),
            (
                "runtime_label".to_string(),
                CanonicalValue::Text(self.runtime_label.clone()),
            ),
            (
                "source_content_type".to_string(),
                CanonicalValue::Text(self.source_content_type.clone()),
            ),
            (
                "supported_claim_families".to_string(),
                string_array_value(&self.supported_claim_families),
            ),
        ]))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_value().encode_scbor()
    }

    pub fn canonical_hash(&self) -> Sha384Digest {
        sha384_digest(&self.canonical_bytes())
    }

    pub fn decode_canonical_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let value = CanonicalValue::decode_scbor(bytes)?;
        let map = value.as_map()?;
        let schema = decode_feature_declaration_header(map_required_map(map, "header")?)?;

        Ok(Self {
            schema,
            implementation_label: map_required_text(map, "implementation_label")?.to_string(),
            reference_language: map_required_text(map, "reference_language")?.to_string(),
            runtime_label: map_required_text(map, "runtime_label")?.to_string(),
            supported_claim_families: map_required_string_array(map, "supported_claim_families")?,
            rejected_claim_families: map_required_string_array(map, "rejected_claim_families")?,
            ifc_profile: map_required_text(map, "ifc_profile")?.to_string(),
            constant_time_backend_model: map_required_text(map, "constant_time_backend_model")?
                .to_string(),
            revocation_mode: map_required_text(map, "revocation_mode")?.to_string(),
            archive_format: map_required_text(map, "archive_format")?.to_string(),
            source_content_type: map_required_text(map, "source_content_type")?.to_string(),
            attestation_profile: map_required_text(map, "attestation_profile")?.to_string(),
            local_only: map_required_bool(map, "local_only")?,
            remote_support: map_required_bool(map, "remote_support")?,
        })
    }

    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"{}\",\n  \"kind\": \"{}\",\n  \"hash_subject_format\": \"{}\",\n  \"implementation_label\": \"{}\",\n  \"reference_language\": \"{}\",\n  \"runtime_label\": \"{}\",\n  \"supported_claim_families\": {},\n  \"rejected_claim_families\": {},\n  \"ifc_profile\": \"{}\",\n  \"constant_time_backend_model\": \"{}\",\n  \"revocation_mode\": \"{}\",\n  \"archive_format\": \"{}\",\n  \"source_content_type\": \"{}\",\n  \"attestation_profile\": \"{}\",\n  \"local_only\": {},\n  \"remote_support\": {},\n  \"canonical_hash_sha384\": \"{}\"\n}}\n",
            self.header().schema_id,
            self.header().kind.as_str(),
            self.header().hash_subject_format.as_str(),
            json_escape(&self.implementation_label),
            json_escape(&self.reference_language),
            json_escape(&self.runtime_label),
            json_string_array(&self.supported_claim_families),
            json_string_array(&self.rejected_claim_families),
            json_escape(&self.ifc_profile),
            json_escape(&self.constant_time_backend_model),
            json_escape(&self.revocation_mode),
            json_escape(&self.archive_format),
            json_escape(&self.source_content_type),
            json_escape(&self.attestation_profile),
            self.local_only,
            self.remote_support,
            self.canonical_hash(),
        )
    }
}

fn decode_feature_declaration_header(
    header: &BTreeMap<String, CanonicalValue>,
) -> Result<FeatureDeclarationSchema, DecodeError> {
    let schema_id = map_required_text(header, "schema_id")?;
    let Some(schema) = FeatureDeclarationSchema::from_schema_id(schema_id) else {
        return Err(DecodeError::SchemaIdMismatch {
            expected: FEATURE_DECLARATION_ACCEPTED_SCHEMA_IDS,
            actual: schema_id.to_string(),
        });
    };

    decode_artifact_header(header, ArtifactKind::FeatureDeclaration, schema.schema_id())?;

    Ok(schema)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceArtifact {
    pub header: ArtifactHeader,
    pub subject_name: String,
    pub workspace_root: String,
    pub generator: String,
    pub source_inputs: Vec<String>,
    pub feature_declaration_hash: Sha384Digest,
}

impl ProvenanceArtifact {
    pub fn prototype_0(
        subject_name: impl Into<String>,
        workspace_root: impl Into<String>,
        feature_declaration_hash: Sha384Digest,
        source_inputs: Vec<String>,
    ) -> Self {
        let mut source_inputs = source_inputs;
        source_inputs.sort();

        Self {
            header: ArtifactHeader::new(
                ArtifactKind::Provenance,
                "strata.provenance.prototype-1.v1",
            ),
            subject_name: subject_name.into(),
            workspace_root: workspace_root.into(),
            generator: "prototype-1.trust-substrate".to_string(),
            source_inputs,
            feature_declaration_hash,
        }
    }

    pub fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            ("header".to_string(), self.header.canonical_value()),
            (
                "feature_declaration_hash".to_string(),
                CanonicalValue::Bytes(self.feature_declaration_hash.as_bytes().to_vec()),
            ),
            (
                "generator".to_string(),
                CanonicalValue::Text(self.generator.clone()),
            ),
            (
                "source_inputs".to_string(),
                CanonicalValue::Array(
                    self.source_inputs
                        .iter()
                        .cloned()
                        .map(CanonicalValue::Text)
                        .collect(),
                ),
            ),
            (
                "subject_name".to_string(),
                CanonicalValue::Text(self.subject_name.clone()),
            ),
            (
                "workspace_root".to_string(),
                CanonicalValue::Text(self.workspace_root.clone()),
            ),
        ]))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_value().encode_scbor()
    }

    pub fn canonical_hash(&self) -> Sha384Digest {
        sha384_digest(&self.canonical_bytes())
    }

    pub fn decode_canonical_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let value = CanonicalValue::decode_scbor(bytes)?;
        let map = value.as_map()?;
        let header = decode_artifact_header(
            map_required_map(map, "header")?,
            ArtifactKind::Provenance,
            "strata.provenance.prototype-1.v1",
        )?;

        let feature_declaration_hash = map_required_digest(map, "feature_declaration_hash")?;
        let source_inputs = map_required_array(map, "source_inputs")?
            .iter()
            .map(CanonicalValue::as_text)
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(str::to_string)
            .collect();

        Ok(Self {
            header,
            subject_name: map_required_text(map, "subject_name")?.to_string(),
            workspace_root: map_required_text(map, "workspace_root")?.to_string(),
            generator: map_required_text(map, "generator")?.to_string(),
            source_inputs,
            feature_declaration_hash,
        })
    }

    pub fn informational_json(&self) -> String {
        let source_inputs = self
            .source_inputs
            .iter()
            .map(|input| format!("    \"{}\"", json_escape(input)))
            .collect::<Vec<_>>()
            .join(",\n");

        format!(
            "{{\n  \"schema_id\": \"{}\",\n  \"kind\": \"{}\",\n  \"hash_subject_format\": \"{}\",\n  \"subject_name\": \"{}\",\n  \"workspace_root\": \"{}\",\n  \"generator\": \"{}\",\n  \"source_inputs\": [\n{}\n  ],\n  \"feature_declaration_hash\": \"{}\",\n  \"canonical_hash_sha384\": \"{}\"\n}}\n",
            self.header.schema_id,
            self.header.kind.as_str(),
            self.header.hash_subject_format.as_str(),
            json_escape(&self.subject_name),
            json_escape(&self.workspace_root),
            json_escape(&self.generator),
            source_inputs,
            self.feature_declaration_hash,
            self.canonical_hash(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactDigest {
    pub name: String,
    pub hash: Sha384Digest,
}

impl ArtifactDigest {
    pub fn new(name: impl Into<String>, hash: Sha384Digest) -> Self {
        Self {
            name: name.into(),
            hash,
        }
    }

    fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            (
                "hash".to_string(),
                CanonicalValue::Bytes(self.hash.as_bytes().to_vec()),
            ),
            ("name".to_string(), CanonicalValue::Text(self.name.clone())),
        ]))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullTargetProvenanceMaterials {
    pub package_id: String,
    pub lockfile_hash: Sha384Digest,
    pub resolver_input_hash: Sha384Digest,
    pub compiler_id: String,
    pub backend_id: String,
    pub target_cfg_hash: Sha384Digest,
    pub build_env_hash: Sha384Digest,
    pub build_recipe_hash: Sha384Digest,
    pub source_inputs: Vec<ArtifactDigest>,
    pub output_artifact_hashes: Vec<Sha384Digest>,
    pub semantic_manifest_hash: Sha384Digest,
    pub authority_manifest_hash: Sha384Digest,
    pub protocol_manifest_hash: Sha384Digest,
    pub unsafe_audit_hash: Sha384Digest,
    pub assurance_summary_hash: Sha384Digest,
    pub assurance_realization_hash: Sha384Digest,
    pub trust_policy_payload_hashes: Vec<Sha384Digest>,
    pub trust_policy_signed_hashes: Vec<Sha384Digest>,
    pub build_policy_payload_hashes: Vec<Sha384Digest>,
    pub build_policy_signed_hashes: Vec<Sha384Digest>,
    pub component_composition_hashes: Vec<Sha384Digest>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullTargetProvenanceArtifact {
    pub header: ArtifactHeader,
    pub source_root_hash: Sha384Digest,
    pub package_id: String,
    pub lockfile_hash: Sha384Digest,
    pub resolver_input_hash: Sha384Digest,
    pub compiler_id: String,
    pub backend_id: String,
    pub target_cfg_hash: Sha384Digest,
    pub build_env_hash: Sha384Digest,
    pub build_recipe_hash: Sha384Digest,
    pub source_inputs: Vec<ArtifactDigest>,
    pub output_artifact_hashes: Vec<Sha384Digest>,
    pub semantic_manifest_hash: Sha384Digest,
    pub authority_manifest_hash: Sha384Digest,
    pub protocol_manifest_hash: Sha384Digest,
    pub unsafe_audit_hash: Sha384Digest,
    pub assurance_summary_hash: Sha384Digest,
    pub assurance_realization_hash: Sha384Digest,
    pub trust_policy_payload_hashes: Vec<Sha384Digest>,
    pub trust_policy_signed_hashes: Vec<Sha384Digest>,
    pub build_policy_payload_hashes: Vec<Sha384Digest>,
    pub build_policy_signed_hashes: Vec<Sha384Digest>,
    pub component_composition_hashes: Vec<Sha384Digest>,
}

impl FullTargetProvenanceArtifact {
    pub fn new(materials: FullTargetProvenanceMaterials) -> Self {
        let mut source_inputs = materials.source_inputs;
        source_inputs.sort_by(|left, right| left.name.cmp(&right.name));
        let source_root_hash = sha384_digest(
            &CanonicalValue::Array(
                source_inputs
                    .iter()
                    .map(ArtifactDigest::canonical_value)
                    .collect(),
            )
            .encode_scbor(),
        );

        Self {
            header: ArtifactHeader::new(ArtifactKind::Provenance, FULL_TARGET_PROVENANCE_SCHEMA_ID),
            source_root_hash,
            package_id: materials.package_id,
            lockfile_hash: materials.lockfile_hash,
            resolver_input_hash: materials.resolver_input_hash,
            compiler_id: materials.compiler_id,
            backend_id: materials.backend_id,
            target_cfg_hash: materials.target_cfg_hash,
            build_env_hash: materials.build_env_hash,
            build_recipe_hash: materials.build_recipe_hash,
            source_inputs,
            output_artifact_hashes: sorted_digests(materials.output_artifact_hashes),
            semantic_manifest_hash: materials.semantic_manifest_hash,
            authority_manifest_hash: materials.authority_manifest_hash,
            protocol_manifest_hash: materials.protocol_manifest_hash,
            unsafe_audit_hash: materials.unsafe_audit_hash,
            assurance_summary_hash: materials.assurance_summary_hash,
            assurance_realization_hash: materials.assurance_realization_hash,
            trust_policy_payload_hashes: sorted_digests(materials.trust_policy_payload_hashes),
            trust_policy_signed_hashes: sorted_digests(materials.trust_policy_signed_hashes),
            build_policy_payload_hashes: sorted_digests(materials.build_policy_payload_hashes),
            build_policy_signed_hashes: sorted_digests(materials.build_policy_signed_hashes),
            component_composition_hashes: sorted_digests(materials.component_composition_hashes),
        }
    }

    pub fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            ("header".to_string(), self.header.canonical_value()),
            (
                "assurance_realization_hash".to_string(),
                digest_value(self.assurance_realization_hash),
            ),
            (
                "assurance_summary_hash".to_string(),
                digest_value(self.assurance_summary_hash),
            ),
            (
                "authority_manifest_hash".to_string(),
                digest_value(self.authority_manifest_hash),
            ),
            (
                "backend_id".to_string(),
                CanonicalValue::Text(self.backend_id.clone()),
            ),
            (
                "build_env_hash".to_string(),
                digest_value(self.build_env_hash),
            ),
            (
                "build_policy_payload_hashes".to_string(),
                digest_array_value(&self.build_policy_payload_hashes),
            ),
            (
                "build_policy_signed_hashes".to_string(),
                digest_array_value(&self.build_policy_signed_hashes),
            ),
            (
                "build_recipe_hash".to_string(),
                digest_value(self.build_recipe_hash),
            ),
            (
                "compiler_id".to_string(),
                CanonicalValue::Text(self.compiler_id.clone()),
            ),
            (
                "component_composition_hashes".to_string(),
                digest_array_value(&self.component_composition_hashes),
            ),
            (
                "lockfile_hash".to_string(),
                digest_value(self.lockfile_hash),
            ),
            (
                "output_artifact_hashes".to_string(),
                digest_array_value(&self.output_artifact_hashes),
            ),
            (
                "package_id".to_string(),
                CanonicalValue::Text(self.package_id.clone()),
            ),
            (
                "protocol_manifest_hash".to_string(),
                digest_value(self.protocol_manifest_hash),
            ),
            (
                "resolver_input_hash".to_string(),
                digest_value(self.resolver_input_hash),
            ),
            (
                "semantic_manifest_hash".to_string(),
                digest_value(self.semantic_manifest_hash),
            ),
            (
                "source_inputs".to_string(),
                CanonicalValue::Array(
                    self.source_inputs
                        .iter()
                        .map(ArtifactDigest::canonical_value)
                        .collect(),
                ),
            ),
            (
                "source_root_hash".to_string(),
                digest_value(self.source_root_hash),
            ),
            (
                "target_cfg_hash".to_string(),
                digest_value(self.target_cfg_hash),
            ),
            (
                "unsafe_audit_hash".to_string(),
                digest_value(self.unsafe_audit_hash),
            ),
            (
                "trust_policy_payload_hashes".to_string(),
                digest_array_value(&self.trust_policy_payload_hashes),
            ),
            (
                "trust_policy_signed_hashes".to_string(),
                digest_array_value(&self.trust_policy_signed_hashes),
            ),
        ]))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_value().encode_scbor()
    }

    pub fn canonical_hash(&self) -> Sha384Digest {
        sha384_digest(&self.canonical_bytes())
    }

    pub fn signed_hash(&self) -> Sha384Digest {
        signed_reference_hash(
            FULL_TARGET_PROVENANCE_SCHEMA_ID,
            "full-target-provenance-key",
            self.canonical_hash(),
        )
    }

    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"{}\",\n  \"kind\": \"{}\",\n  \"hash_subject_format\": \"{}\",\n  \"source_root_hash\": \"{}\",\n  \"package_id\": \"{}\",\n  \"lockfile_hash\": \"{}\",\n  \"resolver_input_hash\": \"{}\",\n  \"compiler_id\": \"{}\",\n  \"backend_id\": \"{}\",\n  \"target_cfg_hash\": \"{}\",\n  \"build_env_hash\": \"{}\",\n  \"build_recipe_hash\": \"{}\",\n  \"source_inputs\": {},\n  \"output_artifact_hashes\": {},\n  \"semantic_manifest_hash\": \"{}\",\n  \"authority_manifest_hash\": \"{}\",\n  \"protocol_manifest_hash\": \"{}\",\n  \"unsafe_audit_hash\": \"{}\",\n  \"assurance_summary_hash\": \"{}\",\n  \"assurance_realization_hash\": \"{}\",\n  \"trust_policy_payload_hashes\": {},\n  \"trust_policy_signed_hashes\": {},\n  \"build_policy_payload_hashes\": {},\n  \"build_policy_signed_hashes\": {},\n  \"component_composition_hashes\": {},\n  \"provenance_payload_hash\": \"{}\",\n  \"provenance_signed_hash\": \"{}\",\n  \"canonical_hash_sha384\": \"{}\"\n}}\n",
            self.header.schema_id,
            self.header.kind.as_str(),
            self.header.hash_subject_format.as_str(),
            self.source_root_hash,
            json_escape(&self.package_id),
            self.lockfile_hash,
            self.resolver_input_hash,
            json_escape(&self.compiler_id),
            json_escape(&self.backend_id),
            self.target_cfg_hash,
            self.build_env_hash,
            self.build_recipe_hash,
            json_artifact_digest_array(&self.source_inputs),
            json_digest_array(&self.output_artifact_hashes),
            self.semantic_manifest_hash,
            self.authority_manifest_hash,
            self.protocol_manifest_hash,
            self.unsafe_audit_hash,
            self.assurance_summary_hash,
            self.assurance_realization_hash,
            json_digest_array(&self.trust_policy_payload_hashes),
            json_digest_array(&self.trust_policy_signed_hashes),
            json_digest_array(&self.build_policy_payload_hashes),
            json_digest_array(&self.build_policy_signed_hashes),
            json_digest_array(&self.component_composition_hashes),
            self.canonical_hash(),
            self.signed_hash(),
            self.canonical_hash(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureEntry {
    pub profile_id: String,
    pub key_id: String,
    pub signed_object_hash: Sha384Digest,
}

impl SignatureEntry {
    fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            (
                "key_id".to_string(),
                CanonicalValue::Text(self.key_id.clone()),
            ),
            (
                "profile_id".to_string(),
                CanonicalValue::Text(self.profile_id.clone()),
            ),
            (
                "signed_object_hash".to_string(),
                digest_value(self.signed_object_hash),
            ),
        ]))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullTargetAttestationMaterials {
    pub provenance_payload_hash: Sha384Digest,
    pub provenance_signed_hash: Sha384Digest,
    pub semantic_manifest_hash: Sha384Digest,
    pub authority_manifest_hash: Sha384Digest,
    pub protocol_manifest_hash: Sha384Digest,
    pub unsafe_audit_hash: Sha384Digest,
    pub assurance_summary_hash: Sha384Digest,
    pub assurance_realization_hash: Sha384Digest,
    pub required_companion_artifacts: Vec<String>,
    pub companion_artifact_hashes: Vec<ArtifactDigest>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullTargetAttestationBundle {
    pub header: ArtifactHeader,
    pub verification_mode: String,
    pub provenance_payload_hash: Sha384Digest,
    pub provenance_signed_hash: Sha384Digest,
    pub semantic_manifest_hash: Sha384Digest,
    pub authority_manifest_hash: Sha384Digest,
    pub protocol_manifest_hash: Sha384Digest,
    pub unsafe_audit_hash: Sha384Digest,
    pub assurance_summary_hash: Sha384Digest,
    pub assurance_realization_hash: Sha384Digest,
    pub required_companion_artifacts: Vec<String>,
    pub companion_artifact_hashes: Vec<ArtifactDigest>,
    pub signatures: Vec<SignatureEntry>,
}

#[derive(Debug, Clone, Copy)]
pub struct FullTargetRecursiveClosureArtifacts<'a> {
    pub provenance_json: &'a str,
    pub attestation_json: &'a str,
    pub publication_json: &'a str,
    pub source_runtime_execution_closure_json: &'a str,
    pub recursive_trust_byte_bindings_json: &'a str,
    pub closure_root_json: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FullTargetClosureVerificationError {
    Attestation(AttestationVerificationError),
    AttestationArtifactMismatch,
    RecursiveTrustByteBindingsMismatch,
    ClosureRootMismatch,
}

impl From<AttestationVerificationError> for FullTargetClosureVerificationError {
    fn from(error: AttestationVerificationError) -> Self {
        Self::Attestation(error)
    }
}

impl FullTargetClosureVerificationError {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Attestation(error) => error.kind(),
            Self::AttestationArtifactMismatch => "attestation_artifact_mismatch",
            Self::RecursiveTrustByteBindingsMismatch => "recursive_trust_byte_bindings_mismatch",
            Self::ClosureRootMismatch => "closure_root_mismatch",
        }
    }
}

impl FullTargetAttestationBundle {
    pub fn reference_bundle(materials: FullTargetAttestationMaterials) -> Self {
        let mut required_companion_artifacts = materials.required_companion_artifacts;
        required_companion_artifacts.sort();
        required_companion_artifacts.dedup();
        let mut companion_artifact_hashes = materials.companion_artifact_hashes;
        companion_artifact_hashes.sort_by(|left, right| left.name.cmp(&right.name));
        companion_artifact_hashes.dedup_by(|left, right| left.name == right.name);

        let mut bundle = Self {
            header: ArtifactHeader::new(
                ArtifactKind::AttestationBundle,
                FULL_TARGET_ATTESTATION_SCHEMA_ID,
            ),
            verification_mode: "reference_bundle".to_string(),
            provenance_payload_hash: materials.provenance_payload_hash,
            provenance_signed_hash: materials.provenance_signed_hash,
            semantic_manifest_hash: materials.semantic_manifest_hash,
            authority_manifest_hash: materials.authority_manifest_hash,
            protocol_manifest_hash: materials.protocol_manifest_hash,
            unsafe_audit_hash: materials.unsafe_audit_hash,
            assurance_summary_hash: materials.assurance_summary_hash,
            assurance_realization_hash: materials.assurance_realization_hash,
            required_companion_artifacts,
            companion_artifact_hashes,
            signatures: Vec::new(),
        };
        let payload_hash = bundle.payload_hash();
        bundle.signatures.push(SignatureEntry {
            profile_id: FULL_TARGET_SIGNATURE_PROFILE.to_string(),
            key_id: "full-target-attestation-key".to_string(),
            signed_object_hash: payload_hash,
        });
        bundle
    }

    fn payload_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            ("header".to_string(), self.header.canonical_value()),
            (
                "assurance_realization_hash".to_string(),
                digest_value(self.assurance_realization_hash),
            ),
            (
                "assurance_summary_hash".to_string(),
                digest_value(self.assurance_summary_hash),
            ),
            (
                "authority_manifest_hash".to_string(),
                digest_value(self.authority_manifest_hash),
            ),
            (
                "companion_artifact_hashes".to_string(),
                CanonicalValue::Array(
                    self.companion_artifact_hashes
                        .iter()
                        .map(ArtifactDigest::canonical_value)
                        .collect(),
                ),
            ),
            (
                "protocol_manifest_hash".to_string(),
                digest_value(self.protocol_manifest_hash),
            ),
            (
                "provenance_payload_hash".to_string(),
                digest_value(self.provenance_payload_hash),
            ),
            (
                "provenance_signed_hash".to_string(),
                digest_value(self.provenance_signed_hash),
            ),
            (
                "required_companion_artifacts".to_string(),
                string_array_value(&self.required_companion_artifacts),
            ),
            (
                "semantic_manifest_hash".to_string(),
                digest_value(self.semantic_manifest_hash),
            ),
            (
                "unsafe_audit_hash".to_string(),
                digest_value(self.unsafe_audit_hash),
            ),
            (
                "verification_mode".to_string(),
                CanonicalValue::Text(self.verification_mode.clone()),
            ),
        ]))
    }

    pub fn payload_hash(&self) -> Sha384Digest {
        sha384_digest(&self.payload_value().encode_scbor())
    }

    pub fn canonical_value(&self) -> CanonicalValue {
        let CanonicalValue::Map(mut map) = self.payload_value() else {
            unreachable!("attestation payload is always a map")
        };
        map.insert(
            "signatures".to_string(),
            CanonicalValue::Array(
                self.signatures
                    .iter()
                    .map(SignatureEntry::canonical_value)
                    .collect(),
            ),
        );
        CanonicalValue::Map(map)
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_value().encode_scbor()
    }

    pub fn signed_hash(&self) -> Sha384Digest {
        sha384_digest(&self.canonical_bytes())
    }

    pub fn verify(
        &self,
        provenance: &FullTargetProvenanceArtifact,
    ) -> Result<(), AttestationVerificationError> {
        self.verify_reference_bundle_shape(provenance)?;
        if provenance.package_id == "strata.full-target" {
            return Err(AttestationVerificationError::MissingCompanionArtifactHash(
                "full_target_recursive_closure_artifacts".to_string(),
            ));
        }
        Ok(())
    }

    fn verify_reference_bundle_shape(
        &self,
        provenance: &FullTargetProvenanceArtifact,
    ) -> Result<(), AttestationVerificationError> {
        if self.header.schema_id != FULL_TARGET_ATTESTATION_SCHEMA_ID {
            return Err(AttestationVerificationError::UnknownSchemaId(
                self.header.schema_id.clone(),
            ));
        }
        if self.verification_mode != "reference_bundle" {
            return Err(AttestationVerificationError::UnsupportedVerificationMode(
                self.verification_mode.clone(),
            ));
        }
        let actual_provenance_payload_hash = provenance.canonical_hash();
        if self.provenance_payload_hash != actual_provenance_payload_hash {
            return Err(AttestationVerificationError::ProvenanceHashMismatch {
                expected: self.provenance_payload_hash,
                actual: actual_provenance_payload_hash,
            });
        }
        let actual_provenance_signed_hash = provenance.signed_hash();
        if self.provenance_signed_hash != actual_provenance_signed_hash {
            return Err(AttestationVerificationError::SignatureHashMismatch {
                expected: self.provenance_signed_hash,
                actual: actual_provenance_signed_hash,
            });
        }
        for (artifact, expected, actual) in [
            (
                "semantic_manifest",
                provenance.semantic_manifest_hash,
                self.semantic_manifest_hash,
            ),
            (
                "authority_manifest",
                provenance.authority_manifest_hash,
                self.authority_manifest_hash,
            ),
            (
                "protocol_manifest",
                provenance.protocol_manifest_hash,
                self.protocol_manifest_hash,
            ),
            (
                "unsafe_audit",
                provenance.unsafe_audit_hash,
                self.unsafe_audit_hash,
            ),
            (
                "assurance_summary",
                provenance.assurance_summary_hash,
                self.assurance_summary_hash,
            ),
            (
                "assurance_realization",
                provenance.assurance_realization_hash,
                self.assurance_realization_hash,
            ),
        ] {
            if expected != actual {
                return Err(
                    AttestationVerificationError::CompanionArtifactHashMismatch {
                        artifact: artifact.to_string(),
                        expected,
                        actual,
                    },
                );
            }
        }
        if self.signatures.is_empty() {
            return Err(AttestationVerificationError::MissingSignature);
        }
        let payload_hash = self.payload_hash();
        for signature in &self.signatures {
            if signature.profile_id != FULL_TARGET_SIGNATURE_PROFILE {
                return Err(AttestationVerificationError::UnsupportedVerificationMode(
                    signature.profile_id.clone(),
                ));
            }
            if signature.signed_object_hash != payload_hash {
                return Err(AttestationVerificationError::SignatureHashMismatch {
                    expected: payload_hash,
                    actual: signature.signed_object_hash,
                });
            }
        }
        for required in required_full_target_companion_artifacts(provenance) {
            if !self
                .required_companion_artifacts
                .iter()
                .any(|artifact| artifact == *required)
            {
                return Err(AttestationVerificationError::MissingCompanionArtifact(
                    (*required).to_string(),
                ));
            }
        }
        if provenance.package_id == "strata.full-target"
            && self.companion_artifact_hashes.is_empty()
        {
            return Err(AttestationVerificationError::MissingCompanionArtifactHash(
                "full_target_companion_artifacts".to_string(),
            ));
        }
        if provenance.package_id == "strata.full-target" {
            for required_hash in [
                "source_runtime_execution",
                "source_runtime_execution_closure",
            ] {
                if !self
                    .companion_artifact_hashes
                    .iter()
                    .any(|digest| digest.name == required_hash)
                {
                    return Err(AttestationVerificationError::MissingCompanionArtifactHash(
                        required_hash.to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    fn verify_expected_companion_artifact_hashes(
        &self,
        expected_companion_hashes: &[ArtifactDigest],
    ) -> Result<(), AttestationVerificationError> {
        for expected in expected_companion_hashes {
            let Some(actual) = self
                .companion_artifact_hashes
                .iter()
                .find(|digest| digest.name == expected.name)
            else {
                return Err(AttestationVerificationError::MissingCompanionArtifactHash(
                    expected.name.clone(),
                ));
            };
            if actual.hash != expected.hash {
                return Err(
                    AttestationVerificationError::CompanionArtifactHashMismatch {
                        artifact: expected.name.clone(),
                        expected: actual.hash,
                        actual: expected.hash,
                    },
                );
            }
        }
        Ok(())
    }

    pub fn verify_with_companion_artifact_hashes(
        &self,
        provenance: &FullTargetProvenanceArtifact,
        expected_companion_hashes: &[ArtifactDigest],
    ) -> Result<(), AttestationVerificationError> {
        self.verify_reference_bundle_shape(provenance)?;
        self.verify_expected_companion_artifact_hashes(expected_companion_hashes)?;
        if provenance.package_id == "strata.full-target" {
            return Err(AttestationVerificationError::MissingCompanionArtifactHash(
                "full_target_recursive_closure_artifacts".to_string(),
            ));
        }
        Ok(())
    }

    pub fn verify_with_full_target_closure_artifacts(
        &self,
        provenance: &FullTargetProvenanceArtifact,
        expected_companion_hashes: &[ArtifactDigest],
        closure_artifacts: &FullTargetRecursiveClosureArtifacts<'_>,
    ) -> Result<(), FullTargetClosureVerificationError> {
        self.verify_reference_bundle_shape(provenance)?;
        self.verify_expected_companion_artifact_hashes(expected_companion_hashes)?;
        if closure_artifacts.attestation_json != self.informational_json() {
            return Err(FullTargetClosureVerificationError::AttestationArtifactMismatch);
        }
        if closure_artifacts.recursive_trust_byte_bindings_json
            != full_target_recursive_trust_byte_bindings_json(closure_artifacts)
        {
            return Err(FullTargetClosureVerificationError::RecursiveTrustByteBindingsMismatch);
        }
        if closure_artifacts.closure_root_json != full_target_closure_root_json(closure_artifacts) {
            return Err(FullTargetClosureVerificationError::ClosureRootMismatch);
        }
        Ok(())
    }

    pub fn informational_json(&self) -> String {
        let signatures = self
            .signatures
            .iter()
            .map(|signature| {
                format!(
                    "    {{\"profile_id\": \"{}\", \"key_id\": \"{}\", \"signed_object_hash\": \"{}\"}}",
                    json_escape(&signature.profile_id),
                    json_escape(&signature.key_id),
                    signature.signed_object_hash,
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");
        format!(
            "{{\n  \"schema_id\": \"{}\",\n  \"kind\": \"{}\",\n  \"hash_subject_format\": \"{}\",\n  \"verification_mode\": \"{}\",\n  \"provenance_payload_hash\": \"{}\",\n  \"provenance_signed_hash\": \"{}\",\n  \"semantic_manifest_hash\": \"{}\",\n  \"authority_manifest_hash\": \"{}\",\n  \"protocol_manifest_hash\": \"{}\",\n  \"unsafe_audit_hash\": \"{}\",\n  \"assurance_summary_hash\": \"{}\",\n  \"assurance_realization_hash\": \"{}\",\n  \"required_companion_artifacts\": {},\n  \"companion_artifact_hashes\": {},\n  \"signatures\": [\n{}\n  ],\n  \"attestation_payload_hash\": \"{}\",\n  \"attestation_signed_hash\": \"{}\",\n  \"canonical_hash_sha384\": \"{}\"\n}}\n",
            self.header.schema_id,
            self.header.kind.as_str(),
            self.header.hash_subject_format.as_str(),
            json_escape(&self.verification_mode),
            self.provenance_payload_hash,
            self.provenance_signed_hash,
            self.semantic_manifest_hash,
            self.authority_manifest_hash,
            self.protocol_manifest_hash,
            self.unsafe_audit_hash,
            self.assurance_summary_hash,
            self.assurance_realization_hash,
            json_string_array(&self.required_companion_artifacts),
            json_artifact_digest_array(&self.companion_artifact_hashes),
            signatures,
            self.payload_hash(),
            self.signed_hash(),
            self.signed_hash(),
        )
    }
}

fn required_full_target_companion_artifacts(
    provenance: &FullTargetProvenanceArtifact,
) -> &'static [&'static str] {
    if provenance.package_id == "strata.full-target" {
        &[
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
    } else {
        &[
            "authority_manifest",
            "provenance",
            "protocol_manifest",
            "semantic_manifest",
        ]
    }
}

fn full_target_closure_output_record_hash(relative_path: &str, contents: &str) -> Sha384Digest {
    sha384_digest(
        &CanonicalValue::Map(BTreeMap::from([
            (
                "contents_hash".to_string(),
                CanonicalValue::Bytes(sha384_digest(contents.as_bytes()).as_bytes().to_vec()),
            ),
            (
                "path".to_string(),
                CanonicalValue::Text(relative_path.to_string()),
            ),
        ]))
        .encode_scbor(),
    )
}

fn full_target_recursive_trust_byte_bindings_json(
    artifacts: &FullTargetRecursiveClosureArtifacts<'_>,
) -> String {
    let entries = [
        (
            "milestones/artifacts/full-target-7/provenance.json",
            "provenance",
            artifacts.provenance_json,
        ),
        (
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            "attestation_bundle",
            artifacts.attestation_json,
        ),
        (
            "milestones/artifacts/full-target-7/publication.json",
            "publication_bundle",
            artifacts.publication_json,
        ),
        (
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            "source_runtime_execution_closure",
            artifacts.source_runtime_execution_closure_json,
        ),
    ]
    .into_iter()
    .map(|(path, name, contents)| {
        format!(
            "    {{\"artifact\":\"{}\",\"path\":\"{}\",\"emitted_json_hash\":\"{}\",\"output_record_hash\":\"{}\"}}",
            json_escape(name),
            json_escape(path),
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

fn full_target_closure_root_payload_hash(
    artifacts: &FullTargetRecursiveClosureArtifacts<'_>,
) -> Sha384Digest {
    let artifact_values = [
        (
            "provenance",
            "milestones/artifacts/full-target-7/provenance.json",
            artifacts.provenance_json,
        ),
        (
            "attestation_bundle",
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            artifacts.attestation_json,
        ),
        (
            "publication_bundle",
            "milestones/artifacts/full-target-7/publication.json",
            artifacts.publication_json,
        ),
        (
            "source_runtime_execution_closure",
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            artifacts.source_runtime_execution_closure_json,
        ),
        (
            "recursive_trust_byte_bindings",
            "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
            artifacts.recursive_trust_byte_bindings_json,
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

fn full_target_closure_root_json(artifacts: &FullTargetRecursiveClosureArtifacts<'_>) -> String {
    let entries = [
        (
            "milestones/artifacts/full-target-7/provenance.json",
            "provenance",
            artifacts.provenance_json,
        ),
        (
            "milestones/artifacts/full-target-7/attestation.bundle.json",
            "attestation_bundle",
            artifacts.attestation_json,
        ),
        (
            "milestones/artifacts/full-target-7/publication.json",
            "publication_bundle",
            artifacts.publication_json,
        ),
        (
            "milestones/artifacts/full-target-7/source-runtime-execution-closure.json",
            "source_runtime_execution_closure",
            artifacts.source_runtime_execution_closure_json,
        ),
        (
            "milestones/artifacts/full-target-7/recursive-trust-byte-bindings.json",
            "recursive_trust_byte_bindings",
            artifacts.recursive_trust_byte_bindings_json,
        ),
    ]
    .into_iter()
    .map(|(path, name, contents)| {
        format!(
            "    {{\"artifact\":\"{}\",\"path\":\"{}\",\"emitted_json_hash\":\"{}\",\"output_record_hash\":\"{}\"}}",
            json_escape(name),
            json_escape(path),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationProfile {
    PrototypeIntegritySha384V1,
    FullTargetReferenceBundleSha384V1,
}

impl VerificationProfile {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PrototypeIntegritySha384V1 => "prototype.integrity.sha384.v1",
            Self::FullTargetReferenceBundleSha384V1 => FULL_TARGET_SIGNATURE_PROFILE,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestationBundle {
    pub header: ArtifactHeader,
    pub verification_profile: VerificationProfile,
    pub payload_hash: Sha384Digest,
    pub provenance_hash: Sha384Digest,
    pub binding_hash: Sha384Digest,
}

impl AttestationBundle {
    pub fn prototype_integrity(payload_hash: Sha384Digest, provenance_hash: Sha384Digest) -> Self {
        let header = ArtifactHeader::new(
            ArtifactKind::AttestationBundle,
            "strata.attestation_bundle.prototype-1.v1",
        );
        let verification_profile = VerificationProfile::PrototypeIntegritySha384V1;
        let binding_hash = sha384_digest(
            &CanonicalValue::Map(BTreeMap::from([
                ("header".to_string(), header.canonical_value()),
                (
                    "payload_hash".to_string(),
                    CanonicalValue::Bytes(payload_hash.as_bytes().to_vec()),
                ),
                (
                    "provenance_hash".to_string(),
                    CanonicalValue::Bytes(provenance_hash.as_bytes().to_vec()),
                ),
                (
                    "verification_profile".to_string(),
                    CanonicalValue::Text(verification_profile.as_str().to_string()),
                ),
            ]))
            .encode_scbor(),
        );

        Self {
            header,
            verification_profile,
            payload_hash,
            provenance_hash,
            binding_hash,
        }
    }

    pub fn canonical_value(&self) -> CanonicalValue {
        CanonicalValue::Map(BTreeMap::from([
            (
                "binding_hash".to_string(),
                CanonicalValue::Bytes(self.binding_hash.as_bytes().to_vec()),
            ),
            ("header".to_string(), self.header.canonical_value()),
            (
                "payload_hash".to_string(),
                CanonicalValue::Bytes(self.payload_hash.as_bytes().to_vec()),
            ),
            (
                "provenance_hash".to_string(),
                CanonicalValue::Bytes(self.provenance_hash.as_bytes().to_vec()),
            ),
            (
                "verification_profile".to_string(),
                CanonicalValue::Text(self.verification_profile.as_str().to_string()),
            ),
        ]))
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_value().encode_scbor()
    }

    pub fn verify(
        &self,
        payload_bytes: &[u8],
        provenance: Option<&ProvenanceArtifact>,
    ) -> Result<(), AttestationVerificationError> {
        if self.header.schema_id != "strata.attestation_bundle.prototype-1.v1" {
            return Err(AttestationVerificationError::UnknownSchemaId(
                self.header.schema_id.clone(),
            ));
        }

        let provenance = provenance.ok_or(AttestationVerificationError::MissingProvenance)?;
        let actual_payload_hash = sha384_digest(payload_bytes);
        if actual_payload_hash != self.payload_hash {
            return Err(AttestationVerificationError::PayloadHashMismatch {
                expected: self.payload_hash,
                actual: actual_payload_hash,
            });
        }

        let actual_provenance_hash = provenance.canonical_hash();
        if actual_provenance_hash != self.provenance_hash {
            return Err(AttestationVerificationError::ProvenanceHashMismatch {
                expected: self.provenance_hash,
                actual: actual_provenance_hash,
            });
        }

        let expected_binding =
            AttestationBundle::prototype_integrity(self.payload_hash, self.provenance_hash)
                .binding_hash;

        if expected_binding != self.binding_hash {
            return Err(AttestationVerificationError::BindingHashMismatch {
                expected: expected_binding,
                actual: self.binding_hash,
            });
        }

        Ok(())
    }

    pub fn decode_canonical_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let value = CanonicalValue::decode_scbor(bytes)?;
        let map = value.as_map()?;
        let header = decode_artifact_header(
            map_required_map(map, "header")?,
            ArtifactKind::AttestationBundle,
            "strata.attestation_bundle.prototype-1.v1",
        )?;

        let verification_profile = match map_required_text(map, "verification_profile")? {
            "prototype.integrity.sha384.v1" => VerificationProfile::PrototypeIntegritySha384V1,
            other => {
                return Err(DecodeError::UnsupportedVerificationProfile(
                    other.to_string(),
                ));
            }
        };

        Ok(Self {
            header,
            verification_profile,
            payload_hash: map_required_digest(map, "payload_hash")?,
            provenance_hash: map_required_digest(map, "provenance_hash")?,
            binding_hash: map_required_digest(map, "binding_hash")?,
        })
    }

    pub fn informational_json(&self) -> String {
        format!(
            "{{\n  \"schema_id\": \"{}\",\n  \"kind\": \"{}\",\n  \"hash_subject_format\": \"{}\",\n  \"verification_profile\": \"{}\",\n  \"payload_hash\": \"{}\",\n  \"provenance_hash\": \"{}\",\n  \"binding_hash\": \"{}\",\n  \"canonical_hash_sha384\": \"{}\"\n}}\n",
            self.header.schema_id,
            self.header.kind.as_str(),
            self.header.hash_subject_format.as_str(),
            self.verification_profile.as_str(),
            self.payload_hash,
            self.provenance_hash,
            self.binding_hash,
            sha384_digest(&self.canonical_bytes()),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttestationVerificationError {
    UnknownSchemaId(String),
    MissingProvenance,
    MissingSignature,
    MissingCompanionArtifact(String),
    MissingCompanionArtifactHash(String),
    UnsupportedVerificationMode(String),
    CompanionArtifactHashMismatch {
        artifact: String,
        expected: Sha384Digest,
        actual: Sha384Digest,
    },
    PayloadHashMismatch {
        expected: Sha384Digest,
        actual: Sha384Digest,
    },
    ProvenanceHashMismatch {
        expected: Sha384Digest,
        actual: Sha384Digest,
    },
    BindingHashMismatch {
        expected: Sha384Digest,
        actual: Sha384Digest,
    },
    SignatureHashMismatch {
        expected: Sha384Digest,
        actual: Sha384Digest,
    },
}

impl AttestationVerificationError {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::UnknownSchemaId(_) => "unknown_schema_id",
            Self::MissingProvenance => "missing_provenance",
            Self::MissingSignature => "missing_signature",
            Self::MissingCompanionArtifact(_) => "missing_companion_artifact",
            Self::MissingCompanionArtifactHash(_) => "missing_companion_artifact_hash",
            Self::UnsupportedVerificationMode(_) => "unsupported_verification_mode",
            Self::CompanionArtifactHashMismatch { .. } => "companion_artifact_hash_mismatch",
            Self::PayloadHashMismatch { .. } => "payload_hash_mismatch",
            Self::ProvenanceHashMismatch { .. } => "provenance_hash_mismatch",
            Self::BindingHashMismatch { .. } => "binding_hash_mismatch",
            Self::SignatureHashMismatch { .. } => "signature_hash_mismatch",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerificationStatus {
    Verified,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationRecord {
    pub verification_profile: VerificationProfile,
    pub status: VerificationStatus,
    pub error_kind: Option<String>,
}

impl VerificationRecord {
    pub fn from_result(
        verification_profile: VerificationProfile,
        result: Result<(), AttestationVerificationError>,
    ) -> Self {
        match result {
            Ok(()) => Self {
                verification_profile,
                status: VerificationStatus::Verified,
                error_kind: None,
            },
            Err(error) => Self {
                verification_profile,
                status: VerificationStatus::Rejected,
                error_kind: Some(error.kind().to_string()),
            },
        }
    }

    pub fn informational_json(&self) -> String {
        match &self.error_kind {
            Some(error_kind) => format!(
                "{{\n  \"verification_profile\": \"{}\",\n  \"status\": \"rejected\",\n  \"error_kind\": \"{}\"\n}}\n",
                self.verification_profile.as_str(),
                json_escape(error_kind),
            ),
            None => format!(
                "{{\n  \"verification_profile\": \"{}\",\n  \"status\": \"verified\"\n}}\n",
                self.verification_profile.as_str(),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    UnexpectedEof,
    TrailingBytes,
    UnsupportedMajorType(u8),
    UnsupportedAdditionalInfo(u8),
    InvalidUtf8(String),
    ExpectedMap,
    ExpectedArray,
    ExpectedText,
    ExpectedBool,
    ExpectedBytes,
    MissingField(&'static str),
    DigestLengthMismatch {
        expected: usize,
        actual: usize,
    },
    SchemaIdMismatch {
        expected: &'static str,
        actual: String,
    },
    ArtifactKindMismatch {
        expected: &'static str,
        actual: String,
    },
    HashSubjectFormatMismatch {
        expected: &'static str,
        actual: String,
    },
    DuplicateMapKey(String),
    UnsupportedVerificationProfile(String),
}

pub fn sha384_digest(bytes: &[u8]) -> Sha384Digest {
    let mut hash = Sha512State::new_sha384();
    hash.update(bytes);
    hash.finalize_sha384()
}

pub fn typehash_for_descriptor(type_descriptor: &str) -> Sha384Digest {
    sha384_digest(
        &CanonicalValue::Map(BTreeMap::from([(
            "type_descriptor".to_string(),
            CanonicalValue::Text(type_descriptor.to_string()),
        )]))
        .encode_scbor(),
    )
}

pub fn signed_reference_hash(
    schema_id: &str,
    key_id: &str,
    payload_hash: Sha384Digest,
) -> Sha384Digest {
    sha384_digest(
        &CanonicalValue::Map(BTreeMap::from([
            (
                "key_id".to_string(),
                CanonicalValue::Text(key_id.to_string()),
            ),
            ("payload_hash".to_string(), digest_value(payload_hash)),
            (
                "signature_profile".to_string(),
                CanonicalValue::Text(FULL_TARGET_SIGNATURE_PROFILE.to_string()),
            ),
            (
                "signed_schema_id".to_string(),
                CanonicalValue::Text(schema_id.to_string()),
            ),
        ]))
        .encode_scbor(),
    )
}

fn encode_value(value: &CanonicalValue, output: &mut Vec<u8>) {
    match value {
        CanonicalValue::Unsigned(number) => encode_major(0, *number, output),
        CanonicalValue::Bytes(bytes) => {
            encode_major(2, bytes.len() as u64, output);
            output.extend_from_slice(bytes);
        }
        CanonicalValue::Text(text) => {
            let encoded = text.as_bytes();
            encode_major(3, encoded.len() as u64, output);
            output.extend_from_slice(encoded);
        }
        CanonicalValue::Array(values) => {
            encode_major(4, values.len() as u64, output);
            for value in values {
                encode_value(value, output);
            }
        }
        CanonicalValue::Map(entries) => {
            let mut encoded_entries = entries
                .iter()
                .map(|(key, value)| {
                    let key_value = CanonicalValue::Text(key.clone());
                    (key_value.encode_scbor(), value.encode_scbor())
                })
                .collect::<Vec<_>>();
            encoded_entries.sort_by(|left, right| left.0.cmp(&right.0));

            encode_major(5, encoded_entries.len() as u64, output);
            for (key, value) in encoded_entries {
                output.extend_from_slice(&key);
                output.extend_from_slice(&value);
            }
        }
        CanonicalValue::Bool(flag) => output.push(if *flag { 0xf5 } else { 0xf4 }),
    }
}

fn decode_value(bytes: &[u8]) -> Result<(CanonicalValue, usize), DecodeError> {
    let first = *bytes.first().ok_or(DecodeError::UnexpectedEof)?;
    let major = first >> 5;
    let additional = first & 0x1f;
    let (argument, argument_len) = decode_argument(additional, &bytes[1..])?;
    let consumed = 1 + argument_len;

    match major {
        0 => Ok((CanonicalValue::Unsigned(argument), consumed)),
        2 => {
            let data = bytes
                .get(consumed..consumed + argument as usize)
                .ok_or(DecodeError::UnexpectedEof)?;
            Ok((
                CanonicalValue::Bytes(data.to_vec()),
                consumed + argument as usize,
            ))
        }
        3 => {
            let data = bytes
                .get(consumed..consumed + argument as usize)
                .ok_or(DecodeError::UnexpectedEof)?;
            let text = String::from_utf8(data.to_vec())
                .map_err(|error| DecodeError::InvalidUtf8(error_to_string(error)))?;
            Ok((CanonicalValue::Text(text), consumed + argument as usize))
        }
        4 => {
            let mut values = Vec::with_capacity(argument as usize);
            let mut offset = consumed;
            for _ in 0..argument {
                let (value, value_len) = decode_value(&bytes[offset..])?;
                values.push(value);
                offset += value_len;
            }
            Ok((CanonicalValue::Array(values), offset))
        }
        5 => {
            let mut entries = BTreeMap::new();
            let mut offset = consumed;
            for _ in 0..argument {
                let (key, key_len) = decode_value(&bytes[offset..])?;
                offset += key_len;
                let (value, value_len) = decode_value(&bytes[offset..])?;
                offset += value_len;
                let key = key.as_text()?.to_string();
                if entries.insert(key.clone(), value).is_some() {
                    return Err(DecodeError::DuplicateMapKey(key));
                }
            }
            Ok((CanonicalValue::Map(entries), offset))
        }
        7 => match additional {
            20 => Ok((CanonicalValue::Bool(false), consumed)),
            21 => Ok((CanonicalValue::Bool(true), consumed)),
            other => Err(DecodeError::UnsupportedAdditionalInfo(other)),
        },
        other => Err(DecodeError::UnsupportedMajorType(other)),
    }
}

fn decode_argument(additional: u8, rest: &[u8]) -> Result<(u64, usize), DecodeError> {
    match additional {
        0..=23 => Ok((additional as u64, 0)),
        24 => Ok((*rest.first().ok_or(DecodeError::UnexpectedEof)? as u64, 1)),
        25 => {
            let slice = rest.get(..2).ok_or(DecodeError::UnexpectedEof)?;
            Ok((
                u16::from_be_bytes(slice.try_into().expect("2 bytes")) as u64,
                2,
            ))
        }
        26 => {
            let slice = rest.get(..4).ok_or(DecodeError::UnexpectedEof)?;
            Ok((
                u32::from_be_bytes(slice.try_into().expect("4 bytes")) as u64,
                4,
            ))
        }
        27 => {
            let slice = rest.get(..8).ok_or(DecodeError::UnexpectedEof)?;
            Ok((u64::from_be_bytes(slice.try_into().expect("8 bytes")), 8))
        }
        other => Err(DecodeError::UnsupportedAdditionalInfo(other)),
    }
}

fn map_required_map<'a>(
    map: &'a BTreeMap<String, CanonicalValue>,
    key: &'static str,
) -> Result<&'a BTreeMap<String, CanonicalValue>, DecodeError> {
    map.get(key).ok_or(DecodeError::MissingField(key))?.as_map()
}

fn decode_artifact_header(
    header: &BTreeMap<String, CanonicalValue>,
    expected_kind: ArtifactKind,
    expected_schema_id: &'static str,
) -> Result<ArtifactHeader, DecodeError> {
    let schema_id = map_required_text(header, "schema_id")?;
    if schema_id != expected_schema_id {
        return Err(DecodeError::SchemaIdMismatch {
            expected: expected_schema_id,
            actual: schema_id.to_string(),
        });
    }

    let kind = map_required_text(header, "kind")?;
    if kind != expected_kind.as_str() {
        return Err(DecodeError::ArtifactKindMismatch {
            expected: expected_kind.as_str(),
            actual: kind.to_string(),
        });
    }

    let hash_subject_format = map_required_text(header, "hash_subject_format")?;
    if hash_subject_format != HashSubjectFormat::ScborV1.as_str() {
        return Err(DecodeError::HashSubjectFormatMismatch {
            expected: HashSubjectFormat::ScborV1.as_str(),
            actual: hash_subject_format.to_string(),
        });
    }

    Ok(ArtifactHeader::new(expected_kind, schema_id.to_string()))
}

fn map_required_array<'a>(
    map: &'a BTreeMap<String, CanonicalValue>,
    key: &'static str,
) -> Result<&'a [CanonicalValue], DecodeError> {
    map.get(key)
        .ok_or(DecodeError::MissingField(key))?
        .as_array()
}

fn map_required_string_array(
    map: &BTreeMap<String, CanonicalValue>,
    key: &'static str,
) -> Result<Vec<String>, DecodeError> {
    map_required_array(map, key)?
        .iter()
        .map(|value| value.as_text().map(str::to_string))
        .collect()
}

fn map_required_text<'a>(
    map: &'a BTreeMap<String, CanonicalValue>,
    key: &'static str,
) -> Result<&'a str, DecodeError> {
    map.get(key)
        .ok_or(DecodeError::MissingField(key))?
        .as_text()
}

fn map_required_bool(
    map: &BTreeMap<String, CanonicalValue>,
    key: &'static str,
) -> Result<bool, DecodeError> {
    map.get(key)
        .ok_or(DecodeError::MissingField(key))?
        .as_bool()
}

fn map_required_digest(
    map: &BTreeMap<String, CanonicalValue>,
    key: &'static str,
) -> Result<Sha384Digest, DecodeError> {
    let bytes = map
        .get(key)
        .ok_or(DecodeError::MissingField(key))?
        .as_bytes()?;
    if bytes.len() != 48 {
        return Err(DecodeError::DigestLengthMismatch {
            expected: 48,
            actual: bytes.len(),
        });
    }
    let mut digest = [0u8; 48];
    digest.copy_from_slice(bytes);
    Ok(Sha384Digest::from_bytes(digest))
}

impl CanonicalValue {
    fn as_map(&self) -> Result<&BTreeMap<String, CanonicalValue>, DecodeError> {
        match self {
            CanonicalValue::Map(map) => Ok(map),
            _ => Err(DecodeError::ExpectedMap),
        }
    }

    fn as_array(&self) -> Result<&[CanonicalValue], DecodeError> {
        match self {
            CanonicalValue::Array(values) => Ok(values),
            _ => Err(DecodeError::ExpectedArray),
        }
    }

    fn as_text(&self) -> Result<&str, DecodeError> {
        match self {
            CanonicalValue::Text(text) => Ok(text),
            _ => Err(DecodeError::ExpectedText),
        }
    }

    fn as_bool(&self) -> Result<bool, DecodeError> {
        match self {
            CanonicalValue::Bool(flag) => Ok(*flag),
            _ => Err(DecodeError::ExpectedBool),
        }
    }

    fn as_bytes(&self) -> Result<&[u8], DecodeError> {
        match self {
            CanonicalValue::Bytes(bytes) => Ok(bytes),
            _ => Err(DecodeError::ExpectedBytes),
        }
    }
}

fn severity_str(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Note => "note",
    }
}

fn json_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

fn string_array_value(values: &[String]) -> CanonicalValue {
    CanonicalValue::Array(
        values
            .iter()
            .map(|value| CanonicalValue::Text(value.clone()))
            .collect(),
    )
}

fn digest_value(digest: Sha384Digest) -> CanonicalValue {
    CanonicalValue::Bytes(digest.as_bytes().to_vec())
}

fn sorted_digests(mut digests: Vec<Sha384Digest>) -> Vec<Sha384Digest> {
    digests.sort();
    digests.dedup();
    digests
}

fn digest_array_value(values: &[Sha384Digest]) -> CanonicalValue {
    CanonicalValue::Array(values.iter().copied().map(digest_value).collect())
}

fn json_string_array(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| format!("\"{}\"", json_escape(value)))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn json_digest_array(values: &[Sha384Digest]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| format!("\"{}\"", value))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn json_artifact_digest_array(values: &[ArtifactDigest]) -> String {
    format!(
        "[\n{}\n  ]",
        values
            .iter()
            .map(|value| {
                format!(
                    "    {{\"name\": \"{}\", \"hash\": \"{}\"}}",
                    json_escape(&value.name),
                    value.hash,
                )
            })
            .collect::<Vec<_>>()
            .join(",\n")
    )
}

fn error_to_string(error: FromUtf8Error) -> String {
    error.to_string()
}

fn encode_major(major: u8, value: u64, output: &mut Vec<u8>) {
    let initial = major << 5;
    match value {
        0..=23 => output.push(initial | value as u8),
        24..=0xff => {
            output.push(initial | 24);
            output.push(value as u8);
        }
        0x100..=0xffff => {
            output.push(initial | 25);
            output.extend_from_slice(&(value as u16).to_be_bytes());
        }
        0x1_0000..=0xffff_ffff => {
            output.push(initial | 26);
            output.extend_from_slice(&(value as u32).to_be_bytes());
        }
        _ => {
            output.push(initial | 27);
            output.extend_from_slice(&value.to_be_bytes());
        }
    }
}

struct Sha512State {
    h: [u64; 8],
    buffer: Vec<u8>,
    total_len: u128,
}

impl Sha512State {
    fn new_sha384() -> Self {
        Self {
            h: [
                0xcbbb9d5dc1059ed8,
                0x629a292a367cd507,
                0x9159015a3070dd17,
                0x152fecd8f70e5939,
                0x67332667ffc00b31,
                0x8eb44a8768581511,
                0xdb0c2e0d64f98fa7,
                0x47b5481dbefa4fa4,
            ],
            buffer: Vec::new(),
            total_len: 0,
        }
    }

    fn update(&mut self, bytes: &[u8]) {
        self.total_len = self.total_len.wrapping_add(bytes.len() as u128);
        self.buffer.extend_from_slice(bytes);

        while self.buffer.len() >= 128 {
            let mut block = [0u8; 128];
            block.copy_from_slice(&self.buffer[..128]);
            self.compress(&block);
            self.buffer.drain(..128);
        }
    }

    fn finalize_sha384(mut self) -> Sha384Digest {
        let bit_len = self.total_len.wrapping_mul(8);
        self.buffer.push(0x80);

        while (self.buffer.len() + 16) % 128 != 0 {
            self.buffer.push(0);
        }

        self.buffer.extend_from_slice(&bit_len.to_be_bytes());

        while !self.buffer.is_empty() {
            let mut block = [0u8; 128];
            block.copy_from_slice(&self.buffer[..128]);
            self.compress(&block);
            self.buffer.drain(..128);
        }

        let mut digest = [0u8; 48];
        for (index, word) in self.h[..6].iter().enumerate() {
            digest[index * 8..(index + 1) * 8].copy_from_slice(&word.to_be_bytes());
        }

        Sha384Digest::from_bytes(digest)
    }

    fn compress(&mut self, block: &[u8; 128]) {
        let mut w = [0u64; 80];
        for (index, chunk) in block.chunks_exact(8).take(16).enumerate() {
            w[index] = u64::from_be_bytes(chunk.try_into().expect("8-byte chunk"));
        }

        for index in 16..80 {
            let s0 = w[index - 15].rotate_right(1)
                ^ w[index - 15].rotate_right(8)
                ^ (w[index - 15] >> 7);
            let s1 =
                w[index - 2].rotate_right(19) ^ w[index - 2].rotate_right(61) ^ (w[index - 2] >> 6);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }

        let mut a = self.h[0];
        let mut b = self.h[1];
        let mut c = self.h[2];
        let mut d = self.h[3];
        let mut e = self.h[4];
        let mut f = self.h[5];
        let mut g = self.h[6];
        let mut h = self.h[7];

        for index in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA512_K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
        self.h[5] = self.h[5].wrapping_add(f);
        self.h[6] = self.h[6].wrapping_add(g);
        self.h[7] = self.h[7].wrapping_add(h);
    }
}

const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{
        ArchiveEnvelope, ArchiveValidationError, ArtifactDigest, ArtifactKind, AttestationBundle,
        AttestationVerificationError, CanonicalValue, DecodeError, DiagnosticCatalog,
        DiagnosticCatalogEntry, FeatureDeclaration, FullTargetAttestationBundle,
        FullTargetAttestationMaterials, FullTargetClosureVerificationError,
        FullTargetProvenanceArtifact, FullTargetProvenanceMaterials,
        FullTargetRecursiveClosureArtifacts, HashSubjectFormat, ProvenanceArtifact,
        VerificationProfile, sha384_digest, signed_reference_hash,
    };
    use strata_diagnostics::{DiagnosticCode, Severity};

    fn bytes_with_header_field(
        mut value: CanonicalValue,
        field: &'static str,
        replacement: &'static str,
    ) -> Vec<u8> {
        let CanonicalValue::Map(map) = &mut value else {
            panic!("artifact value should be a map");
        };
        let header = map
            .get_mut("header")
            .expect("artifact should have a header");
        let CanonicalValue::Map(header) = header else {
            panic!("artifact header should be a map");
        };
        header.insert(
            field.to_string(),
            CanonicalValue::Text(replacement.to_string()),
        );

        value.encode_scbor()
    }

    fn assert_header_validation_rejects<T>(
        value: CanonicalValue,
        expected_kind: ArtifactKind,
        decode: fn(&[u8]) -> Result<T, DecodeError>,
    ) {
        let wrong_kind = if expected_kind == ArtifactKind::FeatureDeclaration {
            ArtifactKind::Provenance.as_str()
        } else {
            ArtifactKind::FeatureDeclaration.as_str()
        };
        let wrong_kind_bytes = bytes_with_header_field(value.clone(), "kind", wrong_kind);
        assert!(matches!(
            decode(&wrong_kind_bytes),
            Err(DecodeError::ArtifactKindMismatch { expected, actual })
                if expected == expected_kind.as_str() && actual == wrong_kind
        ));

        let wrong_format_bytes = bytes_with_header_field(value, "hash_subject_format", "json-v0");
        assert!(matches!(
            decode(&wrong_format_bytes),
            Err(DecodeError::HashSubjectFormatMismatch { expected, actual })
                if expected == HashSubjectFormat::ScborV1.as_str() && actual == "json-v0"
        ));
    }

    #[test]
    fn deterministic_scbor_encodes_maps_by_canonical_key_bytes() {
        let value = CanonicalValue::Map(BTreeMap::from([
            ("b".to_string(), CanonicalValue::Unsigned(2)),
            ("aa".to_string(), CanonicalValue::Unsigned(1)),
            ("a".to_string(), CanonicalValue::Unsigned(0)),
        ]));

        let encoded = value.encode_scbor();

        assert_eq!(encoded[0], 0xa3);
    }

    #[test]
    fn scbor_decode_rejects_duplicate_map_keys() {
        let duplicate_key_map = [0xa2, 0x61, b'a', 0x01, 0x61, b'a', 0x02];

        assert!(matches!(
            CanonicalValue::decode_scbor(&duplicate_key_map),
            Err(DecodeError::DuplicateMapKey(key)) if key == "a"
        ));
    }

    #[test]
    fn sha384_matches_the_nist_empty_string_vector() {
        let digest = sha384_digest(b"");

        assert_eq!(
            digest.to_string(),
            "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b"
        );
    }

    #[test]
    fn feature_declaration_hash_is_stable() {
        let feature = FeatureDeclaration::prototype_0();

        assert_eq!(feature.canonical_hash(), feature.canonical_hash());
    }

    #[test]
    fn feature_declaration_binds_claim_families_and_profiles() {
        let feature = FeatureDeclaration::prototype_0();

        assert!(
            feature
                .supported_claim_families
                .contains(&"confidentiality_claims".to_string())
        );
        assert!(
            feature
                .supported_claim_families
                .contains(&"side_channel_claims".to_string())
        );
        assert!(
            feature
                .supported_claim_families
                .contains(&"revocable_authority_claims".to_string())
        );
        assert_eq!(feature.ifc_profile, "prototype.local-ifc-v1");
        assert_eq!(
            feature.constant_time_backend_model,
            "prototype-local-rust-interpreter-v1"
        );
        assert_eq!(
            feature.revocation_mode,
            "prototype.local-future-use-lease-v1"
        );
        assert_eq!(feature.source_content_type, "text/x-strata");
        assert_eq!(
            feature.attestation_profile,
            VerificationProfile::PrototypeIntegritySha384V1.as_str()
        );
    }

    #[test]
    fn feature_declaration_roundtrips_through_canonical_scbor() {
        let feature = FeatureDeclaration::prototype_0();
        let decoded = FeatureDeclaration::decode_canonical_bytes(&feature.canonical_bytes())
            .expect("feature declaration should decode");

        assert_eq!(decoded, feature);
    }

    #[test]
    fn mvp_feature_declaration_roundtrips_through_canonical_scbor() {
        let feature = FeatureDeclaration::mvp_single_cluster();
        let decoded = FeatureDeclaration::decode_canonical_bytes(&feature.canonical_bytes())
            .expect("MVP feature declaration should decode");

        assert_eq!(
            feature.header().schema_id,
            "strata.feature_declaration.mvp-single-cluster.v1"
        );
        assert_eq!(decoded, feature);
    }

    #[test]
    fn full_target_0_feature_declaration_preserves_mvp_scope() {
        let feature = FeatureDeclaration::full_target_milestone("full-target-0");

        assert_eq!(
            feature.header().schema_id,
            "strata.feature_declaration.full-target.v1"
        );
        assert!(
            feature
                .supported_claim_families
                .contains(&"distributed_trust_claims".to_string())
        );
        assert!(
            feature
                .rejected_claim_families
                .contains(&"upgrade_claims".to_string())
        );
        assert!(
            feature
                .rejected_claim_families
                .contains(&"federation_claims".to_string())
        );
        assert!(
            feature
                .rejected_claim_families
                .contains(&"performance_claims".to_string())
        );
        assert_eq!(
            feature.ifc_profile,
            "mvp.single-cluster-archive-boundary-ifc-v1"
        );
        assert_eq!(
            feature.constant_time_backend_model,
            "mvp-local-rust-interpreter-distributed-boundary-v1"
        );
    }

    #[test]
    #[should_panic(expected = "unknown full-target milestone")]
    fn unknown_full_target_milestone_fails_closed() {
        let _ = FeatureDeclaration::full_target_milestone("full-target-8");
    }

    #[test]
    fn feature_declaration_schema_mismatch_names_all_accepted_schema_ids() {
        let feature = FeatureDeclaration::mvp_single_cluster();
        let bytes = bytes_with_header_field(
            feature.canonical_value(),
            "schema_id",
            "strata.feature_declaration.future.v1",
        );

        let error = FeatureDeclaration::decode_canonical_bytes(&bytes)
            .expect_err("unknown feature declaration schema should be rejected");

        assert!(matches!(
            error,
            DecodeError::SchemaIdMismatch { expected, actual }
                if expected.contains("strata.feature_declaration.prototype-0.v2")
                    && expected.contains("strata.feature_declaration.mvp-single-cluster.v1")
                    && actual == "strata.feature_declaration.future.v1"
        ));
    }

    #[test]
    fn artifact_decoders_validate_full_header_fields() {
        let feature = FeatureDeclaration::prototype_0();
        assert_header_validation_rejects(
            feature.canonical_value(),
            ArtifactKind::FeatureDeclaration,
            FeatureDeclaration::decode_canonical_bytes,
        );

        let envelope = ArchiveEnvelope::derive(
            "Result<U64, ProcessId>",
            &CanonicalValue::Array(vec![
                CanonicalValue::Unsigned(1),
                CanonicalValue::Unsigned(7),
            ]),
        );
        assert_header_validation_rejects(
            envelope.canonical_value(),
            ArtifactKind::ArchiveEnvelope,
            ArchiveEnvelope::decode_canonical_bytes,
        );

        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-1/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["Cargo.toml".to_string()],
        );
        assert_header_validation_rejects(
            provenance.canonical_value(),
            ArtifactKind::Provenance,
            ProvenanceArtifact::decode_canonical_bytes,
        );

        let bundle = AttestationBundle::prototype_integrity(
            feature.canonical_hash(),
            provenance.canonical_hash(),
        );
        assert_header_validation_rejects(
            bundle.canonical_value(),
            ArtifactKind::AttestationBundle,
            AttestationBundle::decode_canonical_bytes,
        );
    }

    #[test]
    fn provenance_roundtrips_through_canonical_scbor() {
        let feature = FeatureDeclaration::prototype_0();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-1/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec![
                "Cargo.toml".to_string(),
                "crates/strata-artifacts/src/lib.rs".to_string(),
            ],
        );

        let decoded = ProvenanceArtifact::decode_canonical_bytes(&provenance.canonical_bytes())
            .expect("provenance should decode");

        assert_eq!(decoded, provenance);
    }

    fn full_target_provenance_with_source_hash(
        source_hash: super::Sha384Digest,
    ) -> FullTargetProvenanceArtifact {
        let policy_hash = sha384_digest(b"policy");
        FullTargetProvenanceArtifact::new(FullTargetProvenanceMaterials {
            package_id: "strata.full-target".to_string(),
            lockfile_hash: sha384_digest(b"lockfile"),
            resolver_input_hash: sha384_digest(b"resolver"),
            compiler_id: "rustc-test".to_string(),
            backend_id: "mantle-runtime-local".to_string(),
            target_cfg_hash: sha384_digest(b"target"),
            build_env_hash: sha384_digest(b"env"),
            build_recipe_hash: sha384_digest(b"recipe"),
            source_inputs: vec![ArtifactDigest::new("src/lib.rs", source_hash)],
            output_artifact_hashes: vec![sha384_digest(b"run-result")],
            semantic_manifest_hash: sha384_digest(b"semantic"),
            authority_manifest_hash: sha384_digest(b"authority"),
            protocol_manifest_hash: sha384_digest(b"protocol"),
            unsafe_audit_hash: sha384_digest(b"unsafe-audit"),
            assurance_summary_hash: sha384_digest(b"assurance-summary"),
            assurance_realization_hash: sha384_digest(b"assurance-realization"),
            trust_policy_payload_hashes: vec![policy_hash],
            trust_policy_signed_hashes: vec![signed_reference_hash(
                "strata.trust_policy_summary.full-target-2.v1",
                "trust-key",
                policy_hash,
            )],
            build_policy_payload_hashes: vec![policy_hash],
            build_policy_signed_hashes: vec![signed_reference_hash(
                "strata.build_policy_summary.full-target-2.v1",
                "build-key",
                policy_hash,
            )],
            component_composition_hashes: vec![sha384_digest(b"component")],
        })
    }

    #[test]
    fn full_target_provenance_binds_source_content_hashes() {
        let first = full_target_provenance_with_source_hash(sha384_digest(b"source-a"));
        let second = full_target_provenance_with_source_hash(sha384_digest(b"source-b"));

        assert_eq!(first.header.schema_id, "strata.provenance.full-target.v1");
        assert_ne!(first.source_root_hash, second.source_root_hash);
        assert_ne!(first.canonical_hash(), second.canonical_hash());
        assert_ne!(first.canonical_hash(), first.signed_hash());
    }

    #[test]
    fn full_target_attestation_preserves_reference_bundle_layers() {
        let provenance = full_target_provenance_with_source_hash(sha384_digest(b"source-a"));
        let source_runtime_digest = ArtifactDigest::new(
            "source_runtime_execution",
            sha384_digest(b"source-runtime-execution"),
        );
        let source_runtime_closure_digest = ArtifactDigest::new(
            "source_runtime_execution_closure",
            sha384_digest(b"source-runtime-execution-closure"),
        );
        let companion_hashes = vec![
            source_runtime_digest.clone(),
            source_runtime_closure_digest.clone(),
        ];
        let bundle =
            FullTargetAttestationBundle::reference_bundle(FullTargetAttestationMaterials {
                provenance_payload_hash: provenance.canonical_hash(),
                provenance_signed_hash: provenance.signed_hash(),
                semantic_manifest_hash: provenance.semantic_manifest_hash,
                authority_manifest_hash: provenance.authority_manifest_hash,
                protocol_manifest_hash: provenance.protocol_manifest_hash,
                unsafe_audit_hash: provenance.unsafe_audit_hash,
                assurance_summary_hash: provenance.assurance_summary_hash,
                assurance_realization_hash: provenance.assurance_realization_hash,
                required_companion_artifacts: super::required_full_target_companion_artifacts(
                    &provenance,
                )
                .iter()
                .map(|artifact| (*artifact).to_string())
                .collect(),
                companion_artifact_hashes: companion_hashes.clone(),
            });

        assert_eq!(
            bundle.header.schema_id,
            "strata.attestation_bundle.full-target.v1"
        );
        assert_eq!(bundle.verification_mode, "reference_bundle");
        assert!(!bundle.signatures.is_empty());
        assert_ne!(bundle.payload_hash(), bundle.signed_hash());
        assert!(matches!(
            bundle.verify(&provenance),
            Err(AttestationVerificationError::MissingCompanionArtifactHash(artifact))
                if artifact == "full_target_recursive_closure_artifacts"
        ));
        assert!(matches!(
            bundle.verify_with_companion_artifact_hashes(
                &provenance,
                std::slice::from_ref(&source_runtime_digest),
            ),
            Err(AttestationVerificationError::MissingCompanionArtifactHash(artifact))
                if artifact == "full_target_recursive_closure_artifacts"
        ));
        let wrong_source_runtime_digest = ArtifactDigest::new(
            "source_runtime_execution",
            sha384_digest(b"tampered-source-runtime"),
        );
        assert!(matches!(
            bundle.verify_with_companion_artifact_hashes(
                &provenance,
                &[wrong_source_runtime_digest],
            ),
            Err(AttestationVerificationError::CompanionArtifactHashMismatch { artifact, .. })
                if artifact == "source_runtime_execution"
        ));

        let provenance_json = provenance.informational_json();
        let attestation_json = bundle.informational_json();
        let publication_json = "{\"schema_id\":\"strata.publication_bundle.full-target.v1\"}\n";
        let source_runtime_closure_json =
            "{\"schema_id\":\"mantle.source_runtime_execution_closure.full-target-7.v1\"}\n";
        let closure_without_recursive = FullTargetRecursiveClosureArtifacts {
            provenance_json: &provenance_json,
            attestation_json: &attestation_json,
            publication_json,
            source_runtime_execution_closure_json: source_runtime_closure_json,
            recursive_trust_byte_bindings_json: "",
            closure_root_json: "",
        };
        let recursive_trust_byte_bindings_json =
            super::full_target_recursive_trust_byte_bindings_json(&closure_without_recursive);
        let closure_without_root = FullTargetRecursiveClosureArtifacts {
            provenance_json: &provenance_json,
            attestation_json: &attestation_json,
            publication_json,
            source_runtime_execution_closure_json: source_runtime_closure_json,
            recursive_trust_byte_bindings_json: &recursive_trust_byte_bindings_json,
            closure_root_json: "",
        };
        let closure_root_json = super::full_target_closure_root_json(&closure_without_root);
        let recursive_closure = FullTargetRecursiveClosureArtifacts {
            provenance_json: &provenance_json,
            attestation_json: &attestation_json,
            publication_json,
            source_runtime_execution_closure_json: source_runtime_closure_json,
            recursive_trust_byte_bindings_json: &recursive_trust_byte_bindings_json,
            closure_root_json: &closure_root_json,
        };
        assert_eq!(
            bundle.verify_with_full_target_closure_artifacts(
                &provenance,
                &companion_hashes,
                &recursive_closure,
            ),
            Ok(())
        );

        let tampered_recursive_bindings =
            recursive_trust_byte_bindings_json.replace("final-emitted", "tampered-final-emitted");
        let tampered_recursive_closure = FullTargetRecursiveClosureArtifacts {
            recursive_trust_byte_bindings_json: &tampered_recursive_bindings,
            ..recursive_closure
        };
        assert!(matches!(
            bundle.verify_with_full_target_closure_artifacts(
                &provenance,
                &companion_hashes,
                &tampered_recursive_closure,
            ),
            Err(FullTargetClosureVerificationError::RecursiveTrustByteBindingsMismatch)
        ));

        let tampered_closure_root =
            closure_root_json.replace("outer-final", "tampered-outer-final");
        let tampered_closure_root_artifacts = FullTargetRecursiveClosureArtifacts {
            closure_root_json: &tampered_closure_root,
            ..recursive_closure
        };
        assert!(matches!(
            bundle.verify_with_full_target_closure_artifacts(
                &provenance,
                &companion_hashes,
                &tampered_closure_root_artifacts,
            ),
            Err(FullTargetClosureVerificationError::ClosureRootMismatch)
        ));

        let tampered_attestation_json = attestation_json.replace(
            "strata.attestation_bundle.full-target.v1",
            "strata.attestation_bundle.tampered.v1",
        );
        let tampered_attestation_artifacts = FullTargetRecursiveClosureArtifacts {
            attestation_json: &tampered_attestation_json,
            ..recursive_closure
        };
        assert!(matches!(
            bundle.verify_with_full_target_closure_artifacts(
                &provenance,
                &companion_hashes,
                &tampered_attestation_artifacts,
            ),
            Err(FullTargetClosureVerificationError::AttestationArtifactMismatch)
        ));

        let mut wrong_companion = bundle.clone();
        wrong_companion.semantic_manifest_hash = sha384_digest(b"wrong-semantic");
        assert!(matches!(
            wrong_companion.verify(&provenance),
            Err(AttestationVerificationError::CompanionArtifactHashMismatch { .. })
        ));

        let mut incomplete_companions =
            super::required_full_target_companion_artifacts(&provenance)
                .iter()
                .map(|artifact| (*artifact).to_string())
                .collect::<Vec<_>>();
        incomplete_companions.retain(|artifact| artifact != "source_runtime_execution");
        let missing_source_runtime =
            FullTargetAttestationBundle::reference_bundle(FullTargetAttestationMaterials {
                provenance_payload_hash: provenance.canonical_hash(),
                provenance_signed_hash: provenance.signed_hash(),
                semantic_manifest_hash: provenance.semantic_manifest_hash,
                authority_manifest_hash: provenance.authority_manifest_hash,
                protocol_manifest_hash: provenance.protocol_manifest_hash,
                unsafe_audit_hash: provenance.unsafe_audit_hash,
                assurance_summary_hash: provenance.assurance_summary_hash,
                assurance_realization_hash: provenance.assurance_realization_hash,
                required_companion_artifacts: incomplete_companions,
                companion_artifact_hashes: companion_hashes.clone(),
            });
        assert!(matches!(
            missing_source_runtime.verify(&provenance),
            Err(AttestationVerificationError::MissingCompanionArtifact(artifact))
                if artifact == "source_runtime_execution"
        ));

        let mut recursive_companions = super::required_full_target_companion_artifacts(&provenance)
            .iter()
            .map(|artifact| (*artifact).to_string())
            .collect::<Vec<_>>();
        recursive_companions.retain(|artifact| artifact != "recursive_trust_byte_bindings");
        let missing_recursive_companion =
            FullTargetAttestationBundle::reference_bundle(FullTargetAttestationMaterials {
                provenance_payload_hash: provenance.canonical_hash(),
                provenance_signed_hash: provenance.signed_hash(),
                semantic_manifest_hash: provenance.semantic_manifest_hash,
                authority_manifest_hash: provenance.authority_manifest_hash,
                protocol_manifest_hash: provenance.protocol_manifest_hash,
                unsafe_audit_hash: provenance.unsafe_audit_hash,
                assurance_summary_hash: provenance.assurance_summary_hash,
                assurance_realization_hash: provenance.assurance_realization_hash,
                required_companion_artifacts: recursive_companions,
                companion_artifact_hashes: companion_hashes.clone(),
            });
        assert!(matches!(
            missing_recursive_companion.verify(&provenance),
            Err(AttestationVerificationError::MissingCompanionArtifact(artifact))
                if artifact == "recursive_trust_byte_bindings"
        ));

        let mut closure_root_companions =
            super::required_full_target_companion_artifacts(&provenance)
                .iter()
                .map(|artifact| (*artifact).to_string())
                .collect::<Vec<_>>();
        closure_root_companions.retain(|artifact| artifact != "closure_root");
        let missing_closure_root_companion =
            FullTargetAttestationBundle::reference_bundle(FullTargetAttestationMaterials {
                provenance_payload_hash: provenance.canonical_hash(),
                provenance_signed_hash: provenance.signed_hash(),
                semantic_manifest_hash: provenance.semantic_manifest_hash,
                authority_manifest_hash: provenance.authority_manifest_hash,
                protocol_manifest_hash: provenance.protocol_manifest_hash,
                unsafe_audit_hash: provenance.unsafe_audit_hash,
                assurance_summary_hash: provenance.assurance_summary_hash,
                assurance_realization_hash: provenance.assurance_realization_hash,
                required_companion_artifacts: closure_root_companions,
                companion_artifact_hashes: companion_hashes.clone(),
            });
        assert!(matches!(
            missing_closure_root_companion.verify(&provenance),
            Err(AttestationVerificationError::MissingCompanionArtifact(artifact))
                if artifact == "closure_root"
        ));

        let mut tampered = provenance.clone();
        tampered.source_root_hash = sha384_digest(b"tampered");
        assert!(matches!(
            bundle.verify(&tampered),
            Err(AttestationVerificationError::ProvenanceHashMismatch { .. })
                | Err(AttestationVerificationError::SignatureHashMismatch { .. })
        ));
    }

    #[test]
    fn attestation_bundle_roundtrips_through_canonical_scbor() {
        let feature = FeatureDeclaration::prototype_0();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-1/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["Cargo.toml".to_string()],
        );
        let bundle = AttestationBundle::prototype_integrity(
            feature.canonical_hash(),
            provenance.canonical_hash(),
        );

        let decoded = AttestationBundle::decode_canonical_bytes(&bundle.canonical_bytes())
            .expect("attestation bundle should decode");

        assert_eq!(decoded, bundle);
    }

    #[test]
    fn malformed_canonical_payload_is_rejected_on_feature_decode() {
        let feature = FeatureDeclaration::prototype_0();
        let mut malformed = feature.canonical_bytes();
        malformed.pop();

        assert!(matches!(
            FeatureDeclaration::decode_canonical_bytes(&malformed),
            Err(DecodeError::UnexpectedEof)
        ));
    }

    #[test]
    fn diagnostic_catalog_uses_scbor_as_the_only_hash_subject() {
        let catalog = DiagnosticCatalog::prototype_0(vec![DiagnosticCatalogEntry {
            code: DiagnosticCode::UnsupportedFeature,
            severity: Severity::Error,
            message_template: "unsupported feature".to_string(),
        }]);

        assert_eq!(catalog.hash_subject_format(), HashSubjectFormat::ScborV1);
        assert_eq!(catalog.header.kind, ArtifactKind::DiagnosticCatalog);
        assert!(!catalog.canonical_bytes().is_empty());
    }

    #[test]
    fn attestation_verifies_successfully_when_payload_and_provenance_match() {
        let feature = FeatureDeclaration::prototype_0();
        let payload_hash = feature.canonical_hash();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-0/feature-declaration",
            "/repo/strata",
            payload_hash,
            vec!["docs/implementation/prototype-0.md".to_string()],
        );
        let bundle =
            AttestationBundle::prototype_integrity(payload_hash, provenance.canonical_hash());

        assert_eq!(
            bundle.verify(&feature.canonical_bytes(), Some(&provenance)),
            Ok(())
        );
    }

    #[test]
    fn attestation_rejects_tampered_payload() {
        let feature = FeatureDeclaration::prototype_0();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-0/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["docs/implementation/prototype-0.md".to_string()],
        );
        let bundle = AttestationBundle::prototype_integrity(
            feature.canonical_hash(),
            provenance.canonical_hash(),
        );

        let mut tampered = feature.canonical_bytes();
        tampered.push(0);

        assert!(matches!(
            bundle.verify(&tampered, Some(&provenance)),
            Err(AttestationVerificationError::PayloadHashMismatch { .. })
        ));
    }

    #[test]
    fn attestation_rejects_missing_provenance() {
        let feature = FeatureDeclaration::prototype_0();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-0/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["docs/implementation/prototype-0.md".to_string()],
        );
        let bundle = AttestationBundle::prototype_integrity(
            feature.canonical_hash(),
            provenance.canonical_hash(),
        );

        assert_eq!(
            bundle.verify(&feature.canonical_bytes(), None),
            Err(AttestationVerificationError::MissingProvenance)
        );
    }

    #[test]
    fn attestation_rejects_unknown_schema() {
        let feature = FeatureDeclaration::prototype_0();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-0/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["docs/implementation/prototype-0.md".to_string()],
        );
        let mut bundle = AttestationBundle::prototype_integrity(
            feature.canonical_hash(),
            provenance.canonical_hash(),
        );
        bundle.header.schema_id = "unknown.schema.v1".to_string();

        assert!(matches!(
            bundle.verify(&feature.canonical_bytes(), Some(&provenance)),
            Err(AttestationVerificationError::UnknownSchemaId(_))
        ));
    }

    #[test]
    fn attestation_rejects_mismatched_provenance_hash() {
        let feature = FeatureDeclaration::prototype_0();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-0/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["docs/implementation/prototype-0.md".to_string()],
        );
        let other_provenance = ProvenanceArtifact::prototype_0(
            "prototype-0/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["different/input.txt".to_string()],
        );
        let bundle = AttestationBundle::prototype_integrity(
            feature.canonical_hash(),
            provenance.canonical_hash(),
        );

        assert!(matches!(
            bundle.verify(&feature.canonical_bytes(), Some(&other_provenance)),
            Err(AttestationVerificationError::ProvenanceHashMismatch { .. })
        ));
    }

    #[test]
    fn attestation_rejects_unverifiable_binding_hash_claim() {
        let feature = FeatureDeclaration::prototype_0();
        let provenance = ProvenanceArtifact::prototype_0(
            "prototype-0/feature-declaration",
            "/repo/strata",
            feature.canonical_hash(),
            vec!["docs/implementation/prototype-0.md".to_string()],
        );
        let mut bundle = AttestationBundle::prototype_integrity(
            feature.canonical_hash(),
            provenance.canonical_hash(),
        );
        bundle.binding_hash = sha384_digest(b"forged-binding");

        assert!(matches!(
            bundle.verify(&feature.canonical_bytes(), Some(&provenance)),
            Err(AttestationVerificationError::BindingHashMismatch { .. })
        ));
    }

    #[test]
    fn archive_envelope_roundtrips_through_canonical_scbor() {
        let envelope = ArchiveEnvelope::derive(
            "Result<U64, ProcessId>",
            &CanonicalValue::Array(vec![
                CanonicalValue::Unsigned(1),
                CanonicalValue::Unsigned(7),
            ]),
        );

        let decoded = ArchiveEnvelope::decode_canonical_bytes(&envelope.canonical_bytes())
            .expect("archive envelope should decode");

        assert_eq!(decoded, envelope);
    }

    #[test]
    fn archive_validation_accepts_matching_typehash() {
        let payload = CanonicalValue::Map(BTreeMap::from([(
            "count".to_string(),
            CanonicalValue::Unsigned(7),
        )]));
        let envelope = ArchiveEnvelope::derive("WorkerState", &payload);

        let decoded =
            ArchiveEnvelope::validate_for_type(&envelope.canonical_bytes(), "WorkerState")
                .expect("archive should validate");

        assert_eq!(decoded, payload);
    }

    #[test]
    fn archive_validation_rejects_malformed_payload() {
        let error = ArchiveEnvelope::validate_for_type(&[0xff, 0x00], "WorkerState")
            .expect_err("malformed archive should be rejected");

        assert!(matches!(error, ArchiveValidationError::MalformedArchive(_)));
    }

    #[test]
    fn archive_validation_rejects_wrong_typehash() {
        let payload = CanonicalValue::Map(BTreeMap::from([(
            "count".to_string(),
            CanonicalValue::Unsigned(7),
        )]));
        let envelope = ArchiveEnvelope::derive("WorkerState", &payload);

        let error = ArchiveEnvelope::validate_for_type(&envelope.canonical_bytes(), "OtherState")
            .expect_err("typehash mismatch should be rejected");

        assert!(matches!(
            error,
            ArchiveValidationError::TypehashMismatch { .. }
        ));
    }
}
