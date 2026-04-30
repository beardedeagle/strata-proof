# full-target-5 Reproducibility Report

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

Upgrade evidence must apply to source-declared actor behavior on the source-to-runtime path. A runtime upgrade fixture does not satisfy the gate unless the admitted upgrade is derived from checked `.str` source and the executable transition remains observable.
