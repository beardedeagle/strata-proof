# Prototype-5 Conformance Matrix

**Milestone:** `prototype-5`  
**Status:** complete baseline  
**Depends on:** `prototype-0`, `prototype-1`, `prototype-2`, `prototype-4`

## Summary

This matrix covers the admitted local checked constant-time subset and the backend model declaration used to bound those claims.

## Implemented

| Area | Status | Notes |
|---|---|---|
| CT checking for the admitted subset | implemented | checker enforces local checked CT restrictions over structured body AST |
| explicit declared backend model | implemented | backend model artifact emitted for the milestone |
| accepted CT-safe cases | implemented | branchless and table-free corpus paths succeed |
| rejected CT-unsafe case | implemented | secret-dependent branch rejects from parsed body syntax |
| rejected backend mismatch case | implemented | undeclared backend model rejects as unsupported claim surface |

## Rejected

| Area | Status | Notes |
|---|---|---|
| secret-dependent timing pattern outside the admitted subset | rejected | secret-dependent branch rejects as `constant_time_violation` |
| unsupported CT surface treated as checked | rejected | backend mismatch does not pass as checked |
| backend mismatch against the declared model | rejected | backend model artifact bounds the local CT claim |

## Deferred

| Area | Status | Notes |
|---|---|---|
| stronger measured or attested CT model | deferred | later profile work |
| broader backend families | deferred | later milestones |
| distributed CT preservation | deferred | later milestones |

## Exit Gate Reminder

`prototype-5` is complete when the implementation can make local side-channel claims only for the admitted checked subset and declared backend model, with the corpus proving accepted and rejected behavior.
