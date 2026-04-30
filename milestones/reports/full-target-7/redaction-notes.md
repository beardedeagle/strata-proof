# full-target-7 Redaction Notes

Evaluator status: `passed`.
Closure status: `passed`.

The closure is valid only when `full-target-0` scoping evidence and `full-target-1` through `full-target-6` implementation evidence pass from evaluator checks, attestation verifies, metrics and oracles reproduce, redaction is fail-closed, known non-claims remain present, and provenance-bound source-to-runtime execution evidence proves that checked `.str` actor source executed through Mantle.

## Redaction Policy

```json
{
  "schema_id": "strata.eval.redaction_policy.full-target.v1",
  "publication_mode": "redacted",
  "fail_closed": true,
  "redacted_fields": ["workspace_root", "host_path", "environment_secret"],
  "reproducibility_requires_raw_evidence": false
}

```

## Required Non-Claims

```json
{
  "schema_id": "strata.full_target.non_claims.v1",
  "known_non_claims": ["production_sla", "network_constant_time", "arbitrary_live_stack_mutation", "unbounded_federation_transparency"]
}

```
