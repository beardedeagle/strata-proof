# Prototype-1 Evidence Summary

## Scope

This report summarizes the evidence for the `prototype-1` artifact trust substrate only.

## Generated Proof Artifacts

- `milestones/artifacts/prototype-1/feature-declaration.json`
- `milestones/artifacts/prototype-1/provenance.json`
- `milestones/artifacts/prototype-1/attestation.bundle.json`
- `milestones/artifacts/prototype-1/attestation.verify.success.json`
- `milestones/artifacts/prototype-1/attestation.verify.tampered.reject.json`
- `milestones/artifacts/prototype-1/attestation.verify.missing-provenance.reject.json`

## Code Evidence

- deterministic `scbor-v1` encoder
- canonical decode support for the initial artifact set
- feature declaration claim-family and local profile binding
- SHA-384 hashing
- provenance capture
- attestation verification
- generated artifact emitter

## Rejection Evidence

On-disk verification outputs:

- tampered payload rejection
- missing provenance rejection

Unit-test evidence:

- malformed canonical payload rejection
- unknown schema rejection
- mismatched provenance rejection
- unverifiable binding-hash claim rejection

## Boundary

This evidence supports milestone `prototype-1` only. It does not imply completion of the local semantic kernel or public prototype label unlock.
