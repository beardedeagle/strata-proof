# mvp-1 Evidence Summary

`mvp-1` adds narrow remote execution and artifact admission.

Evidence:

- `remote-send.accept.cluster.basic.str` covers remote send commit-or-return behavior.
- `remote-spawn.accept.cluster.basic.str` covers `RemotePid<P>` creation after target acceptance.
- `artifact-admission.accept.cluster.pre-shared-artifact.str` covers signed, fresh, policy-admitted artifact execution.
- Negative corpus entries cover `artifact_admission_denied` for unsigned, stale, and policy-denied artifacts.
- `observability.jsonl` records remote spawn, remote send, and artifact-admission outcomes.

Boundary:

- Remote execution depends on `mvp-0` transport authentication.
- Repository-backed artifact fetch and upgrade remain out of scope.
