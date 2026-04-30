# Prototype-2 Conformance Matrix

**Milestone:** `prototype-2`  
**Status:** complete baseline  
**Depends on:** `prototype-0`, `prototype-1`

## Summary

This matrix covers the local semantic kernel for the admitted prototype subset.

## Implemented

| Area | Status | Notes |
|---|---|---|
| Parser and formatter | implemented | `strata-parser` parses and formats the admitted subset |
| AST and typed IR | implemented | lowered local subset for records, enums, functions, and proc contracts |
| Reduced checker | implemented | effects, may-behaviors, CT, and local kernel type/runtime invariant checks |
| Local runtime core | implemented | bounded mailbox kernel with local spawn/send/step |
| No replay after abnormal child termination | implemented | panic path consumes message and leaves mailbox empty |
| Supervision baseline | implemented | restart path produces a fresh process id |

## Rejected

| Area | Status | Notes |
|---|---|---|
| Malformed syntax | rejected | parser emits `unsupported_feature` diagnostics |
| Out-of-subset top-level constructs | rejected | protocols, components, extern, and other unsupported surfaces rejected |
| Type-invalid local kernel in supported subset | rejected | checker emits `runtime_invariant_failed` |
| Runtime invariant violation reported as success | rejected | runtime tests and run-result path enforce failure on invalid kernel |

## Deferred

| Area | Status | Notes |
|---|---|---|
| Full parser surface beyond admitted subset | deferred | later milestones |
| Distributed runtime behavior | deferred | later milestones |
| Broader supervision strategies | deferred | later milestones |

## Exit Gate Reminder

`prototype-2` is complete when the admitted local subset parses, checks, runs, and preserves the claimed local invariants with proof artifacts on disk and mechanical validation in the repository.
