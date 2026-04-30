# Prototype-3 Reproducibility Report

## Repository State

- archive and typehash logic: `crates/strata-artifacts`
- local authority boundary: `crates/mantle-runtime-local`
- evaluator and emitter: `crates/strata-harness`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p strata-harness --bin prototype3_emit -- milestones/artifacts/prototype-3
```

## Expectation

These commands should reproduce the current `prototype-3` artifact set for the current repository state and milestone corpus.

## Notes

- `prototype-3` is complete as a local authority/archive/fail-closed milestone only
- later work may introduce a fuller policy-denial exercise path without invalidating the current milestone closure
