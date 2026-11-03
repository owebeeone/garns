# Consolidated graph transport redesign — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT DOCUMENT ONLY, `dev-docs/Resolver-Application-NamespaceReferenceTransport-DRAFT.md:1–316` and `dev-docs/Resolver-Application-NamespaceReferenceTransport-OperatorDecision.md:1–17` at GARNS `5f4640ec4c42b266c80208f1f993521163e6b7e8`; design and review only, dated 2026-11-03.  
**Baseline:** Workspace root `4a7ca5ef8b7d925ee5c425769b2df9f778f7fb7f`; GARNS `5f4640ec4c42b266c80208f1f993521163e6b7e8`. Released `taut-proto==0.11.1` is the pinned development compiler; detached upstream source is reference-only and has no reviewed repository tuple. Repository evidence was read through pinned `git show` objects. Root and GARNS HEADs matched the required tuple at review start and end.  
**Date:** 2026-11-03  
**Axis:** Consistency, including cold public API review, controlling contracts, supersessions, prior-finding closure, requirement provenance and architectural classification. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open findings. The inherited Namespace Consistency P2-1 is closed by the recorded operator disposition and independent retracing of the prior proofs. This verdict accepts the replacement contract design only.

---

## 0. Evidence base

Read or inspected:

- Complete canonical replacement prompt, `/tmp/garns-component-design-consistency-replacement.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`, including replacement-review, originating-closure and remediation-cap requirements.
- Pinned workspace `AGENTS.md`, `AGENTS_GWZ.md` and GARNS `AGENTS.md`.
- Before reading the replacement proposal, the public `garns/resolved_graph/api.py`, source adapter and existing authored transport schema. Targeted rereads included:
  - declaration metadata, arguments, bindings and aliases;
  - Resource row/field behavior;
  - `adapter.py:208–241`, inventory and `World.find`;
  - expression getters, classes and visitor dispatch;
  - `native/resolver/src/resolved_graph/resolved_graph.taut.py`, declaration/expression/value records, explicit references and generated-shape mechanisms.
- Complete replacement DRAFT, with separate examination of:
  - scope and probe ledger, lines 3–56;
  - proposed deltas and relation payload, lines 58–82;
  - ownership and complete contextual domains, lines 84–110;
  - root-keyed lookup, ambiguity and pending behavior, lines 112–142;
  - Surface projection, lines 144–169;
  - expression observations and semantic-reference occurrences, lines 171–222;
  - retained producer facts and owner-aware invariant, lines 224–258;
  - coverage ledger, lines 260–285;
  - import, compatibility, supersession and acceptance boundaries, lines 287–316.
- Complete OperatorDecision document, particularly the withdrawn click, renewed redesign directive, preserved capped history and conditional implementation authorization.
- Prior Namespace `ReviewConsistency.md` and `ReviewSafety.md`. These are the earlier STOP reports, not the current replacement peer report.
- ComponentTransport DRAFT, original axis findings, RemPlan-1/-2, ReviewConsistency-1/-2, ReviewSafety-1/-2 and ReviewVerdict. Targeted rereads covered the original counterexamples and accepted DRAFT lines 32–48, 54–88 and 90–144.
- LiteralTransport DRAFT and ReviewVerdict, particularly result-type requirements at lines 54–58 and 76–81, constant admission, Decimal representation and coordinated versioning.
- Phase3 and WorldPublication ReviewVerdict.
- `ResolvedGraphText-DRAFT.md:165–222,475–506`, covering semantic identity, occurrence roles and immutable import.
- Pinned `garns/frontend/model.py:101–129`, including `Ref.identity()`.
- Pinned `garns/frontend/resolver.py:503–597,690–752`, covering Surface, owner-bearing role constraints, contextual field selection, forwarding and inherited lookup.
- GeneratedCBOR finding, including its distinction between reconstructed-buffer rejection, unverified historical artifacts and public JSON compatibility.
- Committed `dev-docs` tree listing to verify historical filenames.
- Reviewed commit stat and replacement DRAFT diff.

Recorded native tests and source-only probes were treated as investigation evidence and future acceptance obligations. I did not execute them or accept mutable implementation results as settled proof.

No builds, tests, source probes, writes, Git mutations, dependency changes or subagents were used. The current replacement peer report and mutable implementation were not inspected.

## Problem, requirement provenance, and scope

The required outcome is portable transport of the entire resolved graph, preserving identity, sharing, cycles and existing consumer observations through a GARNS-owned Taut definition and generated Rust/Python. Phase three additionally requires Rust-backed Python check/analyze/graph consumers without production Python semantic fallback.

The observed problems directly affect that outcome:

- Contextual relation/resource fields can share canonical field metadata while retaining different role-owner identities.
- A rowless resource can have a real selectable key while `Resource.fields()` is empty.
- Surface has a distinct namespace identity while borrowing canonical member identities.
- Terminal generic inspection can succeed while arbitrary deeper names remain unresolved.
- Literal payloads can remain observable without a result-type observation.
- Equal semantic application identities can expose different nested constant origins.
- Native owner loss before publication cannot be repaired reliably by the serializer.

The cold API and pinned adapter support the relevant distinctions. `Ref.identity()` explicitly includes bindings, arguments, Surface state and role owner. The adapter separately exposes declaration arguments, typed constant values, syntax occurrences, field lists and semantic lookup. The native completeness claims remain subject to implementation proof.

The remedy stays within the authorized GARNS boundary: schema/generated transport, same-session native semantic services and fact bridges demonstrated necessary for existing consumer behavior, publisher/importer, immutable views and Python bindings. The review itself changes nothing. Taut/compiler/runtime, parser/grammar behavior, dependencies and private application artifacts remain reference-only.

Localized alternatives were considered:

- Canonicalizing contextual fields loses role-owner identity.
- Treating Source/View as Resource changes the public class.
- Deriving all selectable resource fields from `Resource.fields()` loses the rowless key.
- Copying Surface members changes ownership and sharing.
- Finite guessed-name rows cannot represent an unresolved arbitrary namespace remainder.
- One canonical Concept plus an outer argument pack cannot preserve the documented nested `Box[1]` observations.
- Report-only owner fields cannot restore semantics already discarded by native selection.

The existing schema demonstrates ordinary messages, enums, nullable references, lists and explicit graph links sufficient for the proposed shapes. No upstream feature, class introspection or dependency change is established as necessary. The installed-release switch is a separately authorized baseline, not a new prerequisite imposed by this review.

The historical process defect is resolved by a specific operator disposition, rather than general phase-three authority. OperatorDecision lines 5–15 retain the two component remediation rounds, withdraw the accidental authorization, identify the renewed redesign instruction and require a full replacement review. Line 17 supplies conditional implementation authority after both axes return GO. It does not accept source or production cutover.

No unauthorized expansion or unsupported blocking prerequisite was established. Historical raw-CBOR interoperability remains a separately recorded limitation; it does not block the requested public JSON migration.

## Prior-finding closure table

This replacement reviewer independently retraced the original counterexamples at the document-contract level. These are not executable implementation closures.

| Prior finding or proof | Independent retrace against the replacement | Disposition |
| --- | --- | --- |
| Namespace Consistency P2-1: architectural continuation beyond the component cap without operator disposition | Replayed the original sequence: component interface remediation, inventory remediation, then a pending-universe architectural correction. OperatorDecision lines 5–15 explicitly acknowledge that sequence and select consolidated redesign and review after withdrawing the accidental click. DRAFT lines 3 and 312 preserve the history and prohibit a filename reset. | **Closed.** The previously missing operator disposition is now recorded and applies to the actual capped architecture. |
| Component Consistency/Safety P2-1: missing continuation | Replayed differently bound named base views sharing one canonical creation. Accepted Component lines 33–48 and 86 retain distinct facades and continuations. Replacement lines 122, 142 and 214 require exact continuation, including normalization of occurrence targets, with original root access retained. | Remains closed. |
| Component Consistency/Safety P2-2: undefined failures and omitted rows | Deleted a known `Row` row while retaining its namespace inputs; queried denied and ambiguous prefixes with remaining suffixes. Replacement lines 118–142 require exact known rows, defined errors and import rejection. Pending fallback applies only outside the known domain. | Remains closed. |
| Component Consistency P2-3: coordinate-dependent identity | Inserted blank lines/comments and unrelated declarations conceptually. Component line 108 and replacement lines 106, 169, 220 and 293 exclude coordinates and global traversal order while preserving independently updated origins. Occurrence identity uses semantic ownership and relative occurrence roles. | Remains closed. |
| Component Safety P2-3: incomplete inventory | Retained component members, field ownership and lookup evidence while deleting `WorldDetails.declarations` entries. Accepted Component lines 92–104 still derive exact ordered equality. Replacement lines 108, 169, 201 and 267 exclude contextual, projection and occurrence helpers without weakening canonical inventory closure. | Counterexample remains rejected at design level. |
| Shared-provider ownership | Borrowed one provider through multiple worlds and repeated routes. Replacement lines 86 and 169 retain provider ownership; Component lines 94–100 retain fresh per-world inventory sets and within-world deduplication. | Preserved. |
| Literal safeguards under amended observation rules | Removed payloads, substituted wrong intrinsic references, confused null with absence and changed structural prefixes into NameExpression. Replacement lines 173–179 preserve payload/category/class checks while expressly allowing actual absent result observations. | Preserved under explicit supersession. |

## Changed-range analysis

The reviewed commit changes documentation only: the consolidated DRAFT, OperatorDecision, the two earlier Namespace reports and the GeneratedCBOR finding. It contains no schema or generated implementation change.

The replacement is architectural, not a textual cleanup. It consolidates:

- contextual reference domains, including actual resource-owned fields;
- Surface borrowed namespaces and root-keyed negative outcomes;
- complete versus pending member universes;
- provider-context ambiguity;
- semantic-reference occurrence declarations;
- mandatory owner-aware native selection evidence.

The new `semantic_reference` relationship changes the declaration identity/observation model. It is justified by the nested argument-origin counterexample and belongs to this authorized replacement review. The owner-aware producer invariant specifies necessary internal semantic retention rather than introducing a new language feature or upstream prerequisite.

The supersession table is consistent with the inherited contracts. In particular, it replaces the named-base exclusion, distinct-declaration-only ambiguity, universally complete namespace premise, competing Surface exclusion rules, record-only contextual domain, unconditional literal result-type requirement and physical-record/public-identity equivalence. The detailed sections specify the corresponding exceptions to owning membership and canonical continuation.

No additional architectural root cause was established by this review. This GO neither erases the original rounds nor creates an automatic future reset. Any remediation of this authorized replacement remains subject to the stated two-round cap.

## 2. Invariant analysis

### Semantic references preserve identity without erasing observations

The nested `C[Box[1]]` attack is addressed throughout the reference structure, rather than only at the outer Concept:

- Canonical declarations retain semantic keys based on actual selection, context, bindings and completed arguments.
- Occurrence records preserve recursive argument/binding observations while exposing canonical public identity.
- ViewConstant remains anchored by exact typed value semantics.
- Concept expression arguments must match the occurrence Concept’s physical argument-reference sequence.
- Boolean and Integer constants cannot become equal through host-language equality.
- Full binding key sets and explicit canonical formal descriptors prevent equal-valued slots from authorizing positional rebinding.
- Chains, self-links, cycles and unrelated semantic targets reject.

The structural comparison covers normalized semantic links, syntax/tokens and facets without evaluating expressions. Distinct physical occurrence records remain distinct transport nodes. The public identity delegation therefore does not contradict the graph-text requirement to preserve serialized record identities.

Ownership exclusion is explicit: occurrence declarations enter no owning members, field lists, lexical declarations, component edges or world inventories. Namespace occurrences normalize to the canonical namespace continuation. Contextual occurrences point to the single canonical contextual facade and cannot create a second pair.

These rules make the documented nested-origin acceptance test satisfiable. Actual retained provenance remains an implementation gate.

### Contextual domains include rowless keys without changing Resource.fields

The domain now has two structural inputs: applicable row fields and actual resource-owned canonical fields. The rowless key need not be inserted into `Resource.fields()` or assigned a fabricated row owner.

Deleting the key’s contextual facade and lookup while retaining its canonical namespace member violates the complete reverse index. Deleting membership while retaining the canonical member violates ownership/member inverses. Deleting all source facts remains outside the expressly limited compiler-fact consistency claim.

Cross-owner generic fields retain the canonical field’s selected environment. The relation/resource role owner remains independent. Nested suffixes follow canonical type links, so contextual identity is not sticky.

### Lookup remains finite, root-sensitive and failure-complete

Initial lookup retains captured lexical inputs; continuation uses member mode with unchanged root access. Named bases contribute inherited names and aliases. Explicit continuations preserve selected bound views.

Known rows always take precedence. `absent`, inaccessible, ambiguous and unavailable outcomes have distinct defined payloads and public behavior. Missing required rows reject before lookup. Unknown names in pending universes produce the specified unsupported-query error, while known unavailable-pending rows retain `E_GRAPH_PENDING`.

The canonical-formal ambiguity exception requires actual distinct provider/definition/full-binding contexts. Equal final actuals cannot collapse providers, and repeated routes cannot manufacture ambiguity.

Identity guards and immediate-name contexts keep recursive field/reference graphs finite without enumerating full paths or restarting resolution.

### Surface preserves raw eligibility and canonical identity

Projection partitions cover every known canonical name, including empty public subsets. Root-keyed rows carry checked absence/private distinctions. Found sources must belong to the public subset before dereference, preserving a public alias to an excluded formal without publicizing the formal itself.

Surface owns no borrowed declarations. Its facade is distinct, repeated Surface is idempotent, and later continuation returns to canonical namespaces. Pending status propagates without inventing unknown names or a selected specialization.

### Producer requirements address evidence loss before serialization

Lines 240–252 require owner retention in the actual native semantic operation and key, including optional/nominal forwarding, dependent target formals and `IdentityRoleTarget` extraction. They prohibit replacing the owner with a row/type or guessing it during publication.

The resulting member fact carries actual receiver, raw source, canonical field, role owner, result type and environment. This is sufficiently specific to test distinct owners sharing one row, same-owner alias deduplication and cross-owner generic rows. The choice between an internal tagged term and equivalent typed retained fact does not leave the observable contract undecided.

Anonymous query rows likewise use actual Type/Field records and binder identities. Missing producer facts remain failures of implementation acceptance, not permission for opaque payloads or generic success wrappers.

### Coverage, compatibility and acceptance remain bounded

The ledger covers existing generic metadata, specialized classes, expressions, routines, attachments, locals, query rows and declaration families. Its E/P/L/U distinctions do not make every previously unsupported profile a new language requirement. Confirmed supported observations cannot be hidden behind generic fallback or relabeled classes.

One unreleased v2 carries the coordinated changes. V1 JSON behavior and the 22 fixed snapshots remain preserved. Old readers reject v2; downgrade rejects lost payload, identity or lookup behavior. Current generated roundtrips do not establish historical raw-buffer compatibility.

No CLI surface is introduced. The relevant public surface is the existing graph API, immutable import/export and defined lookup failures.

## 3. Risks and next action

This contract requires substantial producer and importer work. The greatest remaining implementation risks are recursive provenance capture, normalized semantic-link validation, owner retention through forwarding and complete per-kind admission. None is accepted as implemented by this review.

The next action is to merge the two independent verdicts. If both report GO on this exact revision, proceed with the already-authorized GARNS implementation and its synthetic parity, corruption, v1 compatibility and source-review gates. Production cutover and phase-three completion remain separate acceptance outcomes.
