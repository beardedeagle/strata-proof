# Prototype-3 Conformance Matrix

**Milestone:** `prototype-3`  
**Status:** complete baseline  
**Depends on:** `prototype-0`, `prototype-1`, `prototype-2`

## Summary

This matrix covers local authority denial, archive validation, `typehash` enforcement, and fail-closed runtime boundaries for the admitted subset.

## Implemented

| Area | Status | Notes |
|---|---|---|
| local capability validation | implemented | local spawn capability issuance and validation in the local runtime |
| source-visible authority denial | implemented | missing and stale capability cases reject explicitly |
| archive derivation and validation | implemented | archive envelope derive/decode/validate path present |
| typehash compatibility checks | implemented | validation rejects mismatched typehash before typed access |
| fail-closed runtime boundaries | implemented | unsupported operation executed instead of rejected is prevented and invalid archive paths reject rather than succeed |
| failure-kind taxonomy | implemented | unsupported feature, policy denied, authority denied, and runtime failure remain distinct kinds |

## Rejected

| Area | Status | Notes |
|---|---|---|
| missing required capability | rejected | explicit authority denial |
| stale or forged local handle | rejected | stale spawn capability rejected |
| Malformed archive | rejected | malformed canonical payload rejected |
| mismatched `typehash` | rejected | archive validation rejects wrong typehash |
| unsupported operation executed instead of rejected | rejected | parser/runtime path rejects out-of-subset operation |

## Deferred

| Area | Status | Notes |
|---|---|---|
| broader local policy system | deferred | policy denial kind is modeled, not yet fully exercised |
| broader archive families beyond current admitted subset | deferred | later milestones |
| distributed authority and archive boundaries | deferred | later milestones |

## Exit Gate Reminder

`prototype-3` is complete when authority and archive boundaries fail closed, the rejections are externally observable, and the proof artifacts exist on disk with mechanical validation behind them.
