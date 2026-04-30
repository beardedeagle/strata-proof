# Prototype-0 Conformance Matrix

**Milestone:** `prototype-0`  
**Status:** active baseline  
**Claim boundary:** `Prototype-local implementation`

## Summary

This matrix freezes the first admitted implementation slice so later work can be judged without re-deriving scope by hand.

## Implemented

| Area | Status | Notes |
|---|---|---|
| Source subset declaration | implemented | locked by `docs/implementation/prototype-0.md` |
| Runtime subset declaration | implemented | local-only, bounded mailbox, local send/spawn baseline |
| Failure vocabulary | implemented | stable seed map in `failure-code-map.json` |
| Standard-library/effect baseline | implemented | initial classification in `stdlib-classification.md` |
| Rust reference implementation posture | implemented | workspace and crate layout present |

## Rejected

| Area | Status | Notes |
|---|---|---|
| Remote send/spawn | rejected | outside prototype-0 |
| Cluster membership / heartbeat / partition | rejected | outside prototype-0 |
| Protocols / components / extern | rejected | outside prototype-0 |
| `@constant_time(trusted)` | rejected | outside prototype-0 |
| External I/O effects and FFI | rejected | outside prototype-0 |

## Deferred

| Area | Status | Notes |
|---|---|---|
| Native code generation | deferred | typed-IR interpreter remains the default posture |
| Distributed runtime surfaces | deferred | MVP and later |
| Full artifact trust completion | deferred | milestone `prototype-1` owns proof-bearing substrate completion |
| Harness closure | deferred | later prototype milestone |

## Not In Claim

| Area | Status | Notes |
|---|---|---|
| Full Strata conformance | not in claim | prototype-local only |
| Full Mantle conformance | not in claim | prototype-local only |
| Distributed identity portability claims | not in claim | local-only runtime baseline |
| Operational sink mediation | not in claim | outside admitted IFC slice |

## Exit Gate Reminder

`prototype-0` is complete only when the admitted slice is explicit, bounded, and stable enough that later milestones do not have to guess what the implementation is allowed to claim.
