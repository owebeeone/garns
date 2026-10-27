# Backend schema IR and plugin design review checkpoint

Status: initial round returned NO-GO; remediation round 1 is under replacement dual review. No acceptance yet.

## Settled tuple

- GARNS member: `bf4ace3d39d7de73af7c3a5eb62ccccf80942609`.
- Workspace: `0243b9437a2f476648912c477fb4ac472c29cc9d`.
- Review object: `dev-docs/BackendPluginInterface.md` plus its controlling
  `BackendPluginInterface-DRAFT.md` at the member revision above.
- User authorized the checkpoint and bounded review-revision commits, without push.
- Existing `garns/frontend/module_policies.py` edit remains excluded.

## Gate and evidence

Dual peer-blind draft design review: Consistency with Surface, and Safety. The
canonical review-loop prompt template generated both filed prompts. Reviewers
inspect the same committed object and verify its tuple at start/end. No production
or general lowering implementation is accepted by this gate. The existing 42-test
result is capability-probe evidence only. Reference implementation, architecture
drafts, dependencies and public schemas do not enlarge remediation authority.

The original brief's pre-dispatch wording records preparation state. This ledger
records the completed checkpoint and dispatched round; it does not retroactively
change that committed object.

Reports will be filed verbatim before verdict merge. Any blocking findings need
one merged disposition plan, a bounded design patch and independent closure by the
originating reviewer. At most two remediation rounds; use the skill's architectural
root-cause stop rule. No new Git mutation occurs while reviewers are verifying the
settled tuple.

## Revised tuple under review

- GARNS member: `5092d883f74c822cd1b14c27f4dc31b0ee2ee211`.
- Workspace: `e3473a5f058ba3b4b4800b10950543638ae1dece`.
- Initial findings: Consistency P2-1/P2-2 and Safety P2-1/P2-2.
- Blind convergence: both independently identified the absent operation-plan input.
- One merged document patch addresses operation input, a bounded IR oracle and scoped verification.
- Fresh replacement reviewers inherit and retrace the prior findings, as required when shared interface semantics change.
- No implementation code changed in remediation. No pushes or tags were performed.
