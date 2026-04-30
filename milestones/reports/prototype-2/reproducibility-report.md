# Prototype-2 Reproducibility Report

## Repository State

- parser crate: `crates/strata-parser`
- typed IR crate: `crates/strata-typed-ir`
- checker crate: `crates/strata-checker`
- local runtime crate: `crates/mantle-runtime-local`
- harness emitter: `crates/strata-harness/src/bin/prototype2_emit.rs`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p strata-harness --bin prototype2_emit -- milestones/artifacts/prototype-2
```

## Expectation

These commands should reproduce the current `prototype-2` run result for the current repository state and corpus files.

## Notes

- the current feature declaration remains the same prototype-local feature declaration introduced earlier
- `prototype-2` is complete as a local semantic kernel milestone only
