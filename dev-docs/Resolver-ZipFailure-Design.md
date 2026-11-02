# Canonical zip-failure constraints — design proposal

Status: **design accepted at `440f704a` after Consistency and Safety both reported GO, with zero findings.** See `Resolver-ZipFailure-Design-ReviewVerdict.md`. This accepts the reviewed design body only; it does not close the existing implementation finding or authorize source changes.

## 1. Authority, problem and boundary

The operator asked how to repair the open phase-two zip-evidence defect, then authorized: “proceed with a review of the design.” The discussed proposal was to retain participating pack lengths and their input-relative shape proofs, then classify the failure for each caller. This is a new design object following the old implementation review's architectural stop, not another implementation remediation under a reset counter.

Deliverables for this object: this design, two peer-blind document reviews, bounded text remediation if required, and a filed verdict. Editable components: GARNS developer documents and GWZ-managed checkpoint metadata only. All Rust source/tests, Taut, parser, grammar, dependencies, Python application migration, releases and pushes are reference-only. Implementation remains stopped. The enabled failing test is preserved unchanged.

Controlling requirements: `RustResolver-CausalContract.md` §1 and authoritative-cause rules; cells T-L018/T-L020; qualified decisions D-17, D-24 and D-25 in `RustResolver-DecisionRequests.md`. The old implementation reports `Resolver-Scheduler-Phase2-ReviewCode-4.md` and `-ReviewState-4.md` establish the defect; `Resolver-Scheduler-Phase2-ReviewVerdict.md` records the stop. Historical evaluator output is not an independent semantic authority.

Observed counterexample: one canonical alias expands packs of lengths As=1, Bs=1, Cs=2. As derives from the candidate; Bs and Cs are fixed. The existing selected As/Cs witness permits rejection, hiding the fixed Bs/Cs contradiction. The committed regression `alias_zip_witness_must_survive_different_caller_input_ownership` returns successful fallback where E_PACK_LENGTH_MISMATCH is required.

A different chosen pair, union of all causes, or another token filter cannot represent every caller's ownership assignment. Adding caller permissions to producer identity, rerunning the body, or hardening every aliased failure would break explicit sharing or dependent-rejection requirements. A sufficient structured constraint record is therefore necessary; a general new Boolean proof algebra is not adopted by this proposal.

## 2. Retained facts and identity

Introduce an internal immutable zip-failure constraint object for one failed expansion operation. Its conceptual data is:

```text
CanonicalZipFailure {
    origin: authored diagnostic site + existing semantic boundary identity,
    facts: shared ordered sequence of {
        known_length,
        input_relative_shape_recipe
    }
}
```

These are proposed internal data responsibilities, not final Rust declarations or a wire schema. Each fact corresponds to one distinct participating concrete pack from that operation. Repeated syntax occurrences of the same pack are deduplicated by existing planner identity. Keep all concrete length facts inspected by that failed zip, even if the first contradiction already establishes failure. Do not keep merely its selected pair. Do not merge facts from unrelated zip operations or unrelated expressions in the same alias.

The origin retains current diagnostic position and hard-body/visibility boundaries. Lengths are the producer's immutable semantic facts, using the existing pack-length domain. Recipes describe only the Shape facet; element values, element type evidence and caller token decorations cannot substitute for shape causes.

Precondition: the existing planner has already diagnosed a concrete length mismatch, and at least two recorded known lengths differ. A malformed, missing or inconsistent constraint object is an internal hard failure, never a fallback to the old union-evidence classifier. Unknown packs remain unknown in the existing pending mechanism: no fabricated zero length, forced expansion or earlier diagnosis. Capture every concrete fact inspected by the existing partial planner if it reports a mismatch; the design does not change when that planner diagnoses a mismatch versus pending.

The object is session-owned, immutable and shared by ID. Canonical recipes contain input-relative causes, not a permission decision for the first caller. Producer identity stays alias declaration plus meaningful immutable bindings. No caller, probe token, diagnostic request order or eligibility mask enters that key.

## 3. Typed failure transport

The structured object must survive every transparent forwarding boundary. Conceptually use an exhaustive internal failure-cause variant:

```text
FailureCause = Ordinary(existing cause) | ZipMismatch(shared constraint view)
```

Local formation starts with one concrete shape-evidence reference per fact. Canonical publication abstracts each fact into the producer's input-relative recipe space, retaining its length and origin. Alias consumption creates a lazy view using the existing input mapping/composition context. Nested transparent aliases compose that view; they do not flatten facts, select one contradiction or classify the caller's failure. A direct, noncached use follows the same classification contract.

Runtime evidence references and canonical recipe references must be distinguished in the implementation's types. A canonical record cannot retain an unabstracted producer token or mutable ambient context as its cause. The eventual implementation may use existing arenas and deferred composition mechanisms; introducing a general proof-language change is not required by this design.

A ZipMismatch cannot be silently converted to Ordinary or to a diagnostic-only intermediate result. Existing ordinary failures keep their existing behavior. Any deliberately hard-closing language boundary must explicitly close the structured cause under the same rule that closes ordinary causes. Transparent member aliases do not close it (D-25). Diagnostic-only reduction is allowed at final observation, after semantic disposition, or after an explicit hard boundary; it is not a nested resolver transport.

Required integration inventory for future implementation:

| Boundary | Required behavior |
| --- | --- |
| `expansion_uses` and ordinary/indexed callers | Capture all inspected concrete facts for one diagnosed mismatch. |
| source-task/use answers; argument/member/default/replay forwarding | Preserve the typed cause and origin; never classify via a legacy evidence field. |
| canonical alias `Record`, nested alias projection and lazy captured environments | Abstract/project each fact without losing constraint identity or sharing. |
| retained support/candidate/requirement records; scalar/value/description adapters | Preserve structured cause until its allowed rejection boundary is known. |
| probe and candidate decision boundaries | Invoke the classifier using the appropriate existing permission basis. |
| root result/graph diagnostic observer | Render the existing diagnostic after disposition; no graph JSON change. |

This is an audit obligation, not permission to alter all failure semantics. All paths that touch the new exhaustive variant must be handled or produce an explicit internal hard failure; there is no silently unchecked consumer. Transport identity, diagnostic observation and semantic classification are distinct operations.

## 4. Caller-relative classification

A rejection boundary supplies its existing semantic permission basis: owning candidate/probe role, original input-use context, and hard-boundary state. This is not the fresh token added globally when entering a nested probe. The implementation must obtain each fact's eligibility from its projected Shape recipe under that basis, before extra probe decoration grants a token to successfully supplied inputs. Eligibility means the existing language rules permit this boundary to reject for that shape cause; it is not ownership guessed from a name or the presence of any token.

Keep the current distinction between failure while forming an argument and failure in a successfully formed supplied interface. Existing lexical support controls must still pass. Likewise, source-frame `permission_owner=None` cannot be interpreted as a final caller decision: it can mean canonical abstraction. A root with no allowed rejection context is explicitly different and must report a hard mismatch.

Only an owning semantic boundary classifies the projected facts. Transparent canonical forwarding defers classification. A producer may classify a probe it semantically owns only when its ownership/boundary is fixed by the authored language context and independent of future consumers; the existing Boolean result/proof then follows existing rules. It must not cache a caller-specific false result merely because it happens to be evaluating in an ownerless canonical frame. If an adapter lacks the required permission basis, it forwards the typed failure rather than guessing false or hard.

For an already diagnosed mismatch and an allowed rejection boundary:

```text
fixed_length = absent
for each known fact:
    eligible = project_shape_permission(fact, boundary_basis)
    if not eligible:
        if fixed_length exists and differs from fact.length:
            return Hard(original diagnostic)
        fixed_length = fact.length
return PermittedRejection
```

Without a permitted rejection context, or across an existing hard boundary, return Hard. Resource/internal errors encountered while projecting remain hard, contextual and nonreusable under existing retirement rules; they cannot become evidence for rejection. Do not publish a partially projected decision as completed pending or success.

The rule is equivalent to requiring, for every unequal pair `(i,j)`, `eligible(i) OR eligible(j)`. It does not require retaining/enumerating all pairs: differing noneligible lengths detect exactly a fixed contradiction in one scan. When all noneligible lengths agree, every unequal pair touches an eligible shape cause. This preserves the existing causal eligibility abstraction; it does not add a solver proving that arbitrary replacements actually satisfy unrelated constraints.

For lengths (1,1,2):

| Eligible shapes | Fixed contradiction? | Disposition at an allowed boundary |
| --- | --- | --- |
| As only | Bs/Cs | Hard |
| Bs only | As/Cs | Hard |
| Cs only | None | Permitted rejection |
| As and Bs | None | Permitted rejection |
| None | Yes | Hard |
| All | None | Permitted rejection |

The implementation must use the same classifier for inline, named and nested-alias, ordinary and indexed zip failures. Query history must not affect the answer. A selected diagnostic pair may still be used for presentation, but it cannot replace the retained constraint facts or decide permission.

## 5. Sharing, complexity and lifecycle

For k distinct concrete participating packs, retain O(k) length/recipe references once per failed operation. Do not copy pack elements, environments or dependency sets. A transparent forwarding step adds a shared projection view/composition reference, not a new k-entry array. Source execution remains one producer per meaningful alias instance.

An owning classifier examines at most k facts, with shared proof projection performed by the existing composition machinery. O(k) describes the number of fact checks, not an unmeasured guarantee that arbitrary proof projection is constant-time. All projection, recipe traversal, view creation and classification work must be counted. Existing growth limits remain unchanged; no exemption for “metadata.”

Any classification memo is caller-relative: its key must include constraint identity, full projection mapping and the semantic permission basis. A global canonical-ID-only hard/soft cache is forbidden. No new cache is required for correctness; exact memoization mechanics are implementation choices, subject to existing growth gates. Never store a concrete first-caller decision in the canonical producer.

Constraint/view IDs remain valid for the session's append-only arenas and immutable contexts. Failed or aborted caller classification cannot mutate the canonical facts. Runtime retirement follows current depth/cycle/resource rules; healthy queries remain usable. Actual pack/environment changes create new meaningful producer identities, rather than mutating cached lengths.

## 6. Compatibility and migration constraints

This is a Rust resolver-internal proof change. It adds no public Python API, Taut schema field, JSON field, hash change or grammar change. Existing diagnostic codes and authored source positions remain. Old token-normalization/one-pair special cases must not remain authoritative competing classifiers once implementation replaces the relevant path.

Do not silently reinterpret non-zip failures or weaken D-25, hard-body/visibility boundaries, pending handling, or mandatory sibling recovery. Do not restore recursive evaluator routes. Current strict growth/time bounds, scheduler ownership assertions and graph JSON goldens remain acceptance checks.

The implementation migration must inventory every structured-failure carrier before switching any producer to emit the new variant. Exhaustive type handling and explicit observer/hard-boundary conversion are the preferred guard against cause loss. Design approval does not assert that the current transport already implements this mechanism.

## 7. Required evidence before implementation acceptance

- Preserve the currently red ownership fixture and the original three review roots; do not weaken or ignore them.
- Test all eight eligibility masks for lengths (1,1,2), including identical semantic alias bindings consumed under different permission bases, both query orders and warm repeats. Assert one canonical body producer.
- Test all pack permutations, two and three packs, zero-length packs, repeated pack occurrences, and a many-pack case with more than one fixed contradiction.
- Test inline, named and multiply wrapped aliases, ordinary/indexed consumers, genuinely dependent alias rejection, and genuine supplied lexical-interface support.
- Test D-25 transparent causes versus hard body/visibility barriers. Include an unpermitted root context and a canonical forwarding context; do not conflate them.
- Preserve pending-pack scheduling and hard independent siblings, including partial known packs. No pending pack is inferred empty and no unavailable element is forced.
- Test resource failure during projection/classification, retirement, retry, and a subsequent healthy query. Assert no first-caller poisoning or partial decision publication.
- Measure retained fact storage, transparent alias depth, repeated consumers and large pack contents. Instrument all new work; maintain existing 4.5x work and existing 6x timing gates where applicable. Vary input dimensions separately and use existing generator sizes/limits.
- Run affected source/graph/alias/probe suites and the normal resolver gate. Existing fixed JSON goldens remain unchanged unless a separately justified accepted-contract error is demonstrated. Source syntax checks include disabled branches.

Design-only sanity evidence: a standalone Python enumeration checked 55,608 mismatching length/eligibility assignments (2–6 packs, lengths 0–2, all eligibility masks). The fixed-length scan agreed with an independent all-unequal-pairs predicate in every case. This verifies the abstract Boolean rule only; it is not evidence that current projection yields correct eligibility, transport is lossless, performance bounds pass, or the implementation finding is closed.

## 8. Review and decision

This is a dual document/design gate under the review-loop skill: Consistency checks requirements, data sufficiency and integration precision; Safety attacks loss, premature decisions, caller contamination, resource and pending paths. Both independently assess scope authorization. No new user-facing API/command is frozen, so a CLI Surface walkthrough is inapplicable.

The design object has its own bounded text-remediation rounds. Acceptance requires both axes GO on the same committed revision. It accepts this design only. The previous implementation remains NO-GO and its architectural stop is not bypassed. The next step after design acceptance is to present the reviewed design and obtain/confirm implementation authority; no implementation, push or release is part of this task.
