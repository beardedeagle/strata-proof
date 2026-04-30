# mvp-3 Reproducibility Report

Regenerate artifacts:

```text
cargo run -p strata-harness --bin mvp3_emit
```

Verify:

```text
cargo fmt --all --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

Expected evidence includes `feature-declaration.json`, `run-result.json`, `observability.jsonl`, `backend-model.json`, and `revocation.state-transition.cluster.future-use-denied.json`.
