# Rust resolver Gate 0: merged verdict

**Status: NO-GO at round 1.** Object: `garns` commits `ad0cc73..6f7fa8e` (Phases 0-1) and the gate document RustResolver-Gate0-Checkpoint.md at `8042c21`. Reviews: [Consistency](RustResolver-Gate0-ReviewConsistency.md) NO-GO (0 P0, 0 P1, 1 P2, 7 P3) and [Safety](RustResolver-Gate0-ReviewSafety.md) NO-GO (0 P0, 0 P1, 7 P2, 6 P3), both filed verbatim. Prompts: [Consistency](RustResolver-Gate0-PromptConsistency.md), [Safety](RustResolver-Gate0-PromptSafety.md). Both reviewers pre-commit to GO on a revision that resolves their P2 findings as specified. Merged by the session that drafted the continuation instructions; it did not build the reviewed code. 1 November 2026, 03:45 AEDT.

## What held

Both reviewers reproduced, on this Mac, the measurements that decide the stack and time targets: 928 B per level for both shapes at every depth, against 8 KB; at most 11.3 µs per level at 65,536 levels, against 20 µs; work counters linear at 8.00 and 9.00 units per level with 4.00x growth. Both confirmed the grammar table (1,375 rules, 2,936 states, strict LALR, `grammar_sha256` matching `grammar.lark`), the 198 carried-over programs, that no new external dependency was added, and that valid pre-D1 programs parse identically. No P0 or P1 was found on either axis.

## Blocking roots

The two axes' findings merge into seven distinct blocking roots. "Both axes" marks blind convergence, the strongest signal the process produces.

| Root | Findings | Axes | Correction |
|---|---|---|---|
| G0-1 Go was declared with the Python handoff target missed at 1,024 levels, instead of stopping to re-plan | Consistency P2-1 and P3-1; Safety P2-7 | **Both** | Re-measure with resolution time alone as the denominator and previous results freed outside the timed window, record every shape and depth, and measure realistic result sizes; or record the miss and an operator re-plan |
| G0-2 The R8 reference fix caps every declared-type chain at 32 steps, so valid chains of distinct declarations longer than 32 are rejected | Safety P2-1; related Consistency P3-5 (only one of the two changed guards is tested) | Safety | Bound repeats of the same declaration instead of total chain length, with boundary tests for both guards; or list the cap as an approved difference |
| G0-3 The harness's order-free comparison renumbers hash IDs per entry, so entries that differ only in which instance they reference collapse into one | Safety P2-2; Consistency section 3 records the same mechanism as an unverified limitation | **Both** | Give entries report-wide, order-independent identities, with a harness self-test |
| G0-4 `dependent_obligations` is compared as a set, though its order and count become the order and count of CLI `E_INCOMPLETE` diagnostics | Safety P2-3 | Safety | Compare it as an ordered first-occurrence sequence, or obtain an approved R6 change; pin the CLI order with a test |
| G0-5 D1 syntax reaches the supported Python validator with no fail-closed handling: pack indexing is silently ignored and pack formals dropped | Safety P2-4; Consistency P3-6 records the same interim behavior | **Both** | Until the switch-over, reject every D1 role in the Python frontend with one positioned diagnostic, and give step dispatch a default error branch |
| G0-6 The depth counter does not bound stack use per counted level, so the 16 KB-per-level sizing is not overflow-proof by construction | Safety P2-5 | Safety | State the sizing rule against worst-case stack per counted level, measured in every build profile, or count every repeating entry |
| G0-7 The sized thread and panic catch cover only resolution; rendering and accessors run unprotected on the Python thread, and a panic there escapes as `PanicException` | Safety P2-6 | Safety | Run every recursive traversal of results inside the protected boundary, convert panics in every binding entry point to `E_INTERNAL`, and correct the crate README |

## Non-blocking findings

| Topic | Findings | Disposition proposed |
|---|---|---|
| Post-approval plan amendments are unmarked, and plan section 8 still states the superseded canonicalization | Consistency P3-4; Safety P3-3 (**both axes**) | Mark each amendment with its date and status, reconcile section 8, and obtain the operator's ratification (decision request D-8) |
| The Phase 0 freeze excludes the Phase 1 grammar change and is not enforceable | Consistency P3-6; Safety P3-2 (**both axes**) | Restate the freeze as paths plus allowed change classes; fixed together with G0-5 |
| The D1 acceptance tests cover only part of section 5.1 | Consistency P3-2; Safety records the same forms in its invariant analysis | Ledger rows exist in the Later phases section; add the missing parse cases in the remediation revision |
| The candidate-route inventory omits the internals class and some planned files | Consistency P3-3 | Extend the inventory before Phase 7 |
| The baseline cannot be verified later | Safety P3-1 | Record digests, engines and the wheel fingerprint per recording |
| R3 has no category for decided P0-1 differences | Safety P3-4 | Plan amendment for the operator (D-8) |
| The parser linearity guard is weaker than R2 | Consistency P3-7 | Bound the clock at 6x and add a children-visited counter |
| Thread-spawn failure behavior is unspecified; the default reserves about 1.02 GiB | Safety P3-5 | Specify the spawn-failure diagnostic; pin the toolchain |
| Pack interning is quadratic under constructible hash collisions | Safety P3-6 | A collision-resistant deterministic hash, or a documented R1 exception |

Both reviewers also recorded, outside scope, that the seven Gate 0 commits carry an AI co-author trailer; this is finding X-4 in RustResolver-Continuation-Findings.md.

## Next step

Gate 0 remediation needs the operator's authorization and budget (continuation instructions, revision 2, Stage 0 step 7), and several corrections change reference-only components: the Python reference (G0-2, G0-5), the report harness (G0-3, G0-4) and the PyO3 boundary (G0-7). The request is D-7 in RustResolver-DecisionRequests.md; the operator rulings the findings require are D-8. Remediation is one merged revision; the same two reviewers re-verdict it; at most two remediation rounds.
