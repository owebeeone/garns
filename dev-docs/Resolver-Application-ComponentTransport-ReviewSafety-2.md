# Component transport extension DRAFT — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Resolver-Application-ComponentTransport-DRAFT.md` at GARNS `f07930e9976830749d69a5a48155618d95c34eea`; proposal only, dated 2026-11-03. Document-only second-remediation review.
**Baseline:** Workspace root `5b2d54a39b7d7c8d25efb60f3cebe56e522aca00`; GARNS `f07930e9976830749d69a5a48155618d95c34eea`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was inspected through pinned Git objects.
**Date:** 2026-11-03
**Axis:** Safety: accepted malformed states, contextual access, degraded paths, compatibility and authorized scope. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — all three prior Safety P2 findings are closed at the document-design level. No new findings or architectural root causes were established. This verdict accepts the design only.

---

## Prior-finding closure table

| Prior finding | Original counterexample retraced | Revised evidence and disposition |
| --- | --- | --- |
| Safety P2-1: missing lookup continuation view | One canonical creation has differently bound named base views; `left.Row` and `right.Row` must continue through distinct namespaces without acquiring body-private access. | **Closed.** Lines 33–44 establish unique facades and exact owner/view relationships. Lines 36, 48, 82 and 118 require explicit target-matching continuations with fixed root-world access. Line 86 specifies distinct terminal facades, continued record identities and missing/swapped-continuation rejection. |
| Safety P2-2: undefined failures and omitted lookup entries | Delete a required `Row` lookup row, empty a nonempty namespace table, or continue beyond inaccessible/ambiguous prefixes. | **Closed.** Lines 54–68 define public outcomes and malformed-document rejection. Lines 76–84 require complete immediate domains and exposed-context closure, including field-to-namespace transitions. The omitted rows violate import invariants; denied prefixes cannot become successes. |
| Safety P2-3: incomplete inventory validation | Retain `Row`, its field, membership, ownership and lookup facts, but empty only `WorldDetails.declarations`. | **Closed.** Lines 90–104 define an independent ordered inventory derivation; line 120 requires exact equality. The retained `Row` member emits `Row`, then its owned field. An empty or shortened supplied inventory therefore fails import with `E_GRAPH_FORMAT`. Line 104 requires the corresponding deletion and other corruption regressions. |

These closures concern the specification. Executable regressions remain required for implementation acceptance.

## Changed-range analysis and classification

The `971b3e1..f07930e` range changes documents only: the DRAFT, second remediation plan and previous replacement reports.

The DRAFT adds the exact component inventory closure at lines 90–104 and replaces the previous one-direction inventory check with exact closure equality at line 120. The correction defines traversal, exclusions, deduplication, ordering and rejection behavior using the existing proposed records. It does not introduce another API shape, node category, semantic resolver or dependency requirement.

This is the bounded validation-contract correction requested by Safety P2-3. No new architectural root cause was established, and this review does not trigger the architectural stop rule.

## 0. Evidence base

Read or inspected during this re-verdict:

- Complete canonical prompt `/tmp/garns-component-design-safety-2.txt`.
- The exact start and end root/GARNS/Taut HEAD tuple.
- The revised DRAFT, lines 1–144, with targeted rereads of lookup closure and inventory rules.
- The DRAFT diff from `971b3e1` to `f07930e`.
- Complete `Resolver-Application-ComponentTransport-RemPlan-1.md` and `Resolver-Application-ComponentTransport-RemPlan-2.md`.
- Prior replacement Consistency report and the original Safety P2-3 reproduction, correction and regression requirements.
- Commit-range stat confirming no implementation changes.

Retained evidence from this same reviewer’s preceding round includes:

- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Pinned root/member instructions.
- Both original axis reports and the complete prior Safety replacement report.
- `Resolver-Application-Phase3.md` and `Resolver-Application-WorldPublication-ReviewVerdict.md`.
- Existing graph schema, public `api.py` and `adapter.py`, including inventory filtering and lookup.
- Importer ownership/inventory checks, v1 JSON version checks and the owned application graph test baseline.

The intervening committed range contains no changes to those controlling source/API files.

The exact required tuple matched at start and end. No builds, tests, writes, Git mutations, extra agents, mutable implementation inspection or current peer-report access occurred.

## Problem, requirement provenance, and scope

The operator requires the entire portable resolved graph, preserving identity, sharing and cycles through a GARNS-owned Taut definition and generated Rust/Python. Phase three additionally requires native production consumers without Python semantic fallback.

The observed structural insufficiency remains supported by the pinned baseline: a world inventory and declaration paths cannot represent one provider identity borrowed by several worlds or several selected bound views of one creation. Existing ownership checks reject multiple owning inventories; simply removing them would omit replacement ownership evidence. Copying provider nodes would lose identity. Alias targets and authored target attachments do not supply the missing membership and contextual lookup relationships.

The proposed remedy remains localized to GARNS metadata and its publisher/importer/views. Existing schema mechanisms provide concrete feasibility evidence; no upstream Taut, parser, dependency or infrastructure change is shown necessary.

The current review object is the design document only. Later implementation remains limited to the GARNS schema/generated transport and relevant publisher, importer and consumer views after design acceptance. Taut/compiler/runtime, parser/grammar behavior and dependencies remain reference-only.

The new inventory algorithm addresses a demonstrated inconsistency among already transported facts. It does not require source reconstruction or widen implementation authority. Outside-slice publication limitations remain separately recorded at lines 138–140; they continue to constrain eventual phase-three completion.

## 2. Invariant analysis

The following attacks did not establish remaining defects:

- **Original inventory deletion:** Retaining component membership and field ownership while deleting inventory entries now produces a deterministic mismatch against the derived sequence. Deleting all entries cannot masquerade as an empty world.
- **Private declarations:** Inventory derivation is independent of public access. A private resource or callable remains included even when public lookup denies it.
- **Shared providers across worlds:** Fresh per-world seen sets include the same provider declaration identities in each borrowing world. Within one world, repeated routes emit each identity once.
- **Owned and named component routes:** Every listed component edge role participates in inventory traversal. Naming or hiding an edge does not remove its target inventory.
- **Diamonds and distinct bindings:** Seen-view and seen-declaration sets deduplicate shared identities. Differently bound base views retain their distinct members and inventories.
- **Nested data declarations:** Record, trait, context and value-type bodies recurse through directly owned data members. Field-only records use explicit field order; richer namespaces must agree with those field identities and order.
- **Lexical-only scopes:** Captured lexical helpers, builtins and uncreated definition bodies do not enter the inventory merely because lookup can reach them. Adding such an extra entry violates exact equality.
- **Reference versus membership:** Field types, alias targets, resource row types, callable bodies and runtime parameters are not inventory expansion edges. Their graph nodes and APIs remain available without accidentally promoting reference closure into component membership.
- **Ordering and duplication:** The v2 traversal fixes encounter order, while exact equality rejects duplicated, permuted or extra entries. Resource/callable filtering preserves relative order.
- **Cycles:** Identity-set traversal terminates shared/reference cycles. Inventory traversal does not follow recursive field-type links. Existing owner and construction/inheritance cycle restrictions remain intact.
- **Lookup regressions:** The inventory correction does not modify continuation identity, fixed root access, initial/member modes, failure outcomes or required lookup completeness.
- **Compiler trust boundary:** Import verifies relationships among declared facts; it does not certify compiler visibility decisions or authenticate source completeness. The new closure check requires no stronger claim.
- **Compatibility:** The new ordering is explicitly v2-only. V1 enumeration, import rules and IDs remain unchanged; old readers reject v2 and lossy downgrade remains prohibited.
- **Scope:** No broader semantic feature or upstream modification becomes a prerequisite.

## 3. Risks and next action

Implementation must realize these metadata-only validation rules and pass the specified synthetic corruption and parity regressions. This document GO does not accept dirty implementation, production migration or phase-three completion.

The next action is the scoped GARNS schema/publisher/importer/view implementation after the lane owner merges both design verdicts, followed by executable validation and implementation review.
