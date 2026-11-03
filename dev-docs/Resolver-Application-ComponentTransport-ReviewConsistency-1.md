# Component transport extension — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT DOCUMENT ONLY, `dev-docs/Resolver-Application-ComponentTransport-DRAFT.md` at GARNS `971b3e194145237a3087d2bf2e9d8c468bfdfea4`; proposal dated 2026-11-03.
**Baseline:** Workspace root `c3f5e9e663c3ef9540662f5a7f278c7976f72741`; GARNS `971b3e194145237a3087d2bf2e9d8c468bfdfea4`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Reviewed repository evidence was read through pinned `git show` objects. The required HEAD tuple matched at both start and end.
**Date:** 2026-11-03
**Axis:** Consistency, including cold public-surface review, requirement provenance, controlling contracts, internal coherence, compatibility and acceptance criteria. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — all three inherited Consistency P2 findings are closed at the document-design level. No new blocking findings or new architectural root causes were established. This verdict accepts the proposed design only.

---

## Prior-finding closure table

This fresh reviewer replaces the original Consistency reviewer. Each original counterexample was independently retraced against the revised document.

| Prior finding | Original counterexample retraced | Revised evidence and result |
| --- | --- | --- |
| Consistency P2-1: lookup success omits continuation view | One creation has two named views of the same base with different bindings; terminal prefix results and continued `left.Row`/`right.Row` must remain distinct. | **Closed.** Lines 33–44 distinguish canonical creation, namespace facade and denoted view. Line 36 requires declaration targets and exact namespace continuations. Line 86 specifies distinct DA/DB terminal identities and VA/VB continuations; lines 82 and 102 require rejection of swapped or missing continuations. The original ambiguity is resolved without importer-side selection. |
| Consistency P2-2: public lookup failures unspecified | Query inaccessible, ambiguous and missing names; continue beyond denied prefixes and scalar leaves; delete a required lookup entry. | **Closed.** Lines 54–68 define input rejection, terminal success, immediate misses, inaccessible/ambiguous prefixes, unavailable outcomes and malformed evidence. Lines 76–84 derive required domains and exposed contexts, distinguishing a legitimate absent name from an omitted required row. Line 88 requires the same regression matrix for live and imported views. |
| Consistency P2-3: complete-payload edge identity includes coordinates | Insert blank lines/comments before a membership clause, changing origin but preserving semantic relationships. | **Closed.** Line 92 expressly excludes origins, coordinates and observational metadata from identity keys. Equal-key edge ordinals exclude unrelated declarations and nonidentical edges. Line 128 requires unchanged view/membership IDs while origins update and round-trip. This agrees with the controlling coordinate-independent identity policy. |

These are specification-level closures. No executable implementation or regression suite is accepted by this report.

## Changed-range analysis

The `5db41cd..971b3e1` diff contains the revised DRAFT and three process documents: the two initial reports and merged remediation plan. It contains no implementation changes.

The revised DRAFT materially changes the shared interface: declaration facades, owner exceptions, initial/member lookup modes, captured lexical inputs, selected-source/dereferenced-target relationships, explicit continuations, negative/unavailable results, completeness closure and semantic identity keys. I therefore reviewed these as a replacement review rather than relying solely on the original reviewer’s pre-commitment.

The changes preserve the existing meanings of declaration/expression/field records and target attachments. They explicitly introduce v2 rather than silently changing v1. No existing phase-three outcome is waived, and no upstream dependency change becomes a prerequisite.

## 0. Evidence base

Read or inspected:

- Complete canonical prompt `/tmp/garns-component-design-consistency-1.txt`, including the replacement and inherited-closure mandate.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Pinned root `AGENTS.md`, `AGENTS_GWZ.md`, and GARNS `AGENTS.md`.
- Cold public-surface evidence before the proposal: `garns/resolved_graph/api.py`, the existing schema, and the adapter through its `World.find` implementation at lines 234–241.
- Complete revised DRAFT, lines 1–128.
- Both initial axis reports and `Resolver-Application-ComponentTransport-RemPlan-1.md`.
- The DRAFT diff from `5db41cd` to `971b3e1`.
- `Resolver-Application-Phase3.md`, including authority, component boundaries, work order and remaining deliverables at lines 65–70.
- Complete `Resolver-Application-WorldPublication-ReviewVerdict.md`.
- Complete `dev-docs/schemas/ResolvedGraphTaut-DRAFT.md`.
- `ResolvedGraphText-DRAFT.md:155–222` and `475–506`, covering identity, cycles and immutable import.
- `native/resolver/src/resolved_graph/mod.rs:397–458`, establishing the existing inventory/path/field lookup route.
- `native/parser/src/resolved_graph.rs:280–296`, establishing native Python lookup exception categories.
- `native/resolver/src/resolved_graph/build/application.rs:1–230`, including current owned component publication.
- Targeted importer checks, especially `import.rs:300–314` and `355–382`.
- `json_profile.rs:220–246` and generated `deny_unknown_fields` declarations, confirming the existing exact-field/version boundary.
- The pinned `application_graph.rs` test inventory, including owned components, resource fields, recursive records and malformed ownership/binding cases.

The exact root/GARNS/Taut HEAD tuple was checked before and after review and matched both times. No files, Git state or dependencies were modified. No builds or tests were run. Dirty implementation sources and the current replacement peer report were not inspected.

## Problem, requirement provenance, and scope

The operator requires the entire resolved graph to preserve identity, sharing and cycles through portable JSON backed by a GARNS-owned Taut definition and generated Rust/Python. Phase three additionally requires production check/analyze/graph consumers to use the Rust scheduler without Python semantic fallback.

The concrete transport loss is demonstrated by the pinned schema and importer. `WorldDetails` supplies an inventory but no component-view or membership relationships. Import currently rejects one declaration appearing in multiple world inventories and enforces world path prefixes. Those restrictions cannot preserve a provider’s single identity while exposing it through several borrowing worlds and contextual paths.

The proposed remedy remains localized to GARNS graph metadata. Copying provider nodes loses sharing. Removing prefix checks alone removes evidence without replacing ownership or access relationships. Reusing `TargetAttachmentRecord` changes its established authored-attachment meaning. Publishing edges alone would leave the importer responsible for semantic lookup.

Existing schema messages, enums, lists, binding sequences and explicit `NodeRef` links provide concrete feasibility evidence for the proposed shape. No upstream Taut feature, dependency update or infrastructure change is demonstrated necessary. In-flight prototype results are explicitly excluded as acceptance evidence.

The present editable object is the design document only. Later schema/generated/publisher/importer/view work remains behind this design gate. Taut/compiler/runtime, parser/grammar behavior and dependencies remain reference-only.

The outside-slice limitations at lines 122–124 remain separate unfinished work. They can block complete phase-three migration for affected programs, but do not authorize unrelated implementation or invalidate this component metadata design.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Canonical creation versus selected body:** A primary facade is the canonical creation; bound base facades remain distinct declarations with their own denoted views. Base members belong to the exact base facade. A shared diamond can reuse the same bound facade without multiple declaration owners.
- **Definition versus creation:** Uncreated definition views have null canonical components and independent authored-definition identities. Nested definition lookup therefore need not fabricate creation.
- **Ownership versus namespace interpretation:** Line 40 explicitly handles namespace-valued members and context-independent template-formal descriptors. These exceptions reconcile direct membership with the one-facade-per-view rule.
- **Public surface:** `World.find` retains structured input and TypeError/LookupError categories, supplies stable v2 outcome codes, stops at inaccessible/ambiguous prefixes and never returns an arbitrary candidate. Unavailable results remain explicit capability evidence.
- **Initial versus member lookup:** Captured lexical inputs apply to initial lookup. Namespace continuation uses member mode even when re-entering the primary view, while root-world access remains fixed.
- **Finite lookup with cycles:** Immediate domains and identity-set reachability avoid full-path enumeration. Recursive field types consume supplied path components. Alias-only forwarding cycles are rejected.
- **Richer record/resource namespaces:** Explicit namespace continuations take precedence over field traversal. Exposed-context closure includes field/type/resource-row suffix transitions, preventing those routes from bypassing required namespace rows.
- **Completeness without semantic re-evaluation:** Import checks declared candidates, required rows, typed dereference relationships and continuation identity. It does not choose lexical winners or recompute visibility. The document explicitly distinguishes structural consistency from authenticating compiler correctness.
- **Private checked references:** Expression/type links may legitimately point outside public inventories. Their validation does not require making private helpers publicly reachable.
- **Identity:** View/facade key dependencies exclude inverse backreferences. Semantic edge keys exclude origins and unrelated ordering. Reserving identities before emitting links remains consistent with permitted semantic cycles.
- **Compatibility:** Existing exact-field readers reject v2. New readers retain v1 behavior and IDs; downgrade requires representability and rejects loss of sharing or selected-view identity.
- **Controlling contracts:** The proposal retains target-attachment meaning, coordinate-independent identity and immutable import. Its v2 boundary makes the ownership/lookup extension explicit; no silent supersession of the accepted owned-only checkpoint was found.

## 3. Risks and next action

Implementation must translate the specified domain/closure algorithm, facade exceptions and alias/binding relationships into shared structural validation. Passing schema generation alone will not establish those invariants or phase-three completeness.

The next action is the bounded GARNS schema/publisher/importer/view implementation permitted after design acceptance, followed by executable synthetic regressions and implementation review. This GO does not accept the dirty implementation, production cutover, dependency changes or completion of phase three.
