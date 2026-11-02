# Phase two: one scheduler-driven Rust resolver

Status: **phase-two Rust migration accepted after the separately authorized canonical zip repair at GARNS `23c5bc19`.** The historical review stop is preserved in `Resolver-Scheduler-Phase2-ReviewVerdict.md`; its known blockers now close through the accepted design and follow-up implementation. Both final implementation reviewers report GO with zero open findings. See [the follow-up acceptance](Resolver-ZipFailure-Implementation-ReviewVerdict.md) for the exact tuple, two remediation rounds and correctly attributed verification. Phase-three application migration and release remain separate.

## Authorized boundary

Deliver one Rust resolver path through the existing scheduler, repair remaining
language-contract violations, remove the superseded evaluators and duplicate
caches, and verify normal production graph output. The language contract is the
authority; the historical evaluator is evidence only where its behavior is correct.

Editable components are the GARNS Rust resolver, scheduler, graph publication,
necessary native binding integration, synthetic tests, and migration evidence.
Taut, grammar, parser semantics, dependencies, and the phase-three Python
application/CLI switch are reference-only. The operator authorized a checkpoint
commit on 3 November 2026. No release is included.

## Resolution and sharing

`Session::resolve` and specialization registration enter the source scheduler.
All reference, member, signature, constraint, default, argument, replay and
selection dependencies join its existing runtime. There is no selectable legacy
route or recursive source evaluator. The route-oracle switches and recursive
plain/use alias, query, member, condition and selection caches were removed.
Completed semantic signatures, selections and source results remain shared.

Alias producers are keyed by declaration plus immutable meaningful bindings.
Their syntax site is canonicalized to the definition. Caller tokens, diagnostic
sites and rejection permissions do not create another body producer. Consumers
await the same producer and project its input-relative result. No alias-lineage
mechanism was added. Visibility is checked before joining that producer: cached
success cannot grant private access, and denied access cannot poison an authorized
caller. Tests cover both query orders and warm repeats, including supports.

Depth is charged to meaningful expansions at producer execution, after completed
memo lookup. Wrapper requests and completed joins do not consume another language
expansion. Existing resource limits and healthy queries after failures remain tested.

## Eliminating avoidable copying

Captured environments use lazy rebased views. Input-relative dependency recipes
remain shared; exact consumers materialize only what they actually consume. Proof
projection reuses and restores the marker table rather than cloning it per request.
Forwarded pack regions preserve their existing shared range and shape decoration.
Certified closed packs are reused only when their structure and facets are closed.

An aggregate closed decoration does not prove captured bindings closed. Removing
that unsafe shortcut restored the unchanged unequal-zipped-pack golden. Closed
aliases retain their structured result so captured members remain available.
Explicit term-only consumers can await the same alias producer without constructing
an unused caller proof view; causal consumers always preserve the structured use.

The existing fourfold-input work gates remain 4.5x, with existing 6x time gates
where specified. New alias-body/projection counters are included in relevant growth
checks. Caller-wrapper work is distinguished from shared semantic work in warm
reuse assertions; it remains measured in growth checks.

## Contract repairs

- Missing-member rejection uses the evidence that selected the interface, rather
  than unrelated supplied arguments. Visibility remains a hard boundary.
- Candidate rejection tokens cover that primary's own formal inputs. Lexical
  bindings inherited from another instance keep recipe markers without gaining
  the inner candidate's permission. This uses the declaration owner, not a copied
  formal table. D-25 remains intact: transparent member aliases retain their
  dependency evidence, so a different outer probe can reject based on its own
  argument without turning the inner hard failure into a cached success.
- Unknown selection guards retain pending results instead of exposing the primary
  or possible winner's body. Required independent defaults and replays still run.
- Unknown-length packs remain distinct from empty packs. Pack-length/element
  consumers preserve pending segments, known-prefix results and known result types;
  they recheck under concrete enclosing bindings. This closure is explicitly in
  phase two by the user's instruction to resolve its remaining issues.
- Pack-builtin operand formation continues after a dependent rejection to check
  mandatory independent siblings. It preserves the original dependent failure
  unless a later mandatory hard error is found.
- Scalar Boolean sequences reuse the existing retained Boolean demand schedule.
  Noncomputing type checks use shallow immediate-operand views and the shared
  values policy. Literals use a source-free values host with no resolver callback.

Tests formerly asserting exclusion from the scheduler now assert their values,
diagnostics, scheduler ownership and shared semantic work. A supports query checks
a selected interface without executing its recursive result body; the old
constructor test compared routes but did not enforce its written expected answer.
That expectation now explicitly reflects interface-only support. Public structural
surface failures remain distinct from direct unauthorized private access.

Only one existing graph snapshot was corrected:
`inline_member_support_preserves_missing_member_and_body_failure_boundaries.resolved.garns.json`.
It had recorded success where a closed missing-member access requires E_MEMBER.
A targeted old-evaluator check independently agreed with that contract result.
Other JSON goldens are frozen acceptance data, not regenerated to hide differences.

The concept observer now anchors an operand failure at `N + 1`, the authored
operation that failed, rather than its containing `N + 1 > 0` expression. Its
code, file and source line remain checked. The replay observer performs setup
registration separately and uses an explicit registered scheduler entry for each
query; setup diagnostics are not spuriously repeated as query diagnostics.

## Verification and remaining boundary

Verified against base commit `6d820a6` on `codex/resolver-unification`:

- The isolated command `cargo test --manifest-path native/Cargo.toml -p garns_resolver --tests --no-fail-fast -- --test-threads=1` passed all 503 tests in 55 targets. The one existing ignored coarse-time test remains ignored; no new tests were skipped. Existing work and elapsed-time gates retain their original limits.
- One rebuilt `cp310-abi3` wheel passed the 21 graph-view/record tests and 19 subtests on both Python 3.11 and 3.14. These include fixed graph JSON comparisons, import/export, identity, lifetime, ordering across processes and working directories, and fixtures without an installed Taut compiler. The source checkout was supplied through PYTHONPATH for child-process imports.
- All 89 changed Rust files passed formatting and a syntax-aware conditional-boundary check. The check parses disabled module contents too; it found zero violations. The whitespace check also passed.
- A frozen digest of the 90 changed Rust/test/JSON files matched before and after the isolated run and wheel checks. The final run overlapped no other build of this workspace's test binaries.

The checks cover alias sharing, distinct bindings, private access, caller-specific
permissions, source semantics, pending packs, scalar Boolean short-circuiting,
hard siblings, resource recovery, original growth bounds, and fixed graph output.
Taut, parser/grammar, dependency manifests and the Python application remain unchanged.

The split-files skill was used for syntax-aware inspection of resolve.rs. Initial
chunks reconstructed the source byte-for-byte. Retirement reduced that file enough
that a separate module-wide split was unnecessary. Further removals used syntax
spans, preserving each declaration's attributes and owning scope. Broader existing
conditional-compilation migrations are not claimed complete.

Phase three remains separate: switch Python application consumers to the Rust
resolver and assess complete application behavior. No such switch or Taut change
is included here.


## Accepted canonical zip follow-up — 3 November 2026

After the historical implementation stop, the operator authorized a new design and then its implementation. Complete per-operation length/Shape constraints now survive canonical alias sharing. Separate required-check nodes preserve independent failed operations until caller disposition, including expansion/binder/scalar recovery and failed-index receiver checks. Runtime and canonical causes are distinct; caller permissions stay outside semantic producer identity. Both final reviewers independently re-executed the original ownership, sibling and index counterexamples.

The accepted follow-up has 54 passing final-source affected tests. Its broad representation checkpoint completed 56 targets with 517 unique passes, one unchanged declaration clock failure and one existing ignore; the exact clock test subsequently passed alone under the original 6x bound. The final index-only production delta was verified incrementally, so the older broad log is not represented as a single all-pass final-source run. Existing graph JSON is unchanged. No fresh Python-wheel result is claimed for this internal follow-up. See the follow-up verdict for logs and limits.
