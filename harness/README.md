# Harness

This tree is for the Strata evaluation harness implementation.

Suggested ownership split:

- `runner/` — task execution, iteration handling, and result assembly
- `oracles/` — build, semantic, runtime, and review oracle implementations
- `metrics/` — metric derivation logic and aggregation helpers
- `redaction/` — publication filtering and redaction-policy handling
