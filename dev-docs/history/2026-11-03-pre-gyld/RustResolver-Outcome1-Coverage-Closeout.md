# Outcome-one scheduler coverage closeout — 2 November 2026

## Boundary and disposition

This pass follows the operator's request to finish the finite variadic coverage
closeout after GARNS `f37cd7d` / workspace `761a438`. It changes only
`native/resolver`, synthetic tests and these development notes. Grammar/parser,
syntax/values, Python and external dependencies remain reference-only. No new
old-evaluator tests, fallback, golden answer changes or acceptance exceptions
were introduced. The initial operator instruction deferred review and authorized
committing/pushing the tested checkpoint. The operator then requested independent
review and correction of its findings on the resolver-unification lane.

The requested finite scheduler coverage is implemented and passing. That covers
the four previously held semantic obligations, the recorded family-result and
alias-pattern default cases, and recursive formed-family forwarding growth.
Independent review identified three correctness defects beyond the original
finite cases. Their corrections now pass the affected review; see the current
[repair handoff](ResolverUnification-Review-Repairs.md). Formal acceptance remains
separate from this implementation and coverage evidence. It does not close ARCH rows, remove
the production legacy entry, or establish a complexity bound for arbitrary
programs. Those are distinct from the completed finite tests below.

## Failing-before evidence and repairs

Seven active tests initially failed against the checkpoint. All use
`resolve_scheduled`, query both orders, repeat warm and require empty root and
nested legacy-route audits. The four formerly held obligations now live under
their original names in `tests/g6au_decisions.rs`, migrated to the strict
scheduler entry and unignored. The family/default cases remain in
`tests/variadic_closeout.rs`; their duplicate held-case replacements were removed.

| Obligation | Baseline failure | Scheduler repair |
| --- | --- | --- |
| P3-046 / D-17: known zip mismatch beside an unknown third pack | Unsupported causal expansion | Shared lexical planning retains known sources before deferring; causal shape evidence owns the mismatch. Unapplied nested modules retain their enclosing bindings. |
| P3-089 / D-17: known negative index beside an unknown list | Incorrect pending success | Existing bounded index policy rejects an independently invalid index before deferral. |
| P3-089 / D-17: known non-list beside an unknown index | Incorrect pending success | The same index policy checks the known receiver independently. |
| P3-175 / D-15: Integer, Boolean and Text candidates | False duplicate specialization | Existing registration identity includes alpha-normalized formal constraints, in pattern-variable order. Equivalent renamed typed patterns still collide. |
| Family-result surface with a formal default | Explicit scheduler unsupported result constraint | The formal contract binds first, forwards completed arguments, then requests the constraint and its member dependencies in the same graph. |
| Variadic family-result surface | Unsupported pending expansion during signature formation | Symbolic expansion segments retain their source order until concrete; the completed family contract binds the captured pack. |
| Omitted formal-family default in an alias pattern body | Specialization arity error | Nested pattern applications complete omitted defaults in the formal contract, including references to earlier arguments. Root specialization headers still require explicit patterns. |

The index and registration changes are corrections in their shared policy
owners; they are not migrations or evidence from testing the old evaluator.
Structural compatibility now exposes its classification, public requirements and
post-member validation as shared policy helpers. The scheduler continuation
requests existing symbol/member/signature nodes to discharge those obligations;
it does not invoke the recursive resolver. Only completed semantic results enter
the existing compatibility cache; neither provisional coinductive success nor
caller-specific failure diagnostics/permissions are cached. A worklist preserves member order and
early failure without recursive evaluation or a second selection mechanism.

Unknown expansions produce structured `PendingApplication` segments, not empty
packs or successful concrete results. Independent written errors are still
formed and reported. The ordinary completed-binding path remains the existing
resumable binder.

## Additional controls

The closeout coverage has 13 active scheduler tests, with no ignores: four
original decision tests plus nine tests in `variadic_closeout.rs`. Beyond the
seven reproductions it checks:

- Shared contract results reuse the existing semantic compatibility cache; a
  different expected surface in another binding context is checked separately.
- Alpha-renamed, reordered free declarations with equivalent typed patterns
  remain duplicate declarations.
- A result-contract mismatch or missing required member is reported before an
  unrequested broken later member is evaluated.
- Later formal-family defaults see earlier bound parameters in order.
- An omitted fixed default preceding an empty pack forms an alias pattern.
- Pending expansions preserve their written prefix/suffix, and do not hide an
  independently invalid written argument.

Both declaration orders are tested for the three differently typed candidates.
The index cases include genuinely pending and fully bound controls. Family
result checks include matching and mismatching surfaces, defaulted and explicit
arguments, and a variadic result. The ten existing golden source/expected pairs
remain unchanged and strictly scheduler-only: 140 expected rows, both query
orders and warm repeats, with root and nested legacy-route audits empty.

## Recursive forwarding and measured work

`tests/scheduler_growth.rs::recursive_formed_family_forwarding_shares_captured_tails`
recursively peels a pack through a module-family forwarding alias. The formal
family receives its completed slots, then forwards captured value/use pack
views directly. Neither the forwarding step nor `ApplyFormed` enumerates a
shared tail into a new array. There is no new Store representation change.

At 64 -> 256 elements every collected counter grows by **at most 4.00x**.
Representative measurements:

| Counter | 64 | 256 |
| --- | ---: | ---: |
| Value backing elements stored | 324 | 1,284 |
| Value elements hashed | 324 | 1,284 |
| Value traversal | 585 | 2,313 |
| Semantic structural storage | 1,441 | 5,665 |
| Retained use records | 6,824 | 27,176 |
| Use-environment steps | 6,603 | 26,379 |
| Source cache entries | 593 | 2,321 |
| Peak source dependency keys | 1,438 | 5,662 |

Warm repeats add no expansion elements, selection records, scalar operations,
pack elements or value/semantic/causal backing storage. The test includes all
existing counter and pack-work collections, not just scheduler executions.
It uses the existing 4.5x gate, retaining the operator-approved 6x allowance
only for the two named reporting-cache counters. The measured new shape does
not need that allowance.

## Verification

After the operator-directed test alignment, the affected targets pass **22 tests,
0 failed, 0 ignored**: 13 in `g6au_decisions` (including the four newly unignored
scheduler cases) and nine in `variadic_closeout`. No resolver implementation or
expected outcome changed during this alignment. The larger validation below
predates this test-only consolidation; its 13 closeout cases now span the two
files as described above.

- Broad resolver regression: **450 passed, 0 failed, 5 existing ignores**, across
  48 result records. This precedes the final small memo-reuse correction and its
  additional test; the affected targets were then rerun on the final code below.
- Final affected debug targets: **51 passed, 0 failed, 0 ignored** (28 scheduler
  acceptance, 13 closeout, 10 growth).
- Final strict scheduler/closeout tests with exact-composition verification:
  **41 passed, 0 failed, 0 ignored**.
- Final release growth: **10 passed, 0 failed, 0 ignored**.

Growth runs use normal execution. An auxiliary attempt to run the entire growth
target under the eager-comparison verification environment failed its measured
work checks; that mode deliberately performs extra reference work. It is not
used as performance evidence. Verification and measured-growth invocations are
kept separate, with the existing explicit history-comparison test still active.
No performance gate was changed.

Formatting/syntax and whitespace checks cover the modified Rust files. No new
conditional-compilation attributes or unbraced control-flow bodies were added.

## Remaining work and deferred review

- Independent review of the named X-14/X-15/X-17 repairs is complete. The three
  coverage findings (R1–R3) have corrected, affected-reviewed implementations in
  the new lane. Global finding/acceptance states are not silently promoted to
  closed; the current repair handoff records final validation provenance.
- The four original semantic tests are now active scheduler-only tests, with
  both query orders, warm repeats, pending/concrete controls and empty root/nested
  legacy-route audits. Duplicate replacements were consolidated. The only
  remaining ignored resolver test is the load-sensitive environment clock check.
- Outcome two still owns production switchover, unsupported general resolver
  forms, retirement of duplicate implementations/caches, and legacy consumers.
  The previously recorded direct scalar alias `supports_expr` limitation remains
  separate from these variadic closeout cases.
- Outcome three still owns Rust graph production, application integration and
  end-to-end acceptance. Inheritance, assertions and typed-null drafts were not
  implemented by this pass.
- The older storage-primitive 8x structural-work allowance and mixed proof
  transforms remain separate limitations documented in the preceding handoff.
  Neither was approved or disguised as a 4.5x result here.
