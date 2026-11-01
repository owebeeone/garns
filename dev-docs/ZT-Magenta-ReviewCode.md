# ZT-Magenta — final coherent-checkpoint review

**Checkpoint verdict: NO-GO until P2-F1 and P2-F2 are corrected.**  
**Full operator-outcome verdict: NO-GO; the requested completion remains unfinished.**

The new entry demonstrates real vertical progress: authored source references, signatures, arguments, applications, selections, aliases and results execute in the existing scheduler. The passing fixtures do not merely start a scheduler task that delegates evaluation to the older route. However, two concrete correctness defects remain in the reviewed object.

## Reviewed object and integrity

Reviewed the 23-file SHA-256 manifest in `ZT-Magenta-ReviewObject.json`, the controlling draft, operator directive, continuation log, workspace/member instructions and delivery policy.

Both manifest checks—before and after inspection/tests—reported **23 files, zero mismatches**. Heads remained:

- Workspace: `c7d5eabed00d56ec742dadc9158df97ed16e1a36`
- GARNS: `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`

No source, test or Git state was modified by the reviewer. M4C-W1’s coordinated stash remained unapplied.

## Problem, necessity and authorized scope

Peeling’s recursive type-valued `.Result` demonstrates the need to migrate the recursive source shell above retained selection. The new source operations run in the same `Runtime` and reuse the existing candidate machinery, matcher, ranker, publisher, positional binder and bounded value operator. This is a demonstrated prerequisite within outcome 1.

Grammar, parser, syntax/value crates, Python frontend and dependencies remain unchanged. No unauthorized graph-production or inheritance implementation was found.

The draft accurately distinguishes this checkpoint from the full request. `resolve_scheduled` remains additive; normal `Session::resolve`, recursive/plain/use evaluators and their caches remain. New source/retained scheduling and signature implementations therefore still constitute migration duplication requiring retirement or unification. The checkpoint must not establish these as permanent parallel evaluators.

## Blocking findings

### P2-F1 — written module actuals lose the existing auto-application rule

**Location:** `native/resolver/src/templates/retained_selection/source_binding_task.rs:118`, `BindingRequest::Written`.

The written-argument branch discards its slot, resolves the source to a term and supplies that term directly to admission. The existing authored formation rule auto-applies an unapplied family for a module-accepting slot when every family formal is defaulted or a pack. Expansion elements intentionally bypass this rule.

**Reproduction:**

```garns
module M[...Xs] {}
module Take[module X] {}

module Test {
    public alias A = Take[M]
}
```

The scheduler source branch supplies `M` as `Term::Family`, then reports `E_ARGUMENT_KIND`. The existing authored semantics form `M[]`, producing `Take[M[]]`.

This is an observable semantic regression in source argument formation, not merely an explicit migration limitation.

**Required correction:** retain the written slot and request empty application through the graph when the existing auto-application premise holds. Apply the rule only to authored scalar inputs and applicable defaults; captured expansion elements must retain their already-formed identities.

**Originating closure test:** scheduler-only comparisons of written `Take[M]` with explicit `Take[M[]]`, plus a captured-family expansion proving that capture consumption does not auto-apply. Assert answers/diagnostics and empty legacy audits, including warm repeats.

### P2-F2 — mixed source/retained dependency cycles reach an application-only cycle adapter

**Locations:**

- `retained_selection.rs:579`, call to `cycle_projection::prepare`
- `retained_selection/cycle_projection.rs:106`, `jobs[&member.application]`
- `retained_selection/source_task.rs`, source-anchor request keys

Source operations use an anchor application absent from `Jobs`. The source-specific retirement branch handles an individual source member, but a retained member’s callback still sends the **entire SCC**, including source members, to `cycle_projection::prepare`. That adapter assumes every member has an application job and indexes `Jobs` unconditionally.

The runtime invokes terminal callbacks for all members of the classified SCC. Retiring a source member earlier in that loop does not remove it from the original SCC passed to a later retained callback.

**Credible reproducing program:**

```garns
module Base {}
module Some[module T = Base] {}

module M[type X, module F[module T]];

specialize[type X, module F[module T = M[X, Some]]]
module M[X, F] {
    public alias R = Integer
}

module Test {
    public alias A = M[Integer, Some].R
}
```

During registration, the family-contract default can retain dependent `M[X, Some]`. During concrete selection, the candidate family signature evaluates that default under captured `X = Integer`, requests `M[Integer, Some]`, and joins the selection currently waiting for that signature. The cycle crosses source application/signature dependencies and retained selection/slot producers.

**Impact:** a semantic cycle can panic on the missing source-anchor job instead of returning a source-located diagnostic and leaving the Session reusable.

**Required correction:** recognize mixed SCCs before invoking the application-only projection adapter. Retire them through a source-aware policy, with shared preparation per SCC so handling a large cycle does not become quadratic. Preserve typed terminal outputs: a source-signature dependency must receive `Output::Signature`.

**Originating closure test:** run this mixed-cycle program through the source scheduler, assert a cycle diagnostic without panic, then resolve an independent valid entry in the same Session. Repeat warm and reversed demands. Include a large mixed-cycle shape or counter assertion establishing linear cycle processing.

## Earlier findings

The original early P2 findings remain closed:

- Symbolic member interning releases the immutable borrow.
- Source signature dependencies are graph requests; recursive entry fences and explicit unsupported diagnostics prevent the original old-route escape.
- Completed module selections and reusable concept results avoid semantic reexecution on warm reads.

The final findings above concern newly extended argument formation and interaction between source and retained cycle domains.

## Verification and performance evidence

Reviewer ran:

```text
cargo test -p garns_resolver --test scheduler_variadics -- --nocapture
12 passed; 0 failed; 6 ignored

cargo test -p garns_resolver --release --test scheduler_growth -- --nocapture
1 passed; 0 failed
```

The active source suite covers the unchanged peeling, expansions, defaults and family-pattern fixture answers, both query orders and warm repeats. Positive results and explicit failure/unsupported cases assert empty legacy root/in-task maps.

Release growth from 64 to 256 passed the 4.5× gate for the four named shapes; observed nonzero ratios were at most 4.0×. Confirmed value/semantic storage and hashing examples:

| Shape | 64 | 256 |
|---|---:|---:|
| Peeling / positive fan-out | 137 | 521 |
| Forwarding | 204 | 780 |
| Recursive written constructor | 202 | 778 |

The draft’s older peeling/forwarding example numbers should be updated.

Instrumentation adds useful visibility into backing element storage, hashing, range hashing, collision comparisons, indexed/iterated traversal, source caches, dependency keys and Core work. Baseline shared contiguous-slice identity and collision-safe equality remain; no segmented flattening implementation was imported. Checked `usize` indexing avoids the rejected narrowing defect.

These results do **not** close X-14, X-15 or X-17:

- Causal storage, selection projection and materialized-composition work are zero on these named positive shapes.
- Shared-failure fan-out and full causal proof/reporting paths remain unproved.
- The reporting probe traverses returned terms; it is not the deferred-proof observer.
- General multi-segment concatenation scalability remains unchanged.
- Direct slice consumers and full reporting work are not a complete traversal inventory.

The final broad debug run was still in progress when inspected. Its result cannot substitute for the required checks on the corrected review object.

## Completion disposition

The four passing fixture families are useful scheduler-only subcase evidence. Six additional desired golden groups remain ignored and failing when explicitly exercised. Candidate defaults, replay-dependent patterns, remaining causal probes, list-type construction and family-result surfaces remain incomplete.

The required single-evaluator replacement and retirement have not occurred. The broader performance/proof obligations remain open. These are authorized implementation gaps, not semantic decisions requiring operator input. After the two blocking findings are fixed and independently rechecked, this work can be preserved as an **uncommitted, incomplete vertical checkpoint**; it must not be reported as the operator’s completed outcome.
