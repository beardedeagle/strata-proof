# Prototype-5 Reproducibility Report

## Repository State

- CT checker logic: `crates/strata-checker`
- parser and lowering path: `crates/strata-parser`, `crates/strata-typed-ir`
- evaluator and emitter: `crates/strata-harness`, `prototype5_emit`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p strata-harness --bin prototype5_emit -- milestones/artifacts/prototype-5
```

## Expectation

These commands should reproduce the current `prototype-5` artifact set for the current repository state and corpus.
