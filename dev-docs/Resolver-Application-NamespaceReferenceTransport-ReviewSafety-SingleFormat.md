# Consolidated graph transport single-format amendment — SAFETY-AXIS REVIEW

**Review object:** DRAFT DOCUMENT ONLY: `dev-docs/Resolver-Application-NamespaceReferenceTransport-DRAFT.md` and `dev-docs/Resolver-Application-NamespaceReferenceTransport-OperatorDecision.md` at GARNS `e6415e8fc540c9c89b5e7652bab558d186023d0b`; design and review only, dated 2026-11-03.  
**Baseline:** Workspace root `4aa776bf8db15140e4a9045f9a79a19af6a95d92`; GARNS `e6415e8fc540c9c89b5e7652bab558d186023d0b`. Released `taut-proto==0.11.1` is the pinned development compiler/runtime. Detached upstream Taut source is reference-only and has no current workspace tuple. Repository evidence was read through pinned `git show` objects.  
**Date:** 2026-11-03  
**Axis:** Safety: degraded and unsupported-version paths, contextual access, ownership, identity, migration safeguards, prerequisite necessity and authorized scope. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open findings. Prior Safety P3-1 is closed at the specification level. This verdict accepts the amended design only, not implementation, generated artifacts, production cutover or phase-three completion.

---

## 0. Evidence base

Read or inspected:

- Complete canonical prompt `/tmp/garns-component-design-safety-singleformat.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Pinned root `AGENTS.md`, `AGENTS_GWZ.md` and GARNS `AGENTS.md`.
- Consolidated DRAFT, with targeted rereads of:
  - scope and proposed schema additions, lines 3–82;
  - contextual ownership and selectable domains, lines 84–110;
  - root-keyed lookup, absence and pending precedence, lines 113–143;
  - Surface projection, lines 145–170;
  - expression observations and semantic references, lines 172–223;
  - retained native facts and owner-aware serialization, lines 225–259;
  - complete coverage ledger, lines 261–285;
  - integrity, single-format policy, supersession and acceptance, lines 288–322.
- Complete OperatorDecision and NamespaceReferenceTransport ReviewVerdict.
- The changed DRAFT range against its preceding commit.
- Both filed prior replacement reports, `ReviewConsistency-Replacement.md` and `ReviewSafety-Replacement.md`, as historical inputs.
- Earlier NamespaceReferenceTransport Safety report and the Consistency report’s process-counterexample sections.
- ComponentTransport DRAFT, RemPlan-1/-2, ReviewSafety-1/-2, ReviewConsistency-1/-2 and ReviewVerdict.
- LiteralTransport DRAFT and ReviewVerdict.
- Phase3 and WorldPublication ReviewVerdict.
- Pinned schema records and supported DSL mechanisms, especially `RootOutcome`, `WorldDetails`, `ResourceDetails`, `FieldDetails` and `DeclarationRecord`.
- Original P3 baseline: `FieldDetails` at prior reviewed GARNS `5f4640ec4c42b266c80208f1f993521163e6b7e8`, as well as the current pinned schema.
- Public API declarations for graph roots, declaration identity/arguments/bindings, fields, resources, worlds and Concept applications.
- Source adapter declaration metadata, resource fields and world inventory/lookup routes.
- Committed document-tree listing confirming historical filenames.

No builds, tests, source probes, writes, Git mutations or subagents were used. Uncommitted implementation was excluded. Recorded probes and WIP results were treated as investigation evidence and future implementation obligations, not independently executed tests. The current peer report was not accessed.

The exact root/GARNS HEAD tuple matched at both review start and review end.

## Problem, requirement provenance, and scope

The operator requires portable transport of the entire resolved graph, preserving identity, sharing, cycles and existing consumer observations through a GARNS-owned Taut definition and generated Rust/Python. Phase three additionally requires Python check/analyze/graph consumers to obtain semantics from the Rust scheduler without production Python semantic fallback.

The underlying representation problems remain concrete: borrowed providers need unchanged ownership; selected base bodies need distinct continuations; contextual fields need role-owner identity; Surface borrows canonical members; generic inspection can have an unresolved unknown-name remainder; nested equal applications can expose different origins; and semantic owner information lost before publication cannot be reconstructed from a final schema type.

Localized alternatives do not preserve those observations. Copying declarations loses sharing, alias/attachment reuse changes existing meanings, guessed finite names cannot encode an arbitrary pending remainder, and an outer argument pack cannot carry the documented nested `Box[1]` origins. The existing schema supplies messages, enums, nullable references, sequences and tagged payloads sufficient for the proposed shapes. No upstream compiler/runtime, grammar or infrastructure change is established as necessary.

This amendment’s compatibility change has direct operator provenance. OperatorDecision lines 19–23 record rejection of second compatibility paths. DRAFT lines 296–300 implement that decision through one current format, unsupported-version rejection and migration of all 22 existing snapshots. Retaining a second reader or migration adapter would contradict that requirement.

The original process STOP is separately addressed by the renewed explicit redesign directive at OperatorDecision lines 5–15. The accidental click is withdrawn. Original remediation history remains recorded, and the current compatibility amendment does not create an automatic cap reset.

The review deliverable is this report. Prospective implementation remains GARNS-owned schema/generated transport, necessary same-session semantic facts, publication/import validation, immutable views and existing Python graph bindings. Taut/compiler/runtime and parser/grammar behavior remain reference-only. No new language, query-execution or workflow feature is authorized.

## Prior-finding closure table

These are independent specification-level retraces. No executable implementation regression is accepted.

| Prior finding or proof | Original counterexample retraced | Disposition |
| --- | --- | --- |
| Namespace Safety P2-1: continued architecture beyond the exhausted component cap without operator disposition | Replayed the two component remediations, pending-universe architectural discovery and namespace STOP. OperatorDecision explicitly preserves that history, withdraws the accidental click and records the subsequent instruction to adjust the redesign and re-review. | **Remains closed at design/process level.** |
| Component Safety P2-1: missing continuation view | Two differently bound named bases share one canonical creation but require distinct terminal facades and continuation namespaces. Explicit continuations remain mandatory; semantic-reference occurrences normalize to the canonical destination without changing root access. | **Remains closed.** Missing or swapped continuations remain malformed. |
| Component Safety P2-2: undefined failures and omitted rows | Delete a required known `Row` row while retaining structural inputs; continue through an inaccessible or ambiguous prefix. DRAFT lines 119–143 require exact known rows, defined outcomes and stopping behavior. | **Remains closed.** Pending fallback cannot conceal omissions or denied prefixes. |
| Component Consistency P2-3: coordinate-dependent identity | Insert blank lines/comments and unrelated declarations. Inherited semantic keys and DRAFT lines 106, 170, 221 and 294 exclude coordinates and global traversal order. | **Remains closed at specification level.** Origins update independently. |
| Component Safety P2-3: incomplete inventory validation | Retain members, ownership and lookup evidence while shortening or emptying `World.declarations`. Component DRAFT lines 92–104 and 120 still require independently derived exact ordered equality. | **Remains closed.** Contextual, projection and occurrence helpers cannot satisfy or inflate canonical membership. |
| Shared-provider ownership | Two worlds borrow one provider; a diamond repeats its routes; distinct providers have identical names and bindings. Canonical owners remain fixed, inventories deduplicate within each world, and provider/context identities remain distinct where required. | **Preserved.** |
| Literal safeguards | Remove payloads, confuse null with absence, substitute an invalid observed intrinsic, or change a structural prefix’s visitor class. DRAFT lines 174–180 preserve category/payload checks while permitting actual absent result observations. | **Preserved under explicit supersession.** |
| Replacement Safety P3-1: proposed routine fields described as existing committed schema | Inspected original pinned `FieldDetails`, which contains only `declared_type`, then compared the revised delta table, explanatory paragraph and coverage ledger. DRAFT lines 64 and 72 now call both nullable routine-sequence links proposed additions; line 282 classifies them as N. | **Closed.** Empty/delegation behavior and parameter-cardinality rules remain specified. The obsolete v1-specific part of the original closure test is superseded by the explicit single-format directive. |

## Changed-range analysis and classification

The substantive changed range has two parts.

First, DRAFT lines 296–300 and 308 replace retained-v1 readers, writers, profiles, downgrade paths, legacy production and parallel goldens with one current coordinated v2. The supersession expressly reaches inherited ComponentTransport, LiteralTransport, graph-text/schema and prior-review obligations. Historical documents retain their original testimony; they no longer impose a competing compatibility implementation.

Second, the schema-delta table, explanatory paragraph and coverage ledger correct P3-1’s baseline classification. Both routine links are prospective nullable expression-sequence additions, rather than claims about already committed fields.

The single-format change is an **operator-directed compatibility-contract amendment** requiring this fresh replacement pair. It is not a newly discovered architectural root cause. P3-1’s correction is textual baseline precision using the already described shapes. This review establishes no additional architectural root cause and supplies no future cap reset.

## 2. Invariant analysis

**Unsupported versions fail before linking.** A version-1 envelope, unknown version or inconsistent relabeling cannot select a legacy reader or trigger field-presence guessing. DRAFT line 296 requires every unsupported version to fail clearly before records are linked. Minimal synthetic negative envelopes test rejection without maintaining a second implementation.

**Root/library/scalar support survives format retirement.** The same clause preserves existing entry APIs and semantic outcomes and expressly forbids invented created worlds. Existing `RootOutcome` and declaration/value routes provide representation mechanisms independent of world creation. Removing v1 support therefore does not imply removing these supported roots.

**Snapshot migration cannot silently redefine semantics.** All 22 existing snapshots must be regenerated from actual current-format production output. Source programs, root outcomes, sharing/identity assertions and stable ordering remain acceptance constraints; changed expected semantic results require separate contract evidence. Explicit rewrites followed by frozen comparisons prevent blanket golden replacement from becoming the whole parity argument.

**No hidden compatibility half remains normative.** The supersession names readers, profiles, writers, downgrade, the legacy producer and preserved-v1 goldens. Current generated Rust/Python JSON/CBOR roundtrips remain required. Historical raw-buffer interoperability does not become a prerequisite or authorize an adapter stack.

**Root access remains fixed.** Two worlds sharing one provider retain root-keyed lookup outcomes. Continuing through a provider, occurrence declaration or canonical field type does not acquire that provider’s private checking context. Initial lexical lookup remains distinct from member lookup.

**Known absence remains separate from pending.** Known rows take precedence over fallback. Removing a private or absent row while retaining its domain evidence is malformed. Complete unknown names miss normally; pending unknown names produce the specified unsupported-query error.

**Contextual fields retain real ownership.** Cross-owner generic fields delegate metadata to their actual canonical field environment while retaining the selected relation/resource as role owner. The rowless resource key has canonical resource-owned membership even when `Resource.fields()` is empty. Deleting its facade and lookup together still violates the reverse domain while canonical evidence survives.

**Occurrence records preserve observations without creating owners.** Nested Concept, Box and constant arguments can retain distinct origins while sharing semantic identity. Same-kind/view canonical targets, complete binding-key equality, typed actual equality and normalized semantic links constrain the relationship. Chains, self-links and cycles reject; occurrences enter no physical membership or world inventory.

**Surface and ambiguity remain bounded.** Eligibility uses raw sources before dereference. A public alias does not publicize an excluded direct name. Distinct equal-actual providers remain distinguishable through explicit provider/definition/full-binding context; repeated same-provider diamond routes do not manufacture ambiguity.

**Producer gaps remain implementation blockers.** Owner-aware member facts must exist before serialization, including forwarding and identity-carrier paths. Missing provenance or query facts cannot be repaired by guessed JSON or generic success wrappers. The coverage ledger preserves genuine old limitations without treating supported behavior as optional.

**Import’s trust boundary remains explicit.** Structural validation covers unused records and retained relationships. It does not claim to authenticate compiler correctness or detect coherent deletion of every source fact, and it does not resume semantic resolution.

## 3. Risks and next action

The principal remaining risks are implementation evidence: recursive provenance capture, owner retention, complete query/type facts, normalized validation, actual migration of the 22 snapshots and early unsupported-version rejection. None is accepted as implemented here.

The next action is the lane owner’s same-revision verdict merge. If both axes report GO, proceed with the already authorized GARNS implementation and its parity, corruption, current-format roundtrip and source-review gates. Production cutover and phase-three completion remain separate acceptance outcomes.
