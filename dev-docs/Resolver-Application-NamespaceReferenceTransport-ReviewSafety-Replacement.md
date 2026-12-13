# Consolidated graph transport redesign — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Resolver-Application-NamespaceReferenceTransport-DRAFT.md` and `dev-docs/Resolver-Application-NamespaceReferenceTransport-OperatorDecision.md` at GARNS `5f4640ec4c42b266c80208f1f993521163e6b7e8`; design and review only, dated 2026-11-03.  
**Baseline:** Workspace root `4a7ca5ef8b7d925ee5c425769b2df9f778f7fb7f`; GARNS `5f4640ec4c42b266c80208f1f993521163e6b7e8`. Released `taut-proto==0.11.1` is the reference-only development compiler; Taut source is detached and has no current workspace tuple. Repository evidence was read through pinned `git show` objects.  
**Date:** 2026-11-03  
**Axis:** Safety: malformed and degraded states, contextual access, ownership, identity, mixed-version behavior, prerequisite necessity and authorized scope. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no open P0, P1 or P2 findings. One P3 documentation finding remains. This accepts the consolidated design only; it does not accept source implementation, generated artifacts, production cutover or phase-three completion.

---

## 0. Evidence base

Read or inspected:

- Complete canonical prompt `/tmp/garns-component-design-safety-replacement.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`, including replacement review, independent closure and remediation-cap requirements.
- Pinned workspace `AGENTS.md`, `AGENTS_GWZ.md` and GARNS `AGENTS.md`.
- Complete replacement DRAFT, lines 1–316, with targeted rereads of contextual domains, lookup precedence, projection partitions, semantic references, producer invariants, coverage and compatibility.
- Complete OperatorDecision document.
- ComponentTransport DRAFT, both remediation plans, ReviewSafety, ReviewSafety-1/-2, ReviewConsistency-1/-2 and ReviewVerdict.
- Both previous NamespaceReferenceTransport reports. Neither current replacement peer report nor any summary of it was accessed.
- LiteralTransport DRAFT and ReviewVerdict.
- Phase3 and WorldPublication ReviewVerdict.
- Complete authored `native/resolver/src/resolved_graph/resolved_graph.taut.py`.
- Complete `garns/resolved_graph/api.py` and `adapter.py`.
- Targeted pinned source evidence:
  - `garns/frontend/model.py:109–129`, covering Surface, role-owner and argument/binding identity;
  - `garns/frontend/resolver.py:503–566,690–753`, covering Surface, owner-aware reference behavior, contextual selection and inherited lookup.
- TautReleaseSwitch and GeneratedCBOR-FINDING documents.
- Targeted schema-design search and the committed replacement range’s file-change summary.
- Pinned NamespaceReferenceTransport document history.

No builds, tests, source probes, writes, Git mutations or subagents were used. Uncommitted implementation was excluded. Recorded probes and WIP test claims were treated as investigation evidence and future acceptance obligations, not independently executed results.

The exact root/GARNS HEAD tuple matched at both review start and review end.

## Problem, requirement provenance, and scope

The operator requires the entire portable resolved graph, preserving identity, sharing and cycles through a GARNS-owned Taut definition and generated Rust/Python. Phase three additionally requires existing Python check/analyze/graph consumers to obtain semantics from the Rust scheduler without production Python semantic fallback.

The representation problems are concrete and relevant:

- Existing inventories and paths do not represent borrowed ownership and selected body views.
- Direct relation/resource selection can return a Field with canonical field metadata but distinct role-owner identity.
- Surface has a distinct facade identity while returning canonical member identities.
- Inspectable generic definitions can have known results alongside an unresolved, unbounded member-name remainder.
- Equal semantic applications can expose different nested argument origins.
- Owner information lost before publication cannot be recovered from a field’s final schema type.

Localized alternatives were considered. Copying declarations loses sharing; reusing alias or attachment links changes their existing meaning; enumerating guessed unknown names cannot represent pending namespaces; an outer application argument pack cannot preserve the demonstrated nested `Box[1]` origins. The additional relationships therefore address actual losses rather than an encoding-library preference.

The existing schema demonstrates messages, enums, nullable references, sequences and tagged payloads sufficient for the proposed shapes. The independently authorized installed-compiler switch is documented separately. No upstream compiler/runtime change, class introspection feature, grammar change or new dependency is established as necessary.

The review deliverable is this report. Prospective implementation is restricted to GARNS-owned schema/generated transport, necessary same-session semantic facts, publication/import validation, immutable views and existing Python graph bindings. Native owner/provenance retention is within the Phase3 language-service boundary where demonstrated necessary for existing consumer behavior. It does not authorize new language semantics, workflow execution or query execution.

The renewed operator directive supplies the previously missing redesign-or-accept disposition. The accidental asynchronous click is explicitly withdrawn and supplies no authority. Both original component remediations and both namespace STOP reports remain history. The subsequent conditional instruction authorizes implementation only after both replacement axes return GO on the same revision; eventual source acceptance and cutover remain separate.

## Prior-finding closure table

These are independent specification-level retraces. No executable regression is accepted by this report.

| Prior finding or proof | Original counterexample retraced against the replacement | Disposition |
| --- | --- | --- |
| Namespace Safety P2-1: exhausted architectural remediation without operator disposition | Replayed the two original component remediations, the pending-universe architectural discovery and the namespace STOP. OperatorDecision explicitly identifies that history, invalidates the accidental click and records the subsequent instruction to adjust the redesign and re-review. DRAFT line 3 adopts that consolidated replacement rather than claiming a filename reset. | **Closed at design/process level.** The required specific disposition is now recorded. |
| Component Safety P2-1: missing continuation view | Two differently bound named bases retain one canonical creation but distinct terminal facades and exact continuation views. Replacement lookup rules retain explicit continuation, canonical occurrence normalization and fixed root-world access. Swapping continuations remains malformed. | **Remains closed.** |
| Component Safety P2-2: undefined failures and omitted rows | Delete a required `Row` row while retaining its structural inputs; continue past an inaccessible or ambiguous prefix. Lines 118–142 require exactly one known-name row, define all outcomes and prohibit pending fallback from covering the omission. | **Remains closed.** |
| Component Consistency P2-3: coordinates in identity | Insert blank lines/comments or unrelated declarations. Inherited identity rules and replacement lines 106, 169, 220 and 293 exclude coordinates and global traversal order. Occurrence metadata updates independently. | **Remains closed at specification level.** Stable occurrence-owner allocation requires executable proof. |
| Component Safety P2-3: incomplete inventory validation | Retain component membership, owners and lookup records while emptying or shortening World.declarations. The inherited exact ordered derivation still rejects the mismatch. Projections, contextual facades and occurrence declarations cannot enlarge or satisfy canonical membership. | **Remains closed.** |
| Ownership and shared-provider proof | Two worlds borrow one provider; a diamond reaches one selected base through several routes; separately created providers have identical names and bindings. Physical owners remain canonical, per-world inventory traversal deduplicates independently, and provider/context identity remains explicit. | **Preserved.** |
| Literal safeguards | Delete a payload, confuse null with absence, substitute a wrong intrinsic or change a structural prefix into NameExpression. Replacement lines 173–175 preserve payload/category/visitor checks while explicitly allowing actual absent result observations. | **Preserved under explicit supersession.** |

## Changed-range analysis and classification

The original component history retains two merged document remediations. The prior namespace reports correctly classified pending-universe representation as architectural correction within that original object.

The replacement is a materially changed shared contract, not a textual cleanup:

- Lines 90–108 include actual resource-owned fields in contextual-domain evidence without altering Resource.fields.
- Lines 118–150 introduce root-keyed `absent` outcomes and consolidate known-negative versus unknown-pending behavior.
- Lines 181–222 add typed semantic-reference occurrence declarations, recursively preserving observations while delegating semantic identity.
- Lines 240–252 specify owner retention before result-type projection and the subsequent serialization path.
- Lines 254–285 settle anonymous-row representation and distinguish wire changes, producer gaps and genuinely unsupported profiles.
- Lines 301–316 consolidate supersessions and acceptance obligations.

These are architectural representation and producer-boundary changes expressly covered by the renewed replacement-design authority. They must not be described as another bounded correction to the old accepted component document.

This review establishes no additional architectural root cause. P3-1 below is a bounded baseline/classification correction using already described routine-link shapes. It does not introduce another architecture or reset review accounting. The authorized replacement remains subject to the two-remediation limit.

## 1. Findings

### [P3-1] The coverage audit calls uncommitted routine extensions an existing pinned wire route

**Location:** Replacement DRAFT line 71 and coverage ledger line 281; compare pinned authored schema `resolved_graph.taut.py:152–155`. The linked GeneratedCBOR-FINDING describes the routine links as unreleased v2 work.

**Violated invariant:** The audit must distinguish existing committed representation from proposed schema additions and unfinished implementation.

The pinned FieldDetails record contains only `declared_type`. It has no `default_expressions` or `policy_expressions` links. Nevertheless, line 71 says routine roots require no new fields and directs use of “existing” FieldDetails routine sequences; line 281 classifies them as an existing route.

**Reproduction:** Read the DRAFT’s existing-route claim, then inspect FieldDetails at the exact reviewed SHA. There is no field-to-routine association to wire. The linked CBOR document describes the intended nullable sequence links, but expressly calls them unreleased v2 work.

**Impact:** A later implementer or auditor can mistake excluded WIP schema work for an accepted baseline, omitting these additions from schema-delta review or misreporting their completion. This is bounded because the linked document supplies the intended shape, the DRAFT supplies ordering and contextual-delegation rules, and line 295 already excludes nonempty routine extensions from v1.

**Required correction:** Identify these as proposed/unreleased v2 FieldDetails additions relative to the pinned schema. State or directly reference their nullable expression-sequence shape and retain the specified empty/delegation, parameter-cardinality and v1 compatibility rules. Separate “no additional field beyond that proposed extension” from “already exists in the pinned schema.”

**Closure check:** The revised delta table and ledger should account for both routine links as prospective additions. Comparing that inventory with the pinned schema must no longer suggest that these fields already exist. Later implementation tests must still verify association/order, contextual delegation and v1 rejection of nonrepresentable output.

## 2. Invariant analysis

The following attacks established no blocking defect.

**Root access and private contexts.** Two worlds sharing a provider retain separately root-keyed outcomes. Namespace continuation, occurrence normalization and field-type suffixes do not adopt the provider body’s private access. Initial lexical lookup remains distinct from member lookup.

**Known absence versus unresolved remainder.** An explicit absent row cannot be confused with inaccessible or unavailable. Required known rows take precedence over status fallback. Deleting a known private row cannot turn it into an ordinary miss or unknown-pending result. Complete empty namespaces retain normal misses; pending unknown names have the specified unsupported-query error.

**Rowless resource keys.** Resource.fields may correctly remain empty. Canonical resource-owned membership independently supplies the implicit key’s domain evidence. Deleting its contextual facade and lookup together still fails while that evidence survives. The contract does not falsely claim to authenticate deletion of all compiler-authored source evidence.

**Contextual ownership and recursion.** Canonical field metadata remains in its actual selected environment even when the role owner belongs to another application. Direct contextual selection does not become sticky on later suffixes. The reverse index covers unused paired records and rejects duplicate, chained, self or out-of-domain pairs. Field/query/callable cycles remain links rather than owning expansion.

**Semantic identity versus occurrence observations.** The nested `C[Box[1]]` case is addressed recursively. Outer Concept, inner Box and constant arguments may retain separate occurrence records while normalizing to shared semantic identities. ConceptExpressionDetails arguments must match the Concept occurrence’s exact ordered occurrence IDs. Equal typed values do not erase differing origins or binding slots.

**Occurrence forgery and cycles.** Semantic-reference targets must be canonical and same kind/view; chains, self links and cycles reject. Argument order, full formal-key sets, typed constant equality and normalized facet/reference structure constrain occurrences. Boolean and Integer equality cannot substitute for typed identity. Occurrences cannot enter physical ownership, lexical membership or canonical inventories. Namespace continuation uses the canonical target, preventing an occurrence from manufacturing a second namespace context.

**Facts lost before transport.** The IdentityRole contract requires retention of the actual owner through aliases, optional/nominal carriers, constrained targets and extraction. The member-operation fact carries receiver, raw source, canonical field, role owner, result and environment before serialization. The publisher cannot guess that owner from names, row shape or caller context. Missing hooks remain implementation blockers rather than permission for fabricated success.

**Surface and ambiguity.** Raw public candidates are partitioned before dereference. A public alias can therefore reach a target excluded under its own name without publicizing that direct name. Projection borrowing adds no ownership or inventory. Distinct equal-actual providers justify formal ambiguity only through represented provider/definition/full-binding contexts; repeated same-provider routes do not.

**Literal and expression observations.** Actual absent result observations remain absent. Literal payload construction does not evaluate skipped branches. Some-only intrinsic checks, exact Decimal representation, typed constant boundaries and structural visitor classes remain intact.

**Version boundaries.** One coordinated unreleased v2 is required. V1 JSON, fixed goldens and the explicit legacy producer retain their meanings. Old readers reject v2; v1 labels cannot hide v2 metadata. Downgrade must reject lost payload, identity or lookup behavior. Current generated CBOR roundtrips are distinct from unproven historical raw-buffer compatibility.

**Trust boundary and unsupported profiles.** Import validates the finite supplied contract, including unused records, rather than proving native compiler correctness. Required supported features cannot be replaced by generic wrappers or permanently hidden behind unsupported results. Genuine old limitations remain limitations; unproven admission requires source acceptance probes rather than invented features.

## 3. Risks and next action

The largest remaining risks concern implementation evidence: retaining nested provenance, preserving IdentityRole owners through every forwarding path, completing actual query/type facts, enforcing recursive normalized validation and maintaining v1 JSON behavior. The document specifies these obligations but does not prove current producers meet them.

The next action is the lane owner’s same-revision verdict merge. If both axes return GO, proceed with the already authorized GARNS implementation and its source-to-live-to-import, corruption and compatibility gates. Correct P3-1 when recording that work’s schema baseline. No production cutover or phase-three completion follows from this design verdict.
