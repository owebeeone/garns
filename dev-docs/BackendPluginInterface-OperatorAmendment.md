# Backend design review — operator clarification

28 October 2026, during round 1. The settled object remains unchanged.

The user clarified that the initial IR need not be perfected or exhaustively
frozen before implementation. IR generation and lowering can reveal issues to
iterate. This review is a draft-design gate: incomplete full IR detail alone is
not grounds to demand a general model specification or broad implementation now.
Concrete contradictory semantics, invalid admission claims and scope violations
remain reviewable.

The user also expressed interest in compiling suitable GARNS functions into
PostgreSQL stored routines. This is an extension-point design consideration for
the current review, not authorization to implement server routines mid-review.
A routine lowering choice must preserve typed arguments/results, effects,
transaction contract, authority and required host bindings. PostgreSQL functions
and procedures have distinct invocation/result/transaction behavior; the backend
must choose an admitted form rather than rename every function to a procedure.

The lane owner sent this human steering equally to both peer-blind reviewers.
Neither reviewer received the other's current-round report or the owner's
suspicions. No checkpoint revision moved as a result of this amendment.
