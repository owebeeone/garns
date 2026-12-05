# Backend schema IR and plugin design review checkpoint

Status: bounded draft design accepted after two remediation rounds; both final axes reported GO.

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

## Accepted-through tuple and final merge

- GARNS member: `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5`.
- Workspace: `9d41fc2241380a883232da603bf0de8d0451ebc5`.
- Consistency and Safety both reported GO in their `-Review*-3.md` reports.
- All original findings were independently closed. Both replacement axes then
  independently found the same non-architectural Derived destination-type omission,
  corrected in the second document-only remediation round and independently closed.
- No findings remain open at this bounded design gate.
- AcceptedContent.json records hashes of the reviewed design and IR slice.
  Final evidence filing changes no reviewed contract bytes.
- The 42-test implementation baseline is unchanged; design reviews retraced
  contract cases and did not run a general IR validator or real databases.
- The existing frontend direct-insert coverage defect is still an out-of-scope
  follow-up, not silently repaired or certified by this design review.
- No push, tag or merge was performed. New implementation requires its own scope.
