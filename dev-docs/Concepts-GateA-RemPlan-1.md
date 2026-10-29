# Concepts Gate A remediation 1

Status: planned correction; findings remain open until independent verification.
Reviewed tuple: workspace cec570ff711cfca090a42a9c030e9347e79d5c67; member
30bb6efe5777a54b350d6a5b1eba2742317b85ea. Both verbatim reports are filed.
This is the first remediation round of the maximum two authorized rounds.

| Finding | Disposition and owner | Closure evidence |
|---|---|---|
| Code P2-1 | Enforce authored local/family guards on concrete non-template modules in the promoted adapter; preserve true/false semantics and positions | Both routes, local/family true and false on no-parameter module |
| Code P2-2 | Bind named callable arguments against signature before probe type validation, including unknown/duplicate/missing/conflicting bindings | Correct/reordered calls pass; unknown and duplicate names reject with expected classification |
| Code P2-3 | Preserve genuine guarded duplicate detection using position-independent, formal-aware condition identity | Identical full/alpha-renamed partial guarded duplicates fail even on unrelated use; distinct guards retain filtering/ambiguity |
| State P2-1 | Use shared noncomputing operand-type validation for supports rather than promoted traversal alone | Closed malformed arithmetic/not/and/comparison hard-fail; dependent invalid expression rejects specialization and falls back |
| State P2-2 | Candidate supports calls the same validity service, not resolve_constant on whole operands | supports division-by-zero succeeds without computation; evaluate retains unsupported diagnostic; instrumentation verifies no operand computation |
| State P2-3 | Candidate adapter carries active nested probe environment/tokens into every operand lookup and resulting type errors | Original dependent mixed-kind fixture falls back with recorded rejection; independent equivalent remains hard |

The common validity service performs type checking, not value evaluation or
Boolean guard interpretation. The existing value evaluator remains the sole
constant evaluator and condition composition owner. Representation callbacks
resolve references/calls and preserve causal evidence. No runtime execution,
component allocation, unrelated numeric evaluator extension or backend change.

The shared validity entry point changes the reviewed call graph. Following the
review-loop rule, the next round uses two fresh reviewers replacing the original
pair, with each inheriting and rerunning all original findings on its axis.
There is one merged patch and one settled revision, not per-finding landings.
Gates B/C remain blocked until Gate A receives dual GO.
