# Namespace/reference transport amendment — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Resolver-Application-NamespaceReferenceTransport-DRAFT.md`, proposal only, at GARNS `2722d7a31732dfed09e8e9ad5d7ce5c70cc11bce`, dated 2026-11-03.  
**Baseline:** Workspace root `0c1b8c9fd61a82c37024276261db96693a9ca361`; GARNS `2722d7a31732dfed09e8e9ad5d7ce5c70cc11bce`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was read through pinned Git objects.  
**Date:** 2026-11-03  
**Axis:** Safety: malformed and incomplete evidence, contextual access, degraded lookup, cycles, compatibility, scope and remediation-cap applicability. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 process finding blocks acceptance. **Process classification: STOP for operator redesign-or-accept decision.** The combined object contains further architectural remediation of the original component lookup contract after its two recorded remediation rounds. A new filename and newly discovered evidence do not reset that cap. No additional technical P0–P3 defect was established in the proposed corrected contract.

---

## Prior-finding closure table

These are independent specification-level retraces. No implementation or executable regression is accepted.

| Prior finding | Original counterexample retraced against this object | Status |
| --- | --- | --- |
| Component Safety P2-1 / Consistency P2-1: missing lookup continuation | Two differently bound named bases sharing one canonical creation still require distinct terminal facades and exact continuation views. The amendment preserves explicit continuations and fixed root-world access; contextual field suffixes follow canonical declared-type links rather than selecting a different base context. | Remains closed. |
| Component Safety P2-2 / Consistency P2-2: undefined failures and omitted rows | Delete a required known `Row` row while retaining structural inputs; query inaccessible or ambiguous prefixes with remaining components. Amendment lines 364–380 preserve required known rows, reject omissions and prohibit pending fallback from overriding authoritative known outcomes. | Original counterexamples remain closed. The separate unknown-universe insufficiency is architectural remediation classified below. |
| Component Consistency P2-3: source coordinates in identity | Insert comments or blank lines without changing semantic relationships. Contextual identities use referent/role-owner identities; projection keys use underlying semantic view identity. Neither uses coordinates or traversal order. | Remains closed. |
| Component Safety P2-3: incomplete inventory validation | Retain members, owners and lookup evidence while deleting inventory entries. Accepted exact inventory derivation remains mandatory. Amendment lines 221–230 exclude projection helpers and borrowed links from inventory expansion without relaxing canonical inventory equality. | Remains closed. |
| Accepted literal safeguards | Remove a literal payload; confuse null with absence; substitute a wrong intrinsic when a result reference is present; change structural prefixes into NameExpression nodes. Lines 264–288 preserve payload/category checks and visitor classes while expressly correcting the unconditional result-type requirement. | Safeguards preserved under explicit supersession. |

## Changed-range analysis and process classification

The component history records:

1. Initial design at `5db41cd`, with continuation, failure/completeness and identity findings.
2. First merged remediation at `971b3e1`, materially changing the shared lookup interface.
3. Second merged remediation at `f07930e`, correcting inventory completeness.
4. Acceptance recorded in `Resolver-Application-ComponentTransport-ReviewVerdict.md`, expressly identifying two document remediations.

The current amendment adds genuinely additional representation work: Source/View relation payloads, contextual field references and Surface projections. Those additions have concrete parity evidence and fit the operator’s entire-graph requirement.

However, the combined object also explicitly repairs the previously reviewed component architecture:

- Lines 291–325 replace the accepted named-base domain exclusion and expand ambiguity evidence from declaration candidates to provider/definition/full-binding contexts.
- Lines 344–402 replace the accepted finite-complete namespace premise with a required namespace-status field and an unknown-name fallback.
- Lines 396–400 refine Surface partition inputs and negative-row requirements to preserve known private failures.

The pending-universe correction is a **new architectural root cause in the original component object**: finite authoritative rows over a supposedly complete member universe cannot represent arbitrary unknown queries into an inspectable unapplied definition. Its correction changes the namespace state model, wire shape, completeness claim, validator and lookup execution. It is not merely another missing check over the original complete-domain model.

The named-base correction also repairs original component lookup behavior, rather than implementing a newly requested language feature. Some of its domain correction is localized, but the candidate-context distinction materially changes the ambiguity proof boundary.

Consequently, this cannot be classified wholly as an independent new amendment object with a fresh remediation allowance. The review-loop skill’s Step 5.6 applies: after two remediation rounds, another architectural correction requires stopping for an operator redesign-or-accept decision. The draft’s own “bounded” characterization is not a reviewer exemption.

## 0. Evidence base

Read or inspected:

- Complete canonical prompt `/tmp/garns-component-design-safety-namespace.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md` and its canonical review-prompt template.
- Pinned workspace `AGENTS.md`, `AGENTS_GWZ.md`, and GARNS `AGENTS.md`.
- Cold public consumer evidence before the amendment: `garns/resolved_graph/api.py` and `adapter.py`, including identities, generic declarations, Resource fields, world inventories and lookup, expression classes, literal access and visitor dispatch.
- Complete amendment, lines 1–402, with separate rereads of contextual validation, projection partitioning, expression observations, named-base contexts and pending-universe behavior.
- Accepted `Resolver-Application-ComponentTransport-DRAFT.md`, including domain/completeness rules at lines 74–88, exact inventory closure at lines 90–104 and identity/import rules at lines 106–122.
- Both original component axis reports, RemPlan-1/-2, replacement ReviewConsistency-1/-2, ReviewSafety-1/-2 and ReviewVerdict.
- LiteralTransport DRAFT, both axis reports and ReviewVerdict.
- `Resolver-Application-Phase3.md`, `Resolver-Application-WorldPublication-ReviewVerdict.md`, and `Resolver-Application-ParallelWork.md`, including the specifically approved exact-JSON-number exception.
- Complete authored `native/resolver/src/resolved_graph/resolved_graph.taut.py`.
- `ResolvedGraphText-DRAFT.md`, identity provisions at lines 165–222 and immutable import/view provisions at lines 475–506.
- Pinned `garns/frontend/model.py::Ref.identity`, which includes Surface state and role-owner identity.
- Targeted pinned `garns/frontend/resolver.py` routes for initial lookup, member lookup, Surface construction, field role owners and field-type continuation.
- Pinned commit history and the reviewed commit’s stat.

The amendment cites native scheduler tests that are absent from the pinned commit: `git show ...:native/resolver/tests/scheduler_composition.rs` reported that the path does not exist in that Git object. I did not inspect the working-tree file or use its claimed passing results as independently verified acceptance evidence. Recorded synthetic probes remain investigation evidence, not tests executed by this review.

The root/GARNS/Taut HEAD tuple matched the required tuple at both start and end. No writes, Git mutations, builds, tests, agents, mutable implementation inspection or current peer-report access occurred.

## Problem, requirement provenance, and scope

The operator requires the entire portable resolved graph with identity, sharing and cycles preserved through a GARNS-owned Taut definition and generated Rust/Python. Phase three additionally requires Python check/analyze/graph consumers to obtain semantics from the Rust scheduler, preserving existing contracts without production Python semantic fallback.

The observed representation problems are concrete:

- A direct Source/View/Target field selection can share its canonical field’s metadata while having a different role-owner identity.
- Surface has its own facade identity while returning canonical member identities.
- Literal values can remain observable when result-type observations are absent.
- Named bases contribute inherited unqualified names.
- An inspectable generic definition can have an unresolved member-name remainder that finite per-name rows cannot enumerate.

The proposed remedies address those problems. Copying row fields would lose ownership/sharing distinctions; reusing alias targets for contextual identity would change alias semantics; rejecting all generic terminal inspection would lose existing behavior; enumerating guessed unknown spellings cannot represent an unbounded remainder.

The existing Taut schema demonstrates enums, ordinary messages, lists, nullable references and tagged records sufficient for these shapes. No upstream Taut/compiler/runtime or grammar change is demonstrated necessary. The separately approved local `serde_json` feature exception does not supply authority for unrelated dependency changes and is not part of this document-only acceptance object.

The review deliverable is this report. No repository component may be changed by this reviewer. Potential later implementation remains GARNS-owned schema/generated records, checked-fact publication, importer/runtime validation and native Python views. Dependencies, upstream implementation and grammar remain reference-only.

The scope problem is procedural rather than a demand for broader implementation: the evidence justifies correcting existing parity behavior, but it does not establish an operator decision to continue architectural remediation beyond the component object’s cap. General authorization to finish phase three does not itself select redesign-or-accept after that stop condition.

## 1. Findings

### [P2-1] The combined gate continues exhausted component architecture without the required operator decision

**Location:** Amendment lines 293–325 and 344–402; especially the new `member_lookup_status` shape at lines 356–360 and explicit replacement of the accepted finite-domain premise at lines 378 and 402. Process evidence: ComponentTransport RemPlan-2 and ReviewVerdict; review-loop skill Step 5.6.

**Violated invariant:** Architectural remediation of the same review object is capped. A third remediation cycle containing a new architectural root requires an operator redesign-or-accept decision; the implementer cannot reset the allowance by naming an amendment separately.

**Reproduction / process sequence:**

1. The component design receives architectural lookup-interface remediation and then inventory remediation.
2. Both replacement axes report GO, and the verdict records two merged document remediations.
3. A counterexample is discovered within that original contract: an unapplied `Left[C]` can be returned terminally while arbitrary deeper names depend on unresolved inherited members.
4. The accepted finite-complete namespace model cannot express that behavior.
5. This combined amendment introduces a required status field and new fallback execution, while also changing original named-base and ambiguity assumptions.
6. The combined document is presented for ordinary design acceptance without a recorded operator redesign-or-accept disposition.

The substantive correction may be sound, but ordinary GO would permit further architecture to pass through a nominally new object after the original allowance was exhausted.

**Impact:** The remediation cap ceases to constrain architecture. Further discoveries can become successive amendments while preserving the appearance of bounded review, defeating the process control specifically intended to force reconsideration of an insufficient object.

**Required correction:** Stop this acceptance lane and obtain an explicit operator redesign-or-accept disposition identifying the original component object, its exhausted rounds and the pending-universe architectural correction. Preserve this report and prior evidence. An operator-authorized replacement design may then receive the required complete review with an explicit boundary and review accounting. A filename change or implementer-authored “bounded” label does not close this finding.

**Closure check:** The next gate must cite the operator’s disposition and show how it applies to the original component object and this combined revision. Its process ledger must retain the two original remediation rounds and identify the namespace state-model change explicitly. Replaying the history must no longer yield an unacknowledged third architectural remediation.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Cross-owner contextual fields:** Delegation is to the exact canonical row-field reference, retaining its environment and instance. The role owner independently names the actual Source/View/Target. Matching display paths cannot merge those identities.
- **Joint facade/lookup deletion:** The complete reverse index derives required contextual pairs from canonical row/resource domains. Deleting both a contextual facade and its row remains detectable while those canonical inputs survive.
- **Unused malformed records:** Validation explicitly covers unused paired declarations and projection records. Dangling, self, chained or wrong-category referents cannot hide outside public reachability.
- **Ownership and inventory:** Contextual facades have no physical owner or owning field-list membership. Surface borrowing adds no inventory traversal. Canonical fields and exact component inventory closure remain independent.
- **Nested and recursive fields:** Context belongs to direct relation selection. Subsequent steps use canonical declared-type links; finite path consumption and identity-set walks prevent sticky role propagation and recursive expansion.
- **Surface identity and privacy:** Projection facade identity is distinct; borrowed members retain canonical identity. Raw alias/formal sources remain separate from dereferenced destinations. Projection lookup preserves original root access and excludes lexical fallback.
- **Known private names with pending remainder:** The final known-negative refinement supersedes the earlier blanket empty-subset rule. Required private rows remain authoritative; unknown names alone use pending fallback. Removing a known row cannot silently become pending or absence.
- **Named-base ambiguity:** Provider identity includes the nonprojection owner, selected definition and full bindings. Equal actual types do not merge distinct providers; repeated routes to one provider do not manufacture ambiguity. The one-candidate exception is restricted to actual formals with represented contextual evidence.
- **Literal observations:** Payloads remain present independently of result-type observations. Some-only intrinsic checks prevent a literal from claiming a module/callable result; None does not authorize eager evaluation. Structural prefixes retain their real visitor class and declaration-result class.
- **Skipped conditions:** Token-based literal payload construction does not require resolving or evaluating skipped semantic children. Missing native observations must remain explicit rather than being recovered through Python semantics.
- **Cycles:** Referential Surface idempotence and recursive field/callable graphs remain legal links. Owner/referent/projection-chain restrictions prevent those observation cycles from becoming ownership cycles.
- **Mixed versions:** One coordinated unreleased v2 is required. V1 retains its own validation and behavior; old readers reject v2, and downgrade must reject loss of identity or namespace behavior.
- **Compiler trust boundary:** Jointly forging a coherent eligibility/status/outcome fact is explicitly outside source-authentication claims. Internal contradictions and omissions proven by retained metadata must reject. I did not require the importer to rerun semantic resolution.

## 3. Risks and next action

This review does not accept dirty implementation, claimed native test executions, schema generation, production migration or phase-three completion. Future implementation still needs the specified live/imported corruption and parity matrices, including known-private versus unknown-pending behavior and equal-actual distinct-provider ambiguity.

**Next action: present the architectural stop and this exact combined design to the operator for redesign-or-accept.** Do not treat this document as a fresh-cap design acceptance or proceed to another automatic architectural remediation.
