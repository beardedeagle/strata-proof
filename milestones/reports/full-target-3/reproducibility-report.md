# full-target-3 Reproducibility Report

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

Required gate: a checked `.str` actor program must follow `parse -> check -> typed IR -> interpreter/codegen/lowering -> Mantle source-runtime execution -> observable success/failure evidence`. Current status: verified.
