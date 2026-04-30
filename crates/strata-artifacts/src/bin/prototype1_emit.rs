#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use strata_artifacts::{
    AttestationBundle, FeatureDeclaration, ProvenanceArtifact, VerificationProfile,
    VerificationRecord,
};

fn main() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crate dir should have parent")
        .parent()
        .expect("crates dir should have parent")
        .to_path_buf();

    let output_dir = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root.join("milestones/artifacts/prototype-1"));

    fs::create_dir_all(&output_dir).expect("failed to create output directory");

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

    write(
        output_dir.join("feature-declaration.json"),
        feature.informational_json(),
    );
    write(
        output_dir.join("provenance.json"),
        provenance.informational_json(),
    );
    write(
        output_dir.join("attestation.bundle.json"),
        bundle.informational_json(),
    );
    write(
        output_dir.join("attestation.verify.success.json"),
        success.informational_json(),
    );
    write(
        output_dir.join("attestation.verify.tampered.reject.json"),
        tampered_reject.informational_json(),
    );
    write(
        output_dir.join("attestation.verify.missing-provenance.reject.json"),
        missing_provenance.informational_json(),
    );
}

fn write(path: PathBuf, contents: String) {
    fs::write(&path, contents).unwrap_or_else(|error| {
        panic!("failed to write {}: {error}", path.display());
    });
}
