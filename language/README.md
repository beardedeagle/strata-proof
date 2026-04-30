# Language

This tree is for Strata language proof surfaces, historical implementation
fragments, and migration candidates. It is not the active source-language
implementation tree for the future `strata` product repository.

Code or design material from this tree should be reviewed before migration into
`strata`; do not bulk-copy it as if it already implements the language.

Suggested ownership split:

- `syntax/` — parser, formatter, lexer, AST, and surface grammar work
- `typing/` — type checking, ownership, borrowing, and typed IR work
- `effects/` — exact effects, may-behaviors, and determinism analysis
- `security/` — IFC, checked constant-time, revocation-facing static analysis, and capability typing
- `archive/` — archive derivation, `typehash`, and validation-before-access logic
