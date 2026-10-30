# Square-bracket templates — remediation round 1

Reviewed tuple: workspace 1ba4c8834245bd67b56d4ca0cbceef74e1fd7549,
member 45a74c1e107a85ecc2ff3912ee19808ae5171afe.

Both original reports are filed verbatim. Their NO-GO findings are three
localized correctness roots; no architectural redesign or new feature is
required. This is the first of at most two remediation rounds under review-loop.

| Axis/finding | Correction | Regression evidence |
| --- | --- | --- |
| Code P2-1 | Remove both spelling-based identity receiver shortcuts. Lexical lookup selects the receiver before application/index dispatch; builtin identity remains available through its normal binding. | Exact local identity list example, the same receiver inside supports, and positive builtin identity[Rows], each through both engines. |
| Code P2-2 | Header recognition uses significant tokens, excluding comments while retaining their source offsets. Comment bytes remain unchanged. | Exact comment-separated header, comments between header tokens, misleading delimiter text inside comments, partial specialization and recipe headers; converted source parses in both engines. |
| State P2-1 | Dereference the receiver for catalogue/list key classification, while preserving the original observation/reference and combining its dependency evidence with resolved receiver, element and index causes. | Direct, single-alias and chained-alias Text catalogue keys in both engines, plus retained rejection of Text list indexes. |

The grammar and generated native table do not change in this correction.
All 12 bracket/migration methods and 22 protocol methods pass after the patch.
A new full unit run will cover the corrected tuple; public parser parity is
unchanged because parser bytes are unchanged. Public semantic checks are rerun
because receiver resolution changed. Baseline result remains 201/201 parser
parity and 12/13 semantic/inventory checks, with TenantMind's known constant
argument error. TacticalRMM passes the current inventory check.

No new scope is adopted. Both original reviewers independently re-run their
counterexamples and check the focused diff on the new pinned tuple. Lane merges
remain deferred until GO/GO and final verification.
