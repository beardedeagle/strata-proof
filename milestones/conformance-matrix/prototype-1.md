# Prototype-1 Conformance Matrix

**Milestone:** `prototype-1`  
**Status:** complete baseline  
**Depends on:** `prototype-0`

## Summary

This matrix covers the artifact trust substrate for the implemented subset.

## Implemented

| Area | Status | Notes |
|---|---|---|
| Canonical deterministic `scbor-v1` encoding | implemented | `strata-artifacts` owns the canonical value encoder |
| Canonical decoding for the initial artifact set | implemented | feature declaration, provenance, and attestation bundle decode paths present |
| Stable schema identifiers and artifact kinds | implemented | headers emitted for feature declaration, provenance, and attestation bundle |
| Deterministic SHA-384 hashing | implemented | stable hash outputs tested in `strata-artifacts` |
| Feature declaration emission | implemented | generated `prototype-1/feature-declaration.json` with supported claim families and local profile bindings |
| Provenance capture | implemented | generated `prototype-1/provenance.json` |
| Attestation bundle generation and verification | implemented | generated bundle plus success/reject outputs |

## Rejected

| Area | Status | Notes |
|---|---|---|
| Malformed canonical payload | rejected | feature declaration decode rejects malformed bytes |
| Unknown schema identifier | rejected | attestation verification rejects unknown schema |
| Altered payload under unchanged wrapper | rejected | tampered payload verification output present |
| Missing provenance reference | rejected | missing-provenance verification output present |
| Mismatched provenance reference | rejected | unit test covers provenance-hash mismatch |
| Unverifiable attestation claim | rejected | unit test covers binding-hash mismatch |

## Deferred

| Area | Status | Notes |
|---|---|---|
| Signature-backed attestation scheme | deferred | current profile is integrity-binding, not final signing |
| Broader artifact families beyond the initial set | deferred | later milestones |
| Public prototype claim unlock | deferred | later milestone closure required |

## Exit Gate Reminder

`prototype-1` is complete when deterministic encoding/hashing, provenance capture, and attestation verification are real for the implemented subset and the proof artifacts exist on disk with mechanical checks behind them.
