# Prototype-6 Conformance Matrix

**Milestone:** `prototype-6`  
**Status:** complete baseline  
**Depends on:** `prototype-0`, `prototype-1`, `prototype-2`, `prototype-3`

## Summary

This matrix covers the admitted local revocation subset and the evidence that local revocable-future-use claims are only made for the proven subset.

## Implemented

| Area | Status | Notes |
|---|---|---|
| local revocation state tracking | implemented | local spawn capability leases can be issued and revoked |
| future-use denial after revocation is observed | implemented | revoked lease rejects future local use |
| distinction between completed use and future use | implemented | pre-revocation spawn succeeds and post-revocation spawn rejects |
| state-transition evidence | implemented | revocation rejection artifact emitted on disk |

## Rejected

| Area | Status | Notes |
|---|---|---|
| future use after observed revocation | rejected | post-revocation lease-mediated spawn rejects |
| unsupported revocation mode treated as implemented | rejected | out-of-subset mode is not admitted |
| retroactive cancellation claim without support | rejected | completed pre-revocation use remains accepted |

## Deferred

| Area | Status | Notes |
|---|---|---|
| cluster-propagating revocation | deferred | later milestones |
| shared leases | deferred | later milestones |
| broader revocable capability classes | deferred | later milestones |

## Exit Gate Reminder

`prototype-6` is complete when the implementation can make local revocable-authority claims only for the admitted subset and proves denial of future use after revocation observation.
