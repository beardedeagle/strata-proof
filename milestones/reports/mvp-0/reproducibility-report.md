# mvp-0 Reproducibility Report

Regenerate artifacts:

```text
cargo run -p strata-harness --bin mvp0_emit
```

Verify:

```text
cargo fmt --all --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

Expected evidence includes `feature-declaration.json`, `run-result.json`, `observability.jsonl`, `transport.auth.success.json`, and `transport.auth.denied.json`.
