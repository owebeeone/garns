# Component transport extension DRAFT — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Resolver-Application-ComponentTransport-DRAFT.md` at GARNS `971b3e194145237a3087d2bf2e9d8c468bfdfea4`; proposal only, dated 2026-11-03. Document-only review.
**Baseline:** Workspace root `c3f5e9e663c3ef9540662f5a7f278c7976f72741`; GARNS `971b3e194145237a3087d2bf2e9d8c468bfdfea4`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was read through pinned `git show` objects.
**Date:** 2026-11-03
**Axis:** Safety: accepted malformed states, contextual access, degraded paths, compatibility and scope. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one new P2 finding blocks. Prior Safety P2-1 and P2-2 are closed at the design level. I pre-commit to GO on a revision resolving P2-3 as specified.

---

## Prior-finding closure

This replacement review independently retraced both original Safety counterexamples.

| Prior finding | Retrace and revised evidence | Disposition |
| --- | --- | --- |
| Safety P2-1: missing continuation view | DRAFT lines 33–44 establish unique declaration facades, exact view inverses and base-body ownership. Lines 36, 48, 82 and 102 require an explicit continuation matching the dereferenced target facade while preserving root access. The two named bound bases at line 86 return distinct facades and records; missing or swapped continuations violate an explicit import invariant. | Closed for this document-only design. Executable regression remains an implementation gate. |
| Safety P2-2: undefined failures and omitted lookup entries | Lines 54–68 define invalid input, misses, access failures, ambiguity, unavailable queries and malformed transport. Lines 76–84 derive immediate-name domains and exposed-context closure independently of successful full paths. Deleting `Row` while retaining its namespace input, or emptying a nonempty namespace table, violates mandatory completeness. Intermediate inaccessible/ambiguous results stop with specified errors. | Closed for this document-only design. Executable regression remains an implementation gate. |

## Changed-range analysis

The object diff is `5db41cd..971b3e1`. The DRAFT expands from 76 to 128 lines; the other committed changes are prior review reports and the merged remediation plan.

The materially changed interface includes declaration facades, view roles, declaration-owner boundaries, lexical inputs, initial/member lookup modes, selected-source and dereference evidence, continuation views, unavailable outcomes, structural domain closure, field-to-namespace transitions and semantic identity keys.

I attacked these changes as a replacement Safety reviewer rather than treating the previous proofs as sufficient. The original lookup failures are corrected. A separate omission remains in the inventory side of the contract: lookup completeness is now structurally enforceable, but inventory completeness is not specified correspondingly. P2-3 is a bounded validation-contract correction within the proposed architecture, not a proposal for another node category or upstream change.

## 0. Evidence base

Read:

- Complete canonical replacement prompt `/tmp/garns-component-design-safety-1.txt`, including inherited closure duties and pinned document-only scope.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Pinned root `AGENTS.md` and `AGENTS_GWZ.md`, and pinned GARNS `AGENTS.md`.
- Complete revised DRAFT, lines 1–128, and its diff from `5db41cd`.
- Both initial ComponentTransport review reports and complete `Resolver-Application-ComponentTransport-RemPlan-1.md`.
- Complete `Resolver-Application-Phase3.md` and `Resolver-Application-WorldPublication-ReviewVerdict.md`.
- Complete pinned `native/resolver/src/resolved_graph/resolved_graph.taut.py`.
- Complete pinned `garns/resolved_graph/api.py` and `adapter.py`, particularly `_World.declarations` and `_World.find`.
- Pinned `native/resolver/src/resolved_graph/import.rs`, lines 177–330, covering world inventory admission and ownership association.
- Pinned `native/resolver/src/resolved_graph/json_profile.rs`, lines 210–255, covering the exact envelope and version boundary.
- Pinned `native/resolver/tests/application_graph.rs`, lines 1–180, including owned inventories, distinct creations, shared bound types, owned module members and resource-row field identity.
- Commit-range stat confirming only documents changed.

The exact root/GARNS/Taut HEAD tuple matched the required tuple at both start and end.

No files or Git state were modified. No builds, tests, additional agents, mutable implementation sources or current parallel reports were used.

## Problem, requirement provenance, and scope

The operator requires the entire portable resolved graph, preserving identity, sharing and cycles through a GARNS-owned Taut contract and generated Rust/Python. Phase three additionally requires Rust-backed production consumers without a Python semantic fallback. This object proposes only the component metadata/version design needed for shared and inherited identities and immutable lookup.

The pinned schema and importer demonstrate the structural problem. Worlds currently carry declaration inventories without explicit component views or membership roles. Import associates members with a world inventory and rejects a declaration appearing in multiple owned world inventories. That cannot represent one provider declaration shared by two borrowing worlds while preserving its actual owner. The existing adapter also resolves paths semantically, whereas an imported graph must use captured facts.

Localized alternatives were considered. Copying provider nodes loses identity; removing current ownership checks supplies no replacement relationship; `alias_target` alone cannot distinguish component membership and selected views; changing target attachments would alter their existing authored-attachment meaning. Dedicated GARNS records are justified.

The existing schema supplies messages, enums, lists, optional references and tagged records. No dependency or infrastructure change is established as a prerequisite. The draft correctly distinguishes unaccepted prototype activity from pinned acceptance evidence.

Authorized implementation after review is limited to the GARNS schema/generated transport and relevant publisher, importer and consumer views. This review itself authorizes no implementation. Taut/compiler/runtime, parser/grammar behavior and dependency repositories remain reference-only. Unrelated expression/resource/default-publication limitations remain separate unfinished work; they do not justify expanding this design.

P2-3 concerns an enforceable relationship among already proposed GARNS records. It does not require source resolution or a dependency change.

## 1. Findings

### [P2-3] Inventory omissions can pass the specified validation despite complete membership and lookup evidence

**Location:** DRAFT line 35; inventory validation at line 104; contrast with exact lookup completeness at lines 76–84.

**Violated invariant:** `World.declarations` must expose the complete identity-deduplicated component inventory, consistently with the transported membership and owned declaration structure. Structurally detectable inventory loss must not become an accepted partial graph.

Line 35 distinguishes complete inventory closure from lookup-input closure but does not define the inventory closure or require equality between that closure and `WorldDetails.declarations`. Line 104 checks that an included shared entry has a membership route. It supplies no converse requirement that required component declarations appear in the inventory.

**Credible reproduction:**

1. Publish a world with an ordinary directly owned record `Row` and field `id`.
2. Retain the primary view, its `Row` member, `Row`'s field sequence, declaration owners, field type, all required lookup rows and all continuations.
3. Replace only the world's declaration inventory with an empty sequence.
4. Category checks, owner checks, facade inverses, membership checks, lookup domain completeness and selected-source validation still hold.
5. The shared-entry inventory check holds vacuously. The specification supplies no exact inventory-closure check rejecting this document.
6. `World.find(["Row"])` returns the record, while `World.declarations()` returns no declarations. Resource and callable convenience inventories can similarly become empty despite valid component members and lookup results.

This is distinct from omitting source declarations from compiler-authored namespace facts. The necessary membership and declaration evidence remains present in this example; the inconsistency is detectable without rechecking source semantics.

**Impact:** An accepted imported graph can silently omit component declarations from enumeration while lookup still finds them. Backend consumers using inventories can miss records, resources or callables, violating the entire-graph and live/imported parity requirements.

**Required correction:** Define the component inventory closure over the proposed view/member/edge and nested declaration structures, including the existing inventory exclusions and the treatment of namespace facades, formals, lexical helpers and referenced external types. Require the supplied inventory to contain exactly that identity set, without duplicates, in the prescribed deterministic order. Keep this closure separate from public lookup accessibility and lexical-input closure.

**Closure/regression test:** Starting from a valid world containing a record/field, resource and callable, delete each required inventory entry independently while preserving membership, ownership and lookup evidence; import must reject each corruption. Reject an empty inventory for a nonempty required closure. Verify private component declarations remain inventoried where required, lexical-only helpers are excluded, and two worlds sharing one provider retain the same provider identities in both complete inventories. Require live/imported enumeration and order parity.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Named and differently bound bases:** Unique facade/view inverses and explicit continuation views preserve the distinction between terminal declaration identity and continuation namespace.
- **Diamond inheritance:** A base facade belongs to the canonical creation rather than an incoming base edge. Several routes can share the same bound view without assigning multiple declaration owners.
- **Shared-provider access:** Lookup keys include the original root world; continuation remains in member mode and cannot adopt provider-body access. Separate root-context rows can preserve different access outcomes.
- **Private expression references:** Checked body references may target private or lexical declarations outside public inventories. The draft avoids incorrectly imposing public lookup reachability on them.
- **Missing lookup rows:** Domains derive from explicit namespace inputs, while exposed contexts include field/type/resource-row transitions. Removing a required row cannot be disguised as an ordinary miss.
- **Lexical fallback:** Initial lookup includes captured enclosing scopes; later member lookup does not restart fallback, including re-entry into the primary view.
- **Recursive fields and callables:** Reserved identities and identity-set walks avoid recursive materialization. Field steps consume path components; alias-only forwarding cycles are malformed.
- **Owner and membership cycles:** Declaration-owner chains, owned creation ancestry and owned-base inheritance are acyclic. Shared/supplied references use separate edges and terminating walks.
- **Compiler trust boundary:** Structural validation expressly does not authenticate compiler visibility or winner decisions. A coherent forged semantic outcome is outside the claimed proof boundary; I did not treat that explicit limitation as a security certificate failure.
- **Version isolation:** The pinned v1 profile rejects version 2. The proposed new reader retains v1 rules and canonical identities rather than inventing ownership.
- **Downgrade:** The design requires representability and rejects loss of sharing, contextual membership or selected-view identity.
- **Identity stability:** Revised semantic keys exclude coordinates and observational metadata. The required blank-line and unrelated-declaration cases address the prior identity-policy issue.
- **Scope:** No upstream, parser or dependency change is made a prerequisite.

## 3. Risks and next action

This verdict assesses the committed design only. It does not accept in-flight implementation, certify compiler-authored outcomes, or establish phase-three completion.

The next action is a bounded document correction defining and validating exact component inventory closure, followed by same-axis verification of P2-3. Schema and generated implementation remain behind the design gate.
