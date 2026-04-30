# Runtime

This tree is for Mantle runtime proof scaffolding, historical implementation
fragments, and migration candidates. It is not the active Mantle runtime tree
for the future `strata` product repository.

Code or design material from this tree should be reviewed before migration into
`strata`; scenario-backed proof paths do not count as a conforming runtime.

Suggested ownership split:

- `process/` — process lifecycle and `ProcResult` realization
- `mailbox/` — mailbox policy, acceptance, and delivery semantics
- `scheduler/` — stepping, fairness, safepoints, and progress behavior
- `authority/` — runtime capability validation and denial surfaces
- `distribution/` — remote execution, transport, membership, and other distributed surfaces when admitted
