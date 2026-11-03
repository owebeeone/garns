# Component transport extension — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT DOCUMENT ONLY, `dev-docs/Resolver-Application-ComponentTransport-DRAFT.md` at GARNS `5db41cd4a709224fefb79160fc23db9a78db9a92`; proposal dated 2026-11-03.
**Baseline:** Workspace `bd07c263e885be37af5b1fb22b1dff1f8f07d4cd`; GARNS `5db41cd4a709224fefb79160fc23db9a78db9a92`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was read through pinned Git objects. HEADs matched this tuple at both start and end.
**Date:** 2026-11-03
**Axis:** Consistency, including cold public-surface review, requirement provenance, internal coherence, controlling contracts, compatibility and satisfiable acceptance criteria. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings block. I pre-commit to GO on a revision that resolves P2-1, P2-2 and P2-3 as specified.

---

## 0. Evidence base

Read:

- Complete canonical review prompt `/tmp/garns-component-design-consistency.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Pinned workspace `AGENTS.md` and `AGENTS_GWZ.md`, and GARNS `AGENTS.md`. GARNS delegates its GWZ instructions to the parent; no member-local `AGENTS_GWZ.md` exists at the pinned commit.
- Cold, before reading the proposal: complete `garns/resolved_graph/api.py`, `garns/resolved_graph/adapter.py`, and `native/resolver/src/resolved_graph/resolved_graph.taut.py`. The adapter lookup implementation was also reread at lines 234–241.
- Complete proposal, lines 1–76.
- Complete `Resolver-Application-Phase3.md`, particularly lines 5–27 and 61–70.
- Complete `Resolver-Application-WorldPublication-ReviewVerdict.md`, particularly lines 3–5 and 18–20.
- Complete `dev-docs/schemas/ResolvedGraphTaut-DRAFT.md`, including reference semantics, version validation, JSON projection and generation policy.
- `dev-docs/ResolvedGraphText-DRAFT.md`: targeted identity/version/API searches, identity policy at lines 165–222, and import/view contract at lines 475–506.
- Pinned native lookup implementations: `native/parser/src/resolved_graph.rs:280–296` and `native/resolver/src/resolved_graph/mod.rs:397–458`.
- Pinned native application publisher, `native/resolver/src/resolved_graph/build/application.rs:1–230`.
- Targeted ownership and inventory checks in pinned `native/resolver/src/resolved_graph/import.rs`, and test inventory in pinned `native/resolver/tests/application_graph.rs`.

No builds or tests were run. No files, Git state or dependencies were modified. Mutable implementation work and current parallel review reports were not inspected.

The draft names `application_expression_graph` as passing evidence. `native/resolver/tests/application_expression_graph.rs` is absent from the pinned commit. That claimed execution evidence was therefore not used to establish correctness. The pinned authored schema itself does establish availability of the existing expression/callable transport records.

## Problem, requirement provenance, and scope

The requested outcome is a portable representation of the entire resolved graph, preserving identity, sharing and cycles, using a GARNS-owned Taut definition and generated Rust/Python transport. Phase three additionally requires native check/analyze/graph consumers without production Python semantic fallback.

The present review authorizes a component metadata/version **design only**. Implementation of schema/generated files remains behind this design gate. Taut/compiler/runtime, parser/grammar and dependency repositories remain reference-only.

The observed representational problem is supported by pinned evidence. Existing `WorldDetails` contains only a declaration sequence; declarations lack owner and component-view references. The accepted importer validates owned relationships using world inventories, path prefixes and binding coherence. It rejects a member belonging to multiple world inventories. Those checks cannot express one provider declaration shared by several borrowing worlds while retaining its actual owner. The existing `TargetAttachmentRecord` carries an authored module attachment, not general composition membership.

A localized GARNS extension is therefore justified. Reusing `alias_target` alone would not supply membership roles, contextual visibility or selected base views. Broadening path-prefix admission alone would remove checks without supplying the omitted relationships. The proposal correctly avoids making upstream Taut work a prerequisite: the pinned schema demonstrates messages, enums, lists, nullable references and explicit `NodeRef` edges sufficient for the proposed record families.

No unauthorized component expansion was identified. The remaining blockers concern the proposed contract itself: its lookup continuation shape, public failure behavior and identity policy. Optional resource/query/default-publication shortcomings remain separately recorded in the proposal and do not authorize broader work.

## 1. Findings

### [P2-1] Lookup success does not specify the view needed for the next path component

**Location:** Proposal lines 33–40 and 54.

**Violated invariant:** A finite immediate-entry representation must determine both the declaration returned by a completed lookup and the exact namespace context used when lookup continues. Distinct base views must remain distinguishable even when they share one canonical component.

`ComponentViewRecord` explicitly permits several views sharing the same canonical component, with different selected definitions or bindings. `LookupRecord`, however, specifies only a nullable `target`; it neither defines that target’s node category nor records a separate continuation view. Line 40 instructs the reader to “switch[] to the target component view” without defining how that view is selected.

**Counterexample:** A derived creation has two named base views of the same selected definition with different bindings. Both base views retain the derived canonical component, as required by lines 33–34 and 52. Evaluate `World.find(("leftBase", "Member"))` and `World.find(("rightBase", "Member"))`.

If each first-step success targets the canonical component declaration, that target does not distinguish the two continuation views. If success instead targets a `ComponentViewRecord`, the contract has not specified that category, how a terminal `find(("leftBase",))` becomes a public declaration, or how its returned identity relates to the canonical component. Inferring the choice from alias names or membership edges would reintroduce lookup rules the proposal expressly intends to avoid.

**Impact:** Two implementations can satisfy the listed fields and still return different members or bindings after import. The named-base and distinct-bound-view acceptance cases do not currently have a uniquely specified expected result.

**Required correction:** Define a typed success destination and its continuation semantics. For example, specify a public declaration target plus a nullable checked continuation-view reference, with precise rules for component, alias, record/resource and terminal results. An equivalent explicit tagged destination is acceptable. Define validation of that destination against recorded membership without resolving names again.

**Closure test:** Specify a synthetic two-base fixture with different bindings and the same canonical component. Record expected identities for terminal base lookup and both continued member lookups, live and imported. Include rejection of a success entry whose continuation view does not correspond to its recorded destination/membership.

### [P2-2] New lookup outcomes have no public failure contract

**Location:** Proposal lines 36–40 and 70.

**Violated invariant:** Public failure behavior must be defined before implementing the new transport/API shape; deferring implementation does not defer defaults or error semantics.

The cold API establishes structured-path lookup. The existing native binding rejects empty paths/components with `TypeError` and raises `LookupError` when no declaration is found. The proposal introduces `inaccessible` and `ambiguous` outcomes, but does not specify how either maps to `World.find`, what a missing immediate entry means, or what happens when an intermediate result cannot be traversed. Line 70 merely asks reviewers to review failure behavior.

**Counterexample:** Import a world containing an inaccessible `Secret`, an ambiguous `Item`, and no entry for `Missing`. Call `find` on each name, then on `("Secret", "field")` and on a scalar declaration followed by another component. The document permits implementations to use different exception classes, return `None`, expose candidates, or collapse all outcomes without stating which behavior preserves the intended public contract.

**Impact:** The transport outcomes cannot be translated into a testable consumer contract. Live and imported views may diverge precisely on access and ambiguity boundaries this extension is meant to preserve.

**Required correction:** Define the public result/error mapping for found, inaccessible, ambiguous and absent entries, invalid input and failed intermediate traversal. State whether existing `TypeError`/`LookupError` behavior is retained and whether candidate information is externally observable. Distinguish a valid negative lookup from malformed imported evidence, which must fail import rather than become an ordinary lookup miss.

**Closure test:** Add a design-level behavior matrix covering those cases and require the same results for live and imported views. Include invalid path input and a malformed found/negative record rejected before publication.

### [P2-3] Complete-payload edge identity includes source coordinates contrary to the existing identity contract

**Location:** Proposal line 34 (`ComponentEdgeRecord.origin`) and line 44 (membership/lookup identity); controlling `ResolvedGraphText-DRAFT.md:176–205`.

**Violated invariant:** Portable node identity excludes source coordinates and remains stable for unchanged semantic identities across unrelated source changes.

Line 44 derives membership identity from its “complete typed payload.” The membership record’s payload includes `origin`. The controlling graph identity contract expressly excludes source coordinates at lines 178–180 and reiterates at lines 204–205 that source positions do not become node identity. The proposal does not identify an intentional supersession of that policy.

**Counterexample:** Publish a component with one membership edge. Insert a blank line before its authored creation/base clause, leaving creation identity, selected definition, bindings, role, alias, visibility and contextual endpoints unchanged. Its origin coordinates change. Hashing the complete typed membership payload changes its node identity despite unchanged semantic membership.

**Impact:** The prescribed identity rule makes ordinary source positioning affect portable identity and contradicts the existing repeatability contract. This also makes the instruction to retain authored origins conflict with semantic identity stability.

**Required correction:** Separate semantic identity keys from complete record contents. Exclude origin/source coordinates and other observational metadata from edge keys; define the semantic endpoint/role/occurrence information that distinguishes legitimate repeated edges. Alternatively, explicitly propose and justify a scoped identity-policy amendment, rather than silently superseding the existing rule.

**Closure test:** Require unchanged membership IDs after blank-line/comment insertion and unrelated declaration additions, while distinct semantic edges remain distinct. Verify origins still update and round-trip independently of identity.

## 2. Invariant analysis

- **Ownership versus lookup occurrence:** The proposal correctly separates declaration ownership from borrowed occurrence paths. Sharing inventories by reference addresses the demonstrated loss without changing provider ownership.
- **Primary versus inherited views:** Separate component-view nodes can represent one creation with several selected bodies/bindings. The representation fails to carry that distinction through multi-step lookup as currently written; P2-1 addresses this.
- **Definitions versus creations:** The explicit `component`/`definition` distinction and supplied-component formal reference avoid treating every module-definition argument as a created membership edge.
- **Finite lookup versus recursive records:** Immediate namespace entries and explicit field links avoid enumerating infinitely many recursive field paths. This direction is coherent once continuation destinations are specified.
- **Cycles:** Reserving identities before emitting references agrees with the existing flat `NodeRef` model. Acyclic declaration-owner chains do not prohibit recursive field or callable links.
- **Existing attachment meaning:** Keeping `TargetAttachmentRecord` unchanged is consistent with its public API and pinned schema. No misleading reuse was found.
- **Version separation:** Explicit v2, clear old-reader rejection, continued v1 support without invented ownership, and representability-gated downgrade form a coherent compatibility direction. Wire numbers can remain deferred.
- **Import boundary:** Recorded outcomes and structural/reachability validation are consistent with an immutable importer that performs no semantic resolution. The destination typing and negative-result behavior still require the corrections above.
- **Scope:** The design remains GARNS-owned and does not establish necessity for dependency, grammar or upstream compiler changes. No broader implementation permission follows from its listed limitations.
- **Evidence limits:** The existing pinned application tests and schema support the baseline, but the draft’s newer expression-test claim was not independently reproducible from this tuple. No current implementation acceptance is implied.

## 3. Risks and next action

The design must eventually make “recorded accessible membership” validation precise enough to distinguish structural evidence checks from semantic visibility resolution. This review does not require authenticating serialized IDs or proving source semantics again.

The next action is one bounded document revision resolving P2-1 through P2-3, followed by focused re-verdict. Schema/generated implementation should remain behind that gate.
