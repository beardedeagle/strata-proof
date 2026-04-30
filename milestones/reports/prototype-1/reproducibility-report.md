# Prototype-1 Reproducibility Report

## Repository State

- reference implementation language: Rust
- trust substrate crate: `crates/strata-artifacts`
- emitted milestone artifact root: `milestones/artifacts/prototype-1/`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo run -p strata-artifacts --bin prototype1_emit -- milestones/artifacts/prototype-1
```

## Expectation

These commands should reproduce the current `prototype-1` milestone artifact set for the current repository state.

## Notes

- the current verification profile is `prototype.integrity.sha384.v1`
- the current milestone is complete as an artifact trust substrate for the implemented subset
- later work may replace the current integrity-binding attestation profile with stronger signature-backed attestation without invalidating the milestone ordering
