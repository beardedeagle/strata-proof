# Prototype-4 Evidence Summary

## Scope

This report summarizes the evidence for the local IFC subset only.

## Corpus Inputs

- `milestones/corpus/prototype-4/positive/ifc.accept.local.basic-flow.str`
- `milestones/corpus/prototype-4/positive/ifc.accept.local.label-preserving-transform.str`
- `milestones/corpus/prototype-4/negative/ifc.reject.local.illegal-label-transfer.str`
- `milestones/corpus/prototype-4/negative/ifc.unsupported_claim_surface.local.out-of-subset-policy.str`

## Code Evidence

- admitted local label lattice in the checker
- accepted local flow checking
- illegal label transfer rejection
- unsupported IFC policy-surface rejection

## Generated Proof Artifacts

- `milestones/artifacts/prototype-4/feature-declaration.json`
- `milestones/artifacts/prototype-4/run-result.json`
- `milestones/artifacts/prototype-4/diagnostics.ifc.reject.local.illegal-label-transfer.json`

## Expected Outcomes

- basic local flow is accepted
- label-preserving transform is accepted
- illegal label transfer is rejected with an `ifc_violation`
- out-of-subset policy label is rejected as unsupported
