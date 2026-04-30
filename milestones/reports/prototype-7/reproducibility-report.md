# Prototype-7 Reproducibility Report

## Repository State

- closure evaluator and emitter: `crates/strata-harness`, `prototype7_emit`
- shared trust substrate: `crates/strata-artifacts`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p strata-harness --bin prototype7_emit -- milestones/artifacts/prototype-7
```

## Expectation

These commands should reproduce the current `prototype-7` closure artifact set for the current repository state.
