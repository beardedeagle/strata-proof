# Prototype-4 Reproducibility Report

## Repository State

- IFC checker logic: `crates/strata-checker`
- parser/lowering path: `crates/strata-parser`, `crates/strata-typed-ir`
- evaluator and emitter: `crates/strata-harness`, `prototype4_emit`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p strata-harness --bin prototype4_emit -- milestones/artifacts/prototype-4
```

## Expectation

These commands should reproduce the current `prototype-4` artifact set for the current repository state and corpus.
