# Phase-two review remediation — round 1

Status: planned, findings not closed. Base GARNS `674441f`, workspace `c68813c`, reference-only Taut `5b5280e`.

The two independent reports returned NO-GO. No blind convergence: Code identified contextual depth, State identified two distinct expansion causality gaps. Finding IDs are qualified by axis.

| Finding | Disposition | Closure evidence required |
| --- | --- | --- |
| Code P2-1 | Reproduce with a finite requirement chain, then preserve selection depth across the retained-expression/source boundary without charging continuation wrappers twice. | Low-limit failure and sufficient-limit success; bounded increasing-binding failure, healthy recovery, both query orders/warm reuse; strengthen existing depth sweep. |
| State P2-1 | Reproduce both argument orders; recover through independently formable sibling expansions as well as ordinary arguments, retaining the original soft failure unless a hard sibling is found. | Both expansion orders hard; dependent-only control falls back; warm repeats and healthy recovery; no restart of completed successful siblings. |
| State P2-2 | Reproduce ordinary/indexed zipped packs; attach a decisive unequal-length witness rather than aggregate all-pack evidence. Prefer a mismatch independent of the active rejection token when one exists. | Three-pack independent contradiction remains hard across pack order and candidate lengths; genuine candidate-dependent mismatch stays soft; cold/warm, ordinary/indexed consumers. |

Deliver one merged patch inside the existing Rust resolver/test/document boundary. No parser, grammar, Taut, dependency, phase-three application or release changes. The accepted causal contract controls, not historical evaluator parity.

Focused tests must fail on the reviewed baseline where a defect is confirmed, then pass on the corrected tree. Run the resolver suite once on the settled correction to assess interaction and original growth limits. Re-review uses an exact committed tuple and original counterexamples. Because expansion recovery adds scheduler dependency edges, fresh Code/State reviewers will replace the original pair under skill step 5.5, inheriting their axis's prior findings. They classify closure and any new architectural roots; the lane owner does not self-close findings. No push is included.

## Implemented correction and focused evidence (pending reviewer closure)

- Code P2-1: selection expression, argument preparation, signature/slot, default and replay adapters now inherit their job's depth. Source-parent requests still derive depth from their own producer. Continuation bridges add no extra frame. Existing concept resource classification and contextual-limit accounting are preserved.
- State P2-1: recovery validates other concrete expansion patterns through the existing scheduler and preserves hard-over-soft precedence. The failed expansion and completed successful expansions are excluded from recovery, retaining the original failure when all other failures are soft. Unknown expansions remain pending instead of being forced concrete.
- State P2-2: length planning retains a pairwise mismatch witness separately from aggregate successful shape evidence. It prefers an independently fixed contradictory pair. A nested probe decorates only the current candidate's primary/captured formals when such a candidate permission owner exists; it no longer grants its token to unrelated lexical bindings. Canonical contexts without a candidate owner retain their existing behavior.

The initial baseline probe failed all three review counterexample tests (log `/tmp/garns-phase2-review-baseline.log`). The final depth test uses forty nested requirements, so its low limit of 64 is demonstrably below the cumulative expansion depth. The unbounded variant runs in a deadline-limited subprocess and checks a bound on task work, repeats after failure, and interleaves healthy queries.

Focused correction gates: `/tmp/garns-phase2-review-focused2.log`, 13 concept-resource tests, six formal-member tests, and five review-regression tests passed. The latter include both expansion orders, dependent-only controls, ordinary/indexed three-pack variants, different pack occurrences and lengths, both root query orders, warm repeats, finite sufficient-limit success and unbounded resource retirement. No existing graph golden changed.

Formatting and syntax checks parse nine changed Rust files, including disabled module contents; zero conditional-boundary violations. Whitespace check passes. Combined resolver verification and independent closure verdicts are still pending.

### Resource retirement follow-through

The first combined run exposed that newly reached source-budget failures during probe argument formation could be published as reusable failures. The correction now marks resource/internal failures contextual and incomplete through support preparation, scalar conversion and candidate default/replay failure storage. Source-budget failures increment the existing contextual-limit counter. Existing nested-support recovery tests are preserved unchanged and pass, including a deep failure followed by a shallow suffix that completes and allows the original deep root to reuse the completed work.

Final focused recovery log: `/tmp/garns-phase2-review-final-recovery.log` (eight existing nested-support resource tests and five regression tests pass). The bounded subprocess also exercises a specialization default that fails contextually, and asserts that each warm retry incurs a fresh resource limit rather than reusing a poisoned semantic failure.

Counterfactual evidence: `/tmp/garns-phase2-review-depth-counterfactual.log` records the final forty-step test failing when only the expression/source depth argument is temporarily restored to zero. The correction was restored byte-for-byte before the passing `/tmp/garns-phase2-review-final-focused.log` and final combined run. This is the executable isolation of Code P2-1; the initial twenty-step probe was replaced because 64 exceeds its correctly counted finite chain.

Recovery checks reuse the existing map of completed expansions directly; they do not copy or linearly rescan a growing list of completed keys. Thirteen changed Rust files pass formatting and the syntax-aware conditional-boundary check. Source digests for the final run are recorded at `/tmp/garns-phase2-review-frozen.json`; combined results will be appended after completion.
