# Consolidated graph transport — review ledger

Status: both replacement reviewers reported GO on root `4a7ca5ef8b7d925ee5c425769b2df9f778f7fb7f`, GARNS `5f4640ec4c42b266c80208f1f993521163e6b7e8`; this accepts the design at that tuple only. The subsequent operator-directed single-format amendment requires its own settled verdict before implementation starts.

The complete reports are filed verbatim as ReviewConsistency-Replacement.md and ReviewSafety-Replacement.md. Consistency found no open issues. Safety found no blockers and one P3: routine links were incorrectly called part of the committed baseline. Both independently closed the old process STOP against the explicit renewed operator directive and retraced continuation, failures, identity, inventory and ownership counterexamples.

No implementation or production cutover was reviewed. The original component object's two remediations and the later namespace STOP remain recorded. The operator expressly chose consolidated redesign, then authorized implementation after both replacement axes return GO. No automatic future cap reset is implied.

## Operator-directed amendment after those reports

The operator rejected parallel compatibility paths. The contract now specifies one current format, unsupported-version rejection and migration of all 22 existing graph snapshots. This supersedes retained-v1 readers, producers, downgrade and parallel golden obligations. It does not waive semantic parity, malformed-input rejection, stable identities or source acceptance.

The same patch corrects Safety P3-1 by listing the two nullable FieldDetails routine sequence links as proposed additions and correcting the API ledger. Closure is for the next Safety-axis reviewer to verify against the original pinned FieldDetails counterexample; this ledger does not self-close it.

Because the operator changed a compatibility rule, the review-loop skill requires a fresh pair to replace the finished reviewers. Their remit is the amended contract, with the prior GO proofs and original finding closure inherited; they must not reopen unrelated requirements without a concrete defect. This is an operator scope amendment, not a new architectural root found by the prior review, and does not erase the cap history.
