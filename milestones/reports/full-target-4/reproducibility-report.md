# full-target-4 Reproducibility Report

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

IFC, constant-time, and revocation claims must attach to the same checked `.str` actor source-derived runtime path. Security-profile evidence cannot close by proving isolated checker or runtime fixtures that are disconnected from executable `.str` actor source. Current status: verified.
