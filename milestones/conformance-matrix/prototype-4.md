# Prototype-4 Conformance Matrix

**Milestone:** `prototype-4`  
**Status:** complete baseline  
**Depends on:** `prototype-0`, `prototype-1`, `prototype-2`

## Summary

This matrix covers the admitted local IFC subset and the evidence that local confidentiality claims are only made for the proven subset.

## Implemented

| Area | Status | Notes |
|---|---|---|
| IFC checking for the admitted subset | implemented | local label validation and flow checking in the checker |
| accepted label-preserving flows | implemented | positive corpus and generated run result record success |
| accepted confidentiality-narrowing-safe flows | implemented | positive corpus covers local basic flow |
| rejected forbidden flows | implemented | illegal transfer rejection emits `ifc_violation` |
| diagnostics tied to concrete evidence | implemented | diagnostic artifact for illegal label transfer is generated |

## Rejected

| Area | Status | Notes |
|---|---|---|
| flow outside the admitted policy lattice | rejected | unsupported label names reject as `unsupported_claim_surface` |
| disallowed label transfer | rejected | illegal transfer rejects as `ifc_violation` |
| unsupported IFC surface masquerading as allowed | rejected | out-of-subset policy labels do not pass as valid |

## Deferred

| Area | Status | Notes |
|---|---|---|
| declassification and endorsement | deferred | later milestone |
| cross-component IFC interoperability | deferred | later milestone |
| dynamic labels or principals | deferred | later milestone |

## Exit Gate Reminder

`prototype-4` is complete when the implementation can make local confidentiality claims only for the admitted IFC subset and the corpus proves both accepted and rejected behavior.
