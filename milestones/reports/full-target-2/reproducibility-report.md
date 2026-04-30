# full-target-2 Reproducibility Report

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

Repository, semantic, provenance, and attestation artifacts must bind the same source identity that later executes. Artifact possession, semantic manifests, and edit plans do not satisfy the source-to-runtime execution gate by themselves.
