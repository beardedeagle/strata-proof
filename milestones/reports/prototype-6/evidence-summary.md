# Prototype-6 Evidence Summary

## Scope

This report summarizes the evidence for the local revocation subset only.

## Corpus Inputs

- `milestones/corpus/prototype-6/positive/revocation.accept.local.pre-revocation-use.str`
- `milestones/corpus/prototype-6/negative/revocation.revocation_observed_denied.local.future-use.str`
- `milestones/corpus/prototype-6/negative/revocation.unsupported_claim_surface.local.out-of-subset-mode.str`

## Code Evidence

- local spawn-capability lease issuance
- local lease revocation
- future-use denial after revocation observation
- retained acceptance for already-completed use

## Generated Proof Artifacts

- `milestones/artifacts/prototype-6/feature-declaration.json`
- `milestones/artifacts/prototype-6/run-result.json`
- `milestones/artifacts/prototype-6/revocation.state-transition.local.future-use-denied.json`

## Expected Outcomes

- pre-revocation local use is accepted
- future use after observed revocation is denied
- out-of-subset revocation mode is rejected as unsupported
