# Component transport extension — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT DOCUMENT ONLY, `dev-docs/Resolver-Application-ComponentTransport-DRAFT.md` at GARNS `f07930e9976830749d69a5a48155618d95c34eea`; proposal dated 2026-11-03.
**Baseline:** Workspace root `5b2d54a39b7d7c8d25efb60f3cebe56e522aca00`; GARNS `f07930e9976830749d69a5a48155618d95c34eea`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was inspected through pinned Git objects. The required HEAD tuple matched at both start and end.
**Date:** 2026-11-03
**Axis:** Consistency, including public-surface behavior, controlling contracts, requirement provenance, inventory traversal and prior-finding closure. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open Consistency findings. The three original Consistency findings remain closed. The inventory deletion counterexample is now explicitly rejected by the design. No new architectural root cause was established. This verdict accepts the document design only.

---

## Prior-finding closure table

| Prior finding | Independent retrace and current evidence | Disposition |
| --- | --- | --- |
| Consistency P2-1: missing lookup continuation view | Replayed two named, differently bound base views sharing one canonical creation. Lines 33–44 retain distinct facades and views; line 36 requires the exact continuation. The fixture at line 86 distinguishes terminal DA/DB and continued bound records. Lines 82 and 118 reject missing or swapped continuations. | Remains closed at design level. |
| Consistency P2-2: undefined public lookup failures | Replayed inaccessible, ambiguous and missing names, denied intermediate prefixes, scalar suffixes and omitted required rows. Lines 54–68 retain the outcome matrix; lines 76–84 retain derivable domains and exposed-context completeness. The inventory addition does not alter these rules. | Remains closed at design level. |
| Consistency P2-3: coordinates included in edge identity | Replayed blank-line/comment insertion and unrelated declaration/edge insertion. Line 108 excludes origins and observational metadata from semantic keys; line 144 requires stable IDs with independently updated origins. Inventory ordering is not added to those identity keys. | Remains closed at design level. |
| Prior-round Safety P2-3: inventory omissions accepted despite retained membership | Independently replayed deletion of `Row`, its field, a resource or callable, and replacement with an empty inventory while retaining members, owners and lookup evidence. Lines 92–100 now derive the exact required sequence independently of the supplied inventory. Lines 98 and 120 require rejection of every mismatch with `E_GRAPH_FORMAT`; line 104 names these corruptions as required regressions. | Counterexample resolved at design level. This independent Consistency conclusion does not substitute for the Safety reviewer’s own closure. |

No tests were executed. These closures assess the specified contract and required regression outcomes, not an implementation.

## Changed-range analysis and classification

The `971b3e1..f07930e` diff contains four documents: the DRAFT, RemPlan-2 and the two previous replacement reports. The DRAFT adds the exact component inventory closure and replaces its former one-way inventory reachability requirement with exact ordered equality.

This is a **bounded validation-contract correction**. It uses existing proposed view/member/edge relationships, identity sets and declaration categories. It adds no node category, API shape, schema mutation, dependency requirement or semantic evaluation route.

The revision explicitly assigns the derived order to v2 while retaining v1 enumeration and import behavior. That boundary avoids silently asserting that the new traversal order already describes every existing adapter.

No new bounded finding or architectural root cause was established in this review. The review-loop architectural stop is therefore not triggered by this report.

## 0. Evidence base

Read or inspected:

- Complete canonical prompt `/tmp/garns-component-design-consistency-2.txt`, including the second-remediation mandate.
- Retained process authority and prior review context from `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`, root/member instructions and the preceding same-axis review.
- At the new pinned SHA, public API identity, aliases, `World.declarations`, `World.find` and convenience inventories; the adapter’s declaration traversal and lookup implementation; and the existing declaration/type/field/callable/binding/attachment schema.
- Complete revised DRAFT, lines 1–144, with a separate reread of lookup-domain and exposed-context rules at lines 72–88.
- DRAFT diff from `971b3e1` to `f07930e`.
- Complete committed RemPlan-1 and RemPlan-2.
- Original Consistency counterexamples and the preceding Consistency replacement closure table.
- Prior-round `ReviewSafety-1.md`, including its complete inventory-deletion counterexample and bounded classification. The initial reports were also read in the preceding review.
- Commit-range stat confirming the revision contains documents only.
- A targeted diff confirming no changes since the preceding reviewed SHA to the controlling API, adapter, schema, Phase3 document, WorldPublication verdict, graph-text contract or schema-design document.
- A targeted history diff confirming the accepted importer has not changed since the owned-publication checkpoint.

The previously read, unchanged controlling evidence includes Phase3 authority and remaining deliverables; the accepted WorldPublication boundary; the existing exact-field/version profile; coordinate-independent graph identity; immutable import requirements; and current inventory/path-prefix restrictions.

The exact root/GARNS/Taut HEAD tuple was checked before and after review and matched both times. No writes, Git mutations, builds, tests or additional agents were used. Dirty implementation and the current parallel report were not inspected.

## Problem, requirement provenance, and scope

The operator requires portable transport of the entire resolved graph with identity, sharing and cycles preserved, using a GARNS-owned Taut definition and generated Rust/Python. Phase three also requires Rust-backed production check/analyze/graph consumers without Python semantic fallback.

Existing inventory/path-prefix transport cannot represent a provider’s unchanged ownership and identity across multiple borrowing worlds or distinguish selected base views solely through paths. The previously reviewed schema and importer provide concrete evidence of that limitation.

The new inventory correction addresses a narrower confirmed defect: supplied inventories could omit declarations despite retaining enough membership metadata to prove those declarations belong in the inventory. Exact recomputation remedies that defect without source resolution.

The proposed mechanisms remain within the existing supported Taut route: records, enums, lists and explicit graph references. Copying provider declarations would lose identity; removing ownership checks would omit replacement evidence; target attachments retain a different established meaning. No upstream Taut, parser/grammar, dependency or infrastructure change is shown necessary.

The current editable object is the design document. Schema/generated implementation remains gated on design acceptance. Taut/compiler/runtime, parser/grammar behavior and dependencies remain reference-only. The unrelated publication limitations at lines 138–140 remain separately recorded unfinished work and do not authorize broader implementation.

No unsupported prerequisite or unauthorized scope expansion was established.

## 2. Invariant analysis

The changed traversal was attacked against the following cases:

- **Original deletion:** A primary view containing `Row`, its owned field, a resource and callable still derives those eligible identities after any supplied inventory entry is removed. Exact sequence equality rejects deletion, empty replacement, duplication, extras and permutation.
- **Nested data declarations:** Record, trait, context and value-type members are traversed immediately in recorded order. Field-only records use their explicit field sequence; richer namespaces must agree with those field identities and order while retaining direct non-field declarations.
- **Referenced external types:** A field’s declared type is not an inventory traversal edge. An external type remains graph data without being accidentally promoted into the world’s component inventory.
- **Resources and callables:** Resource-row references and callable bodies/parameter lists do not expand inventory membership. Their separate APIs retain those links. Ordinary directly owned resources and callables themselves remain included.
- **Owned and shared components:** All four component edge roles contribute target inventories. Named aliases and visibility do not suppress the target’s declarations. Separate per-world seen sets preserve the same provider identities in both borrowing worlds.
- **Diamonds and cycles:** Per-world view/declaration identity sets terminate shared/reference cycles and deduplicate repeated routes. Distinct bound base views retain distinct declaration identities.
- **Private declarations:** Inventory membership is independent of public lookup access. A private declaration remains enumerable while its lookup row may deny access.
- **Lexical-only namespaces:** Captured helpers, builtins and uncreated module/world definition bodies are not traversed solely because lookup can reach them. They enter inventory only through the specified component/data-membership routes.
- **Facades and descriptors:** Metadata references alone do not emit canonical facades or source descriptors. A record/resource/callable facade that is an ordinary body member is emitted under its actual declaration kind. This agrees with the earlier facade exceptions.
- **Ordering:** Member/data traversal precedes component edges, with recorded order and first-encounter identity deduplication. The sequence is deterministically derivable without sorting names, hash-map iteration or semantic resolution.
- **Lookup and identity regression:** The addition neither changes fixed root-world access and continuation validation nor places inventory order or source coordinates into semantic identity keys.
- **Compatibility:** The exact closure is explicitly a v2 rule. Existing v1 enumeration, canonical text/IDs and import checks remain unchanged; lossy downgrade remains unsupported.

These attacks did not establish an internal contradiction or an unsatisfiable acceptance requirement.

## 3. Risks and next action

The implementation must enforce exact inventory equality and preserve the distinction between component membership, lookup reachability and referenced graph data. A schema that merely stores the new relationships will not enforce these invariants by itself.

The next action is to complete the dual-axis verdict merge for this exact document tuple. If accepted, proceed with the scoped GARNS implementation and executable synthetic regressions. This GO does not accept dirty source, production migration, dependency changes or phase-three completion.
