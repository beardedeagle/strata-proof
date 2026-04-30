# Prototype-6 Reproducibility Report

## Repository State

- local revocation runtime logic: `crates/mantle-runtime-local`
- evaluator and emitter: `crates/strata-harness`, `prototype6_emit`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p strata-harness --bin prototype6_emit -- milestones/artifacts/prototype-6
```

## Expectation

These commands should reproduce the current `prototype-6` artifact set for the current repository state and corpus.
