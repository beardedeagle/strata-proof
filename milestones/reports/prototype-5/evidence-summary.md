# Prototype-5 Evidence Summary

## Scope

This report summarizes the evidence for the local checked constant-time subset only.

## Corpus Inputs

- `milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-branchless.str`
- `milestones/corpus/prototype-5/positive/ct.accept.local.constant-time-table-free.str`
- `milestones/corpus/prototype-5/negative/ct.reject.local.secret-dependent-branch.str`
- `milestones/corpus/prototype-5/negative/ct.unsupported_claim_surface.local.backend-not-declared.str`

## Code Evidence

- local checked CT restrictions in the checker over structured body AST
- secret-dependent branch rejection on admitted parsed body syntax
- backend-model binding in the harness evaluator

## Generated Proof Artifacts

- `milestones/artifacts/prototype-5/feature-declaration.json`
- `milestones/artifacts/prototype-5/run-result.json`
- `milestones/artifacts/prototype-5/backend-model.json`

## Expected Outcomes

- branchless local checked CT case is accepted
- table-free local checked CT case is accepted
- secret-dependent branch is rejected
- backend mismatch is rejected as outside the admitted claim surface
