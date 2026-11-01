# ZT-Magenta â€” scheduler vertical checkpoint (uncommitted DRAFT)

Status: implementation checkpoint for review, **not completion of the operator's
outcome-1 request or acceptance of evaluator retirement**. No commit/push authorized.
Workspace `c7d5eabed00d56ec742dadc9158df97ed16e1a36`, GARNS
`eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`. The exact review object is the
source/test SHA-256 manifest in `ZT-Magenta-ReviewObject.json` plus this document,
the current operator directive recorded in the continuation log, repository
instructions, and RustResolver-MigrationBacklog delivery policy.

## Required outcome and implemented vertical paths

The operator reversed storage-first development: prove authored fixtures through
one scheduler, including their semantic dependencies, asserting both routing and
answers. The existing scheduler previously selected bodies beneath a recursive
reference/application/alias shell and only returned constant-valued members.
Peeling's recursive type-valued `.Result` therefore demonstrated the need for a
source adapter in that same Runtime.

The new `Session::resolve_scheduled` entry requests registration, source reference,
symbol, alias, application and member nodes. Signature constraints, type/module
defaults and family contracts request source dependencies. Applications drive the
existing resumable binder, then request the existing Selection/Candidate/Slot
nodes, matcher, ranker and publisher. Family forwarding completes its declared
contract before passing formed arguments to the supplied family. Source scalar
operands are source-node dependencies of the shared bounded garns_values operator.
No evaluator fallback/restart is allowed in these runs. Bounded builtin/bound
atomic reference leaves retain existing cause projection.

Source results use one successful-term memo keyed by source operation and immutable
environment. Dependent values and failures are not cached there. Existing selection
and concept caches are reused before requesting their producers. Contextual budget
errors are not retained as source answers. Recursive evaluator entries fail with
an explicit migration diagnostic during a source run; a nested driver is rejected.

Scheduler-only goldens now consume these existing sources and their unchanged,
independently authored expected text, in both query orders and with warm repeats:

- `peeling.garns` / `.expected` (first proof; Integer for empty and many).
- `expansions.garns` / `.expected` (forwarding, zip, empty, captured family/application).
- `defaults.garns` / `.expected` (dependent type default, family formal default,
  forwarding of the formal's contract rather than the supplied family's default).
- `family_patterns.garns` / `.expected` (fixed/variadic family captures,
  application patterns, capture/reapplication, incompatible cases).

Additional source-only cases cover written constructors in recursive member
expressions, pack builtins, elementwise and explicit indices, rejected index 2^32,
formal-dependent value constraints, alias forwarding, primary public formal reads,
zip mismatch, cycles, depth failure/session reuse, and no semantic reexecution on
warm module/concept reads. All active goldens assert empty legacy root/in-task
maps. Peeling additionally checks node classes and one Runtime per authored demand.

## Scope and reuse

Changed components: `native/resolver` and dev-docs only. Grammar, parser,
`native/syntax`, `native/values`, Python and dependencies are reference-only and
unchanged. No graph-production, inheritance or mechanical split work.

M4C-W1 was inspected then preserved as coordinated stash
`stash_unix_ms_1793532795602`, member native stash object
`2ec29ccf17701a60a1d959c9bd6862c63145416c`; clean status was verified immediately
after stashing. It remains unapplied. Only its synthetic growth-generator source
was read as reference. None of the segmented-pack implementation was imported.
Packs still use the baseline shared contiguous slices, construction-independent
hash keys and collision-safe equality; usize indexing stays checked without a
narrowing conversion. Added instrumentation measures value, semantic and causal
pack storage/hash/range-hash/comparison/traversal work and backing-array/slice counts.

Early review and focused closures are filed verbatim as
`ZT-Magenta-Early-ReviewCode{,-2,-3}.md`. The three early P2 findings (symbolic
borrow panic, old signature escape, warm selection reexecution) were independently
closed. The same reviewer performs this final coherent checkpoint review.

## Evidence and explicit limits

Focused debug suite before final review: **12 passed, 0 failed, 6 ignored**.
The ignored tests are the unchanged desired goldens for the six remaining fixture
families, not accepted limitations/fallback tests. Running them explicitly produced
six failures (alias patterns, alias probes, argument probes, index probes, family
probes, nested probes); they remain unfinished. Alias/type pattern replay now
explicitly declines before manufacturing an incorrect static pattern.

Release scheduler growth: 64 -> 256, maximum ratio <= 4.0x in each measured shape
(peeling, forwarding, shared positive fan-out, recursive written constructors).
The gate checks all Store counters including Cells, all Core counters, source memo/
syntax/dependency storage, value/semantic/causal pack work, and explicit result
traversal. The reporting probe walks returned terms; it does **not** prove the
public proof observer's deferred-materialization behavior. Example value/semantic
pack storage/hash counts: peeling 137 -> 521, forwarding 204 -> 780,
written constructors 202 -> 778. Collision comparisons remain separately visible.

The prior broad debug run completed 47 targets: **401 passed, 0 failed, 5 ignored**;
it preceded the last source-only extensions. A final broad run is in progress on
the review object; its result will be recorded after completion.

**Still open; no acceptance row closes:**

1. Normal `Session::resolve` still takes the previous entry. The new entry is
   additive migration work; older recursive/plain/use evaluators and their caches
   have not been retired. This does not meet the final one-evaluator requirement.
2. Source scalar/source reference scheduling and retained causal scheduling still
   need unification at their remaining proof boundaries; source plain terms must
   not be used as a substitute for causal results in probes/rejections.
3. The six remaining golden fixture groups above, list-type construction, family
   result surfaces, candidate defaults and replay-dependent patterns remain
   incomplete on this entry. Unsupported dependencies never gain an old fallback.
4. X-14, X-15 and X-17 remain OPEN. The passing shapes do not test the uncompleted
   causal shared-child projection, recursive written-prefix guard composition,
   deferred structural premise or observer materialization. Baseline slice storage
   still copies general multi-segment concatenations; no storage scalability
   closure is claimed. Shared-failure fan-out and full proof reporting remain
   outstanding evidence too.
5. Pack traversal counters instrument Store iteration/indexing, raw array copies
   and causal indexed reads. Other direct Packs slice consumers and full observer
   work are not a complete traversal/reporting inventory. Treat reported growth
   as evidence for the named entry/shape, not all storage or reporting consumers.

No language decision is requested: these are implementation gaps under the existing
operator scope. Next work is remaining causal result/argument dependencies through
the source entry, integrated storage/proof sharing where measured necessary, then
retirement of the replaced recursive routes. Do not apply the old stash wholesale.


## Corrected checkpoint validation

Final corrected object `ZT-Magenta-ReviewObject-3.json`: final findings closed by
`ZT-Magenta-ReviewCode-2.md`, with normalization integrity confirmed in `-3.md`.
Corrected debug suite completed: 47 targets, 407 passed, 0 failed, 11 ignored.
Corrected release scheduler growth completed: 2 passed, five named shapes, max
ratio 4.0x. Detailed counters are in `ZT-Magenta-Validation.json`; the continuation
log records the handoff. Six ignored desired golden groups were explicitly run
and still fail. This remains an incomplete uncommitted checkpoint; full outcome
and evaluator-retirement acceptance remain NO-GO.
