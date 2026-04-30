# Prototype-2 Evidence Summary

## Scope

This report summarizes the evidence for the local semantic kernel milestone only.

## Corpus Inputs

- `milestones/corpus/prototype-2/positive/parser.accept.local.roundtrip.str`
- `milestones/corpus/prototype-2/positive/checker.accept.local.basic-kernel.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.send-spawn.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.panic-no-replay.str`
- `milestones/corpus/prototype-2/positive/runtime.accept.local.supervision-restart-new-pid.str`
- `milestones/corpus/prototype-2/negative/parser.unsupported_feature.local.out-of-subset.str`
- `milestones/corpus/prototype-2/negative/checker.runtime_invariant_failed.local.invalid-kernel.str`

## Code Evidence

- real parser and formatter for the admitted subset
- AST to typed-IR lowering
- reduced checker for the admitted local kernel
- local runtime kernel with bounded mailbox, local send/spawn, panic/no-replay, and restart-new-pid behavior
- generated `run-result.json` from the current evaluator

## Generated Proof Artifacts

- `milestones/artifacts/prototype-2/feature-declaration.json`
- `milestones/artifacts/prototype-2/run-result.json`

## Expected Outcomes

- parser roundtrip succeeds on the positive parser corpus
- checker succeeds on the positive checker corpus
- local runtime send/spawn scenario succeeds
- consumed message is not replayed after panic
- supervised restart produces a new process id
- parser rejects out-of-subset syntax
- checker rejects the invalid local kernel
