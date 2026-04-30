# full-target-1 Reproducibility Report

Required commands:

```sh
cargo run -p strata-harness --bin fulltarget_emit
cargo fmt --all --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

Current evaluator status: `passed`.
Current closure status: `passed`.

Generated artifacts must match `strata_harness::full_target_expected_outputs()`.

## Source-To-Runtime Execution Gate

The accepted distributed actor syntax must be a real input to later execution, not a syntax-only endpoint. `full-target-1` cannot be treated as final language progress unless its accepted checked `.str` actor surface lowers into typed IR that the `full-target-3` source-to-runtime execution gate can consume.
