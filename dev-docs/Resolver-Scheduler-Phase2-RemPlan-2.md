# Phase-two review remediation — round 2

Status: planned; State P2-1 remains open. Base GARNS `5fe2d0a`, workspace `c295c79`; Taut remains reference-only at `5b5280e`.

Round two verdict merge: Code GO (Code P2-1 closed); State NO-GO (State P2-2 closed, State P2-1 incompletely repaired). State explicitly classifies the pending-route bypass as the original sibling-recovery root, not a new architectural root. No blind convergence on a new defect. This is the second remediation under the review-loop cap.

| Finding | Disposition | Closure test |
| --- | --- | --- |
| State P2-1 | Reproduce the Holder/unknown-pack fixture, then route soft prefix/suffix formation failures in pending application binding through the same mandatory sibling recovery. Keep pending expansions symbolic and reuse completed expansion results. No change to accepted semantics or dependency scope. | Permute pending, dependent-failing and hard siblings; include expansion and ordinary hard siblings, dependent-only controls, concrete outer bindings, cold/warm and healthy-query recovery. Original concrete-only regression must still pass. |

Code P2-1 and State P2-2 remain closed only for their reviewed correction and must retain their regression controls. Editable code is the pending application binder, its common recovery helper where necessary, synthetic tests and review records. Taut, parser, grammar, dependencies, phase-three Python consumers and release remain reference-only.

No source mutation is made while independent reviewers inspect a revision. The original pending counterexample will fail before the fix and pass afterward. The existing combined resolver run continues against the frozen first-correction source revision; any final delta verification will identify its exact revision and coverage separately. The correction must receive an independent settled-tree closure verdict; the implementer cannot self-close it. No push is included.

## Combined-gate findings within the prior correction

The completed `/tmp/garns-phase2-review-all-final.log` at `5fe2d0a` failed three tests in two targets: `g6au_retained_supports_edges::dependent_child_argument_waits_without_scheduling_a_child_selection`, and two `retained_structural_paths` tests for lexical captured support inputs. The broad probe-environment restriction in the State P2-2 correction prevents a successfully supplied lexical actual from granting the child probe its normal permission. This is not acceptable; existing expected results remain unchanged.

Disposition: restore existing general probe decoration and instead remove the nested probe's extra token only from zip-mismatch witnesses when deciding whether that failure actually depended on the enclosing candidate's inputs. Preserve recipe markers and the original aggregate evidence for successful formation. This confines the repair to the length-failure boundary while restoring accepted child-support behavior. Reviewers must assess the root classification and this corrected boundary independently.

Closure gates add both failed targets, original ordinary/indexed zip controls, nested-support permissions, and the full combined resolver matrix on the final settled correction. The unsuccessful first-correction combined run is retained as evidence and is not represented as passing.

## Implemented correction (closure pending)

The new pending regression failed on `5fe2d0a` with an unexpected successful fallback (`/tmp/garns-phase2-review-pending-baseline.log`). Pending binding now returns every formation failure to the common recovery boundary. Its completed expansion map is shared with that boundary and retains already consumed expansion records; unknown shapes remain symbolic. The previous finish-only recovery loop is removed in favor of this one boundary covering prefix, driver, finish and suffix exits.

General probe decoration is restored. Zip mismatch evidence alone removes the nested probe's added token and restores it only when the witness carries the enclosing candidate's permission. Recipe markers and other tokens remain intact; successful aggregate shape evidence is unchanged. The bounded iterative DAG walk memoizes per witness and prunes shared subgraphs through existing token-membership caching. No host-language/public API, grammar, parser or Taut change is involved.

`/tmp/garns-phase2-review-round2-focused.log`: five support-edge tests, ten structural-path tests and six review-regression tests pass (21 total; the subprocess's nested result is not counted twice). This includes the previously failing three tests unchanged, all pending/dependent/hard permutations, ordinary and expansion siblings, concrete outer bindings and cold/warm recovery controls. The final combined command is running in `/tmp/garns-phase2-review-round2-all.log` on frozen sources recorded in `/tmp/garns-phase2-review-round2-frozen.json`. Twelve Rust files differ from the originally reviewed `674441f`; all pass formatting, syntax-aware conditional-boundary checks and whitespace checks. No golden was regenerated.

Independent verdicts and the combined run's final exit status remain required before acceptance. This is remediation round two; a third new architectural root would stop the lane under the skill rather than authorize another architectural patch.
