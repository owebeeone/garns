# Backend design remediation — round 1

Status: dispositions proposed; closure belongs to independent reviewers.

Both initial axes returned NO-GO. They independently identified the missing
operation-input channel. Four findings reduce to three correction areas:

| Finding | Disposition | Correction | Closure case |
| --- | --- | --- | --- |
| Consistency P2-1 | Accept | Explicit lowering request purpose and selected-plan bundle, retained in artifact identity | Same schema/mapping, independent versus atomic operation contracts; standalone MongoDB differs |
| Safety P2-1 | Accept, same root | Same correction as Consistency P2-1 | Missing plans cannot confer operation readiness |
| Consistency P2-2 | Accept, bounded | Linked initial IR slice with tagged types/expressions, presence/default semantics and validation rules | Complete arithmetic model plus four malformed/unsupported variants |
| Safety P2-2 | Accept | Scoped verification evidence, identity/generation validity and invalidation/replacement rules | SQLite A passes, replacement B fails; mutation invalidates previous evidence |

The user explicitly allows an evolving IR. The slice is a small common conformance
oracle, not an exhaustive schema format or requirement to implement it now.
Stored routines remain a future extension point. The reference scaffold still
implements capability probes only; no runtime, frontend or backend code changes
are authorized or made in this design-remediation round.

These corrections make shared input and evidence semantics more explicit. Under
review-loop Step 5.5, use a fresh replacement pair for the revised interface.
Each replacement inherits both original findings on its axis and must retrace the
original counterexamples. This is remediation round 1, with exactly two reviewers;
no supplementary reviewer is authorized. Initial reports stay verbatim.
