# full-target-7 Reproducibility Report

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

Closure gate: `full-target-7` cannot publish a full-target claim unless the closure bundle includes provenance-bound evidence that a checked `.str` actor program executed through Mantle and produced observable success/failure evidence. Current status: verified.
