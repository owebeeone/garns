# Component transport extension DRAFT — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Resolver-Application-ComponentTransport-DRAFT.md` at GARNS `5db41cd4a709224fefb79160fc23db9a78db9a92`; proposal only, dated 2026-11-03. Document-only review.
**Baseline:** Workspace root `bd07c263e885be37af5b1fb22b1dff1f8f07d4cd`; GARNS `5db41cd4a709224fefb79160fc23db9a78db9a92`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was read through `git show` at these pinned revisions.
**Date:** 2026-11-03
**Axis:** Safety: accepted malformed states, contextual access, degraded lookup and mixed-version behavior. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified.

---

## 0. Evidence base

Read:

- The complete canonical review prompt, `/tmp/garns-component-design-safety.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Root `AGENTS.md` and `AGENTS_GWZ.md` at the pinned root SHA, and member `AGENTS.md` at the pinned GARNS SHA. The member correctly delegates workspace instructions to its parent.
- The complete controlling DRAFT, lines 1–76.
- `dev-docs/Resolver-Application-Phase3.md`, including authority, editable-component boundary, supported route, accepted checkpoints and remaining deliverables.
- `dev-docs/Resolver-Application-WorldPublication-ReviewVerdict.md`, including the accepted owned-only transport and import checks.
- `native/resolver/src/resolved_graph/resolved_graph.taut.py`, covering existing declaration, world, field, callable, expression, binding and graph-document shapes.
- Complete `garns/resolved_graph/api.py` and `adapter.py`, including `World.find`, alias dereferencing, component inventories, fields, callables and expression references.
- Complete `garns/resolved_graph/native.py`.
- `native/resolver/src/resolved_graph/mod.rs`, targeted lines 210–259 and 413–458, establishing native world selection and current path/field lookup.
- `native/resolver/src/resolved_graph/import.rs`, targeted lines 1–95, 177–625 and 691–822, covering allocation, owned-world restrictions, category and binding checks, aliases, field links and sequence cycles.
- `native/resolver/src/resolved_graph/json_profile.rs`, lines 220–246, establishing exact envelope checks and explicit v1 rejection of other versions.
- Complete pinned `native/resolver/tests/application_graph.rs`, including owned components, recursive records, fixed JSON and malformed ownership/binding cases.
- The reviewed commit’s stat and recent pinned history. The reviewed commit changes only the 76-line DRAFT.

The DRAFT names `application_expression_graph` tests as feasibility evidence. `git show` confirmed that `native/resolver/tests/application_expression_graph.rs` is absent from the pinned revision. I did not inspect the working-tree copy or rely on its results.

The exact root/GARNS/Taut HEAD tuple was checked at both start and end and matched the required tuple on both occasions. No builds, tests, edits, Git mutations, working-tree source review or additional agents were used.

## Problem, requirement provenance, and scope

The operator’s requested outcome is a complete portable resolved graph that preserves identity, sharing and cycles, using the GARNS-owned Taut contract and generated Rust/Python, with production consumers ultimately backed by the Rust scheduler. This review concerns only the proposed component metadata and immutable lookup design.

The structural problem is demonstrated by pinned evidence. The schema has a world declaration inventory but no explicit component-view or membership records. The importer rejects declarations belonging to multiple world inventories and requires component path-prefix agreement. Native `find` searches inventory paths and then follows field links. Those representations cannot simultaneously preserve one provider identity, multiple borrowing paths and distinct selected base views.

Localized alternatives were considered:

- Copying provider nodes loses shared identity.
- Removing inventory/prefix checks admits relationships without replacement ownership evidence.
- Reusing target attachments changes their established authored-attachment meaning.
- Publishing only membership edges leaves the importer responsible for semantic name resolution.

An explicit GARNS transport extension is therefore justified. The existing schema already demonstrates the required representation mechanisms: tagged records, references, sequences, bindings and versioned documents. No upstream Taut, parser, dependency or infrastructure change is established as necessary.

The expression-test evidence named in DRAFT line 15 is unavailable at this tuple. This limits that particular feasibility claim; it does not negate the independently demonstrated need for explicit component relationships or establish a dependency prerequisite.

Authorized implementation after design approval remains GARNS-owned schema/generated records and the relevant publisher, importer and consumer views. This review authorizes no implementation itself. Taut, parser/grammar behavior and dependency repositories remain reference-only. The limitations recorded at lines 74–76 remain separate work; their discovery does not authorize unrelated expression/resource changes.

## 1. Findings

### [P2-1] Lookup records do not identify the view used for the next path component

**Location:** DRAFT lines 33–36 and 40; identity rules at lines 44–46.

**Violated invariant:** Immutable lookup must preserve selected-view identity without reconstructing inheritance or inferring identity from paths.

The design deliberately permits multiple views of one canonical component. An `owned_base` retains the source component, and bound base views remain distinct. However, a found `LookupRecord` carries only a declaration `target`. Line 40 then requires traversal to “switch[] to the target component view,” without recording which view that means.

**Credible state sequence:**

1. A created component `C` has primary view `V` and two named base views `VA` and `VB`.
2. Both base views have canonical component `C`; they select the same authored base with different captured bindings.
3. `V` contains named edges `left → VA` and `right → VB`. Both expose a member `Row`, with distinct selected identities.
4. `World.find(["left", "Row"])` consumes the first entry. Its returned declaration identity does not independently identify `VA`: the canonical component is `C`, and an alias declaration’s own `component_view` describes its declaring context.
5. Continuing through `C`’s primary view selects the wrong namespace. Selecting `VA` from the alias, edge ordering or binding comparison requires an additional rule and relationship absent from the proposed lookup payload.

The terminal declaration returned for a prefix and the context required to continue through that prefix are different facts. A single declaration target does not encode both.

**Impact:** Named or diamond bases can return the wrong selected declaration, fail despite successful native lookup, or require importer-side semantic reconstruction. Choosing an incorrect continuation also risks applying the wrong private-access context.

**Required correction:** Record an explicit continuation view/context for namespace-valued found entries, independently of the terminal declaration target. Define when it is required or null, how it relates to the membership edge and target, and how external access context is preserved when continuing. Validate that relationship structurally. An equally explicit alternative is acceptable if it does not infer the selected view from display paths or rerun inheritance resolution.

**Closure/regression test:** Specify and later exercise two named bound views sharing one canonical creation and selected definition, but differing in actuals and `Row` identity. Verify both prefix results and `left.Row`/`right.Row` results before and after import. Reject a missing continuation or a continuation swapped to the other view. Include a private member to demonstrate that continuation does not acquire body-private access.

### [P2-2] Public lookup failures and omitted-entry behavior remain undecided

**Location:** DRAFT lines 36–40, 54, 58 and 70.

**Violated invariant:** Public API failure behavior and defaults must be defined before approving the transport shape; malformed or incomplete transport must not silently become an ordinary lookup miss.

The proposal introduces `inaccessible` and `ambiguous` outcomes but does not specify their public behavior. Line 70 asks reviewers to review failure behavior rather than defining it. No rule states what happens when an immediate lookup entry is absent, how absence differs from an incomplete table, or whether an ambiguous prefix stops traversal immediately.

The validation list constrains entries that exist, but supplies no completeness rule for the externally usable namespace.

**Credible state sequence:**

1. A valid world has a directly authored public `Row`, represented in its primary view and inventory.
2. Its lookup sequence is empty, or its `Row` entry is deleted.
3. All listed per-entry lookup checks hold vacuously; ownership and membership remain coherent.
4. `World.find(["Row"])` now has no defined distinction between “this name does not exist” and “the required checked result was omitted.”
5. Separately, a document containing `ambiguous` or `inaccessible` has no specified Python exception behavior, diagnostic payload or rule prohibiting candidate selection as recovery.

**Impact:** Implementations can disagree on accepted documents and observable API behavior. Incomplete metadata can masquerade as a legitimate missing name, while ambiguous lookup can degrade into an arbitrary success. Callers cannot reliably distinguish a valid negative result from unsupported or malformed transport.

**Required correction:** Define the complete `World.find` outcome contract: invalid input, absent name, inaccessible name, ambiguity, terminal success and failure at an intermediate component. State the default for omitted entries and the required completeness boundary for each exposed context. Define how the publisher establishes that boundary and how import checks its structural evidence without resolving source. Missing required evidence must fail import or produce an explicitly defined unsupported state, rather than silently changing lookup results.

**Closure/regression test:** Add a design-level outcome matrix and synthetic acceptance cases for each outcome at both the first and a later component. Include deletion of a required public-member entry, an empty lookup table for a nonempty exposed namespace, ambiguity with multiple candidates, and attempted traversal beyond inaccessible/ambiguous prefixes. Specify exact Python exception classes and ensure no candidate is returned as success.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Two worlds sharing one provider:** Separate declaration ownership and membership edges can preserve one provider identity across inventories. The proposal explicitly prohibits ownership reassignment.
- **Identical names and bindings:** Creation and view identities are expressly independent of display paths and discovery order. Distinct created providers remain distinct.
- **Recursive records and callables:** Reserved identities and explicit links preserve cycles without tree expansion. Finite immediate lookup tables avoid enumerating infinitely many recursive field paths.
- **Owner/category corruption:** The proposal requires category-correct references, acyclic declaration ownership, unique field/parameter ownership and validation of unused entries. These are appropriate structural requirements; this document review does not certify a future implementation.
- **Private body references:** Keeping checked expression links avoids requiring public lookup to expose private members merely so a callable body can refer to them. P2-1 still requires the continuation context to be explicit.
- **Mixed-version input:** The pinned reader explicitly requires version 1. The proposed separate v2 boundary preserves rejection rather than silently changing v1 meanings.
- **Lossy downgrade:** The proposal requires a representability check and explicit rejection where sharing, contextual membership or selected-view identity would be lost.
- **Scope expansion:** No upstream change is proposed or shown necessary. The design keeps unrelated publication limitations visible rather than declaring phase three complete.

Membership-cycle legality is less explicit than declaration-owner-cycle legality. The implementation specification should distinguish permitted shared/reference cycles from impossible creation or inheritance cycles and use terminating graph walks. I did not establish a separate reproducible defect from that omission under the document’s other ownership requirements.

## 3. Risks and next action

This is a design review, not acceptance of current implementation, test results or production migration. The named in-flight expression evidence remains outside the reviewed tuple.

The next action is one bounded document revision defining explicit lookup continuation context and the complete failure/completeness contract, followed by focused originating-reviewer verification of P2-1 and P2-2. Schema and generated implementation should remain gated on that correction.
