# Project Boundary

This repository should be renamed to `strata-proof`.

`strata-proof` is the proof, evidence, specification, corpus, and historical
roadmap repository for Strata and Mantle. It is not the active product
implementation repository for the Strata language and Mantle runtime.

The active product implementation should live in a separate repository named
`strata`.

## Repository Roles

`strata-proof` owns:

- versioned Strata, Mantle, harness, staging, and milestone specifications;
- historical prototype, MVP, and full-target planning material;
- generated proof and milestone artifacts;
- positive and negative corpus material used to audit claims;
- Rust harness/evaluator code that can reproduce the proof artifacts;
- selected parser, checker, typed-IR, artifact, and runtime fragments that may
  be reviewed and migrated into the real implementation later.

`strata` should own:

- the active Strata compiler, checker, lowerer, and CLI;
- the active Mantle runtime implementation;
- the executable source-to-runtime path from `.str` source into Mantle behavior;
- user-facing examples that actually compile and run;
- product acceptance tests where generated proof proxies are not sufficient.

## Non-Claims

`strata-proof` must not be presented as:

- a usable Strata compiler;
- a conforming Mantle runtime;
- a repository where arbitrary Strata programs can be written and run on Mantle;
- proof that the full Strata or Mantle specifications are implemented;
- product-readiness evidence for the future `strata` repository.

## Migration Rules

Material may be copied from `strata-proof` into `strata` only after review.
Migration should prefer small, behavior-backed slices over bulk copying.

Good migration candidates:

- specification files that remain the source of truth;
- diagnostic codes and wording that still match the implementation;
- AST, parser, typed-IR, checker, artifact, or runtime fragments after they are
  reviewed against the new source-to-runtime contract;
- positive and negative corpus cases that can be turned into real acceptance
  tests.

Do not migrate:

- generated milestone artifacts as product proof;
- scenario-only evaluator paths as runtime implementation;
- claim labels that are not backed by a real compiler/runtime path;
- publication/provenance closure language that is disconnected from emitted
  product artifacts.

## First Product Gate For `strata`

The new `strata` repository is not useful until this works end to end:

```text
examples/hello.str
  -> strata check
  -> strata build
  -> mantle run target/strata/hello.mantle
  -> observable successful execution
```

The first actor gate should add:

```text
spawn process
send message
receive or handle message
update process state
terminate normally
emit runtime trace proving the behavior happened inside Mantle
```

Until that exists, generated evidence in `strata-proof` remains reference
material rather than product implementation proof.
