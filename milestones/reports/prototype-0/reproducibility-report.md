# Prototype-0 Reproducibility Report

## Repository State

- reference implementation language: Rust
- workspace root: repository `Cargo.toml`
- milestone artifact root: `milestones/artifacts/prototype-0/`

## Verification Commands

```sh
cargo fmt --all -- --check
cargo test --workspace
```

## Current Expectation

These commands should succeed on a machine with a working Rust toolchain and no extra dependencies beyond Cargo itself.

## Notes

- `prototype-0` artifacts are currently curated in-repo files rather than generated outputs.
- `prototype-1` carries the follow-on generated deterministic canonical artifacts and verification evidence for the trust substrate.
