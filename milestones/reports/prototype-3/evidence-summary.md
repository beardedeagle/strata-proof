# Prototype-3 Evidence Summary

## Scope

This report summarizes the evidence for local authority, archive, and fail-closed enforcement only.

## Corpus Inputs

- `milestones/corpus/prototype-3/positive/archive.accept.local.valid-typehash.payload`
- `milestones/corpus/prototype-3/negative/authority.authority_denied.local.missing-capability.payload`
- `milestones/corpus/prototype-3/negative/archive.archive_validation_failed.local.malformed-archive.payload`
- `milestones/corpus/prototype-3/negative/archive.typehash_mismatch.local.wrong-typehash.payload`
- `milestones/corpus/prototype-3/negative/runtime.unsupported_feature.local.out-of-subset-operation.str`

## Code Evidence

- local spawn capability issuance and validation
- explicit authority denial path
- archive derive/decode/validate path
- `typehash` computation and comparison
- fail-closed unsupported-operation rejection
- observability stream for the boundary-failure taxonomy and concrete rejection events

## Generated Proof Artifacts

- `milestones/artifacts/prototype-3/feature-declaration.json`
- `milestones/artifacts/prototype-3/run-result.json`
- `milestones/artifacts/prototype-3/observability.jsonl`
- `milestones/artifacts/prototype-3/archive.validate.typehash-mismatch.reject.json`

## Expected Outcomes

- authority boundary rejects missing capability
- malformed archive is rejected before typed access
- wrong `typehash` is rejected before typed access
- valid archive with matching `typehash` is accepted
- out-of-subset operation is rejected as unsupported
- observability records the boundary failure taxonomy and concrete rejection events
