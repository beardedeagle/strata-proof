# mvp-2 Reproducibility Report

Regenerate artifacts:

```text
cargo run -p strata-harness --bin mvp2_emit
```

Verify:

```text
cargo fmt --all --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

Expected evidence includes `feature-declaration.json`, `run-result.json`, `observability.jsonl`, and `observability.schema.json`.
