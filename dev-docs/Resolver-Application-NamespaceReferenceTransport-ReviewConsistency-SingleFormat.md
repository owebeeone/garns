# Consolidated graph transport single-format amendment — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT DOCUMENT ONLY, `dev-docs/Resolver-Application-NamespaceReferenceTransport-DRAFT.md:1–322` and `dev-docs/Resolver-Application-NamespaceReferenceTransport-OperatorDecision.md:1–25` at GARNS `e6415e8fc540c9c89b5e7652bab558d186023d0b`; design and review only, dated 2026-11-03.  
**Baseline:** Workspace root `4aa776bf8db15140e4a9045f9a79a19af6a95d92`; GARNS `e6415e8fc540c9c89b5e7652bab558d186023d0b`. Released `taut-proto==0.11.1` is the pinned development compiler. Detached upstream Taut source is reference-only and has no current workspace tuple. Reviewed repository evidence was read through pinned `git show` objects. Root and GARNS HEADs matched at review start and end.  
**Date:** 2026-11-03  
**Axis:** Consistency, including cold public API inspection, controlling contracts, complete supersession, single-format behavior, prior-finding closure and requirement provenance. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open findings. The operator-directed single-format amendment is coherent with the inherited semantic contract. This verdict accepts documentation design only.

---

## 0. Evidence base

Read or inspected:

- Complete canonical prompt `/tmp/garns-component-design-consistency-singleformat.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Pinned root `AGENTS.md`, `AGENTS_GWZ.md` and GARNS `AGENTS.md`.
- Before the proposal, the public `garns/resolved_graph/api.py`, source adapter and authored `native/resolver/src/resolved_graph/resolved_graph.taut.py`. Targeted adapter rereads covered Resource behavior at lines 179–205 and inventory/lookup at lines 208–241.
- Complete current NamespaceReferenceTransport DRAFT and OperatorDecision, with targeted numbered rereads of:
  - proposed deltas, ownership and contextual domains;
  - lookup outcomes and pending precedence, lines 113–143;
  - Surface, expressions and occurrence declarations, lines 145–223;
  - retained native facts and owner-aware serialization, lines 225–259;
  - complete API ledger, lines 261–286;
  - import, single-format policy, supersession and acceptance gates, lines 288–322.
- Current commit stat and DRAFT diff. The commit changes five documentation files; it changes no schema or generated implementation.
- Both filed **prior** replacement reports, `ReviewConsistency-Replacement.md` and `ReviewSafety-Replacement.md`, and the current ReviewVerdict ledger.
- Earlier Namespace `ReviewConsistency.md` and `ReviewSafety.md`, including the original process STOP.
- ComponentTransport DRAFT, RemPlan-1/-2, ReviewVerdict and prior Consistency/Safety review evidence. Independently reread original continuation, public-failure, coordinate-identity and inventory-deletion counterexamples.
- LiteralTransport DRAFT and ReviewVerdict, particularly exact payloads, constant admission, result-type requirements and versioning.
- Phase3 and WorldPublication ReviewVerdict.
- `ResolvedGraphText-DRAFT.md:155–222,475–506`, schema-design version/root provisions and `ResolvedGraph-GoldenMigration.md`.
- `garns/frontend/model.py:101–129` and `garns/frontend/resolver.py:503–566,690–753`.
- GeneratedCBOR-FINDING, treating its WIP codec observations as historical investigation rather than committed implementation acceptance.
- Committed document-directory listing to verify report filenames.
- Committed snapshot directories: 20 template JSON snapshots plus `shared_type.resolved.garns.json` and `application.resolved.garns.json`.
- Pinned authored `FieldDetails:152–155`, which contains only `declared_type`.

No builds, tests, source probes, writes, Git mutations, dependency changes or subagents were used. Mutable implementation and the current peer report were not inspected. Recorded tests and probes were not claimed as independently executed evidence.

## Problem, requirement provenance, and scope

The requested outcome is portable transport of the entire resolved graph through GARNS-owned Taut records and generated Rust/Python, preserving identity, sharing, cycles and existing consumer observations. Phase three additionally requires Python check/analyze/graph consumers to obtain semantics from the Rust scheduler without production Python semantic fallback.

The consolidated graph design addresses concrete representation losses: contextual field ownership, borrowed Surface namespaces, unresolved generic namespace tails, literal observations independent of result-type observations, and equal semantic applications with different nested argument origins. The pinned API, adapter and reference identity/member routes support those distinctions.

This revision addresses a narrower requirement: the operator explicitly rejected second compatibility paths. OperatorDecision records that instruction and replaces the former retained-v1 policy with one current format, unsupported-version rejection and migration of the existing snapshots. This is direct operator authority; it does not derive from the prior GO verdicts.

The authorized review deliverable is this report. Prospective implementation remains GARNS-owned schema/generated transport, necessary same-session native fact retention, publication/import validation, immutable views and existing Python bindings. Upstream Taut/compiler/runtime, parser/grammar behavior and dependencies remain reference-only. This review changes nothing.

Existing messages, enums, nullable references, lists and explicit NodeRefs provide concrete shape feasibility. No new upstream feature or infrastructure prerequisite is introduced. Keeping dual readers or building a migration adapter would contradict the latest operator requirement; neither is necessary to preserve current semantic behavior through newly generated current-format artifacts.

The remedy preserves semantic evidence while retiring old bytes. It explicitly protects root outcomes, sharing/identity assertions, ordering, known failures and source programs during snapshot migration. No unauthorized expansion or unsupported blocking prerequisite was established.

## Prior-finding closure table

These are independent specification-level retraces. They do not constitute executable source acceptance.

| Prior finding or proof | Independent retrace against this revision | Disposition |
| --- | --- | --- |
| Namespace Consistency P2-1: continued architectural remediation after the component cap without operator disposition | Replayed the original component interface remediation, inventory remediation and subsequent pending-universe architectural correction. OperatorDecision explicitly retains that history, withdraws the accidental click and records the renewed instruction to adjust the redesign and re-review. DRAFT lines 3 and 318 prohibit a filename reset. The single-format directive is separately recorded. | **Closed at design/process level.** Specific operator disposition remains present. |
| Component Consistency/Safety P2-1: missing continuation | Replayed differently bound named base views sharing one canonical creation. Component lines 33–48 and 86 retain distinct facades and exact continuations. Current DRAFT lines 123, 143 and 215 preserve continuation validation, fixed root access and canonical normalization of occurrence targets. | Remains closed. |
| Component Consistency/Safety P2-2: undefined failures and missing rows | Deleted a known Row row while retaining its namespace inputs; queried denied and ambiguous prefixes with remaining suffixes. Current lines 119–143 require exact known rows and defined outcomes. Pending fallback cannot hide an omission or override a known result. | Remains closed. |
| Component Consistency P2-3: coordinate-dependent identity | Inserted blank lines/comments and unrelated declarations conceptually. Component line 108 and current lines 106, 170, 221 and 294 exclude coordinates and global traversal order while retaining independently updated origins. | Remains closed. |
| Component Safety P2-3: incomplete inventory | Retained members, owners and lookups while deleting inventory entries. Component lines 92–104 still require exact ordered derivation. Current contextual, projection and occurrence exclusions do not weaken canonical inventory equality. | Original counterexample remains rejected. |
| Shared-provider ownership | Reached one provider through two worlds and repeated/diamond routes. Canonical ownership remains unchanged; per-world inventory sets retain the provider in both inventories and deduplicate repeated routes within each world. | Preserved. |
| Nested application identity and origin | Replayed two `C[Box[1]]` occurrences. Current lines 198–223 retain recursive occurrence references, canonical semantic equality, exact binding associations, ownership exclusion, chain rejection and coordinate-free occurrence IDs. | Prior design proof preserved; producer evidence remains an implementation gate. |
| Literal safeguards | Removed payloads, confused null with absence, substituted wrong observed intrinsic references and changed structural prefixes into NameExpression. Current lines 174–180 retain category, value and visitor checks under explicit optional-result supersession. | Preserved. |
| Prior replacement Safety P3-1: routine additions called committed baseline | Compared original pinned `FieldDetails:152–155` with current DRAFT lines 64, 72 and 282. Both nullable routine-sequence links are now explicitly proposed additions and classified N; the false existing-route claim is removed. Empty/delegation and parameter-cardinality rules remain specified. | Counterexample resolved at documentation level. Safety-axis closure remains independently assigned to that reviewer. |
| Prior v1 compatibility proofs | Replayed old-file read, legacy producer, downgrade and preserved-v1-golden obligations. Current lines 296–300 and 308 expressly supersede them while retaining their semantic invariants. | Intentionally superseded by operator instruction, not silently dropped. |

## Changed-range analysis

The changed range has two substantive purposes:

1. Replace retained-v1 compatibility with one supported current format.
2. Correct the classification of FieldDetails routine links against the committed baseline.

The compatibility change is a material public contract amendment, which justifies fresh replacement reviewers. It is directly operator-requested and does not constitute a newly discovered architectural root. The routine correction is bounded documentation repair: it accounts for an already described shape without adding another representation mechanism.

The supersession is complete enough to remove competing inherited obligations:

- ComponentTransport lines 54, 102 and 126–136 formerly retained v1 behavior, readers, fixtures and downgrade.
- LiteralTransport lines 74 and 87–89 formerly retained legacy producer/read or cross-reader obligations.
- Graph-text/schema provisions describe the historical v1 envelope and acceptance.
- Prior reports retain their original v1 conclusions as historical testimony.

Current DRAFT lines 296–300 explicitly replace those compatibility obligations across the named inherited documents, and line 308 repeats the controlling replacement in the supersession table. The current acceptance list at line 320 requires migrated current-format goldens and unsupported-version rejection. It no longer demands fixed v1 goldens.

No additional architectural root cause was established. The original remediation history remains intact; this review provides no implicit future reset.

## 2. Invariant analysis

**One current format has a complete read/write boundary.** Public JSON read/write and generated Rust/Python records support the same coordinated current format. V1 readers/profiles/writers, legacy producers and downgrade paths are removed. Every other version rejects before linking, without field-based guessing or relabeling. Minimal negative envelopes test rejection without preserving a second fixture corpus.

**Root support does not depend on invented worlds.** Current line 296 explicitly preserves root/library/scalar and selected-world entry semantics using the same representation. The authored RootOutcome/GraphDocument route already separates root outcomes from world declarations. The amendment therefore does not force scalar or library callers through fabricated created worlds.

**Snapshot migration preserves the evidence that matters.** The committed directories contain the stated 22 snapshots. Current line 298 requires actual production output, unchanged source programs and preserved root outcomes, sharing/identity assertions and stable ordering. Explicit rewrites followed by frozen comparisons prevent automatic regeneration from becoming semantic approval. Changed semantic expectations require separate contract evidence.

**Retiring compatibility does not relax malformed-input handling.** Current-format discriminator, category, ownership, lookup, domain and unused-record validation remain required. Unsupported-version rejection occurs before graph linking. Current Rust/Python JSON/CBOR roundtrips retain link and meaning obligations without claiming historical raw-buffer interoperability.

**Ownership and contextual fields remain coherent.** Canonical fields retain actual owners and environments; role owners independently identify selected relations/resources. Rowless resource keys derive from real owned-member evidence even when Resource.fields is empty. Contextual facades and occurrence references cannot satisfy physical ownership or inflate canonical inventories.

**Lookup remains finite and root-sensitive.** Initial lexical inputs and member continuations remain distinct. Known rows precede pending fallback. Named bases contribute inherited names and aliases; distinct equal-actual providers remain distinguishable, while repeated routes to one provider deduplicate. Finite supplied paths and guarded reference walks handle recursive types without semantic re-evaluation.

**Occurrence identity retains recursive observations.** Semantic-reference targets are canonical and same kind/view. Typed constant equality, full binding-key equality and normalized facet/reference comparisons prevent arbitrary observational records from claiming equal semantics. Occurrences own no bodies or inventory membership. The nested Box counterexample remains specified throughout the argument structure.

**Producer gaps remain acceptance obligations.** Owner-aware IdentityRole facts, recursive argument provenance and anonymous query rows are specified sufficiently to test their serialization paths. Missing facts cannot be repaired by serializer guessing, report extraction, generic wrappers or a second checker. Genuine old unsupported profiles remain distinguished from supported behavior that must be preserved.

## 3. Risks and next action

Implementation risks remain recursive provenance retention, owner preservation through forwarding, complete per-kind production and structural validation. Snapshot migration also needs semantic assertions independent of regenerated bytes. None of these is accepted as implemented here.

The next action is the lane owner’s same-revision verdict merge. If both axes report GO on this exact tuple, proceed with the already-authorized GARNS implementation and current-format migration gates. Source acceptance, production cutover and phase-three completion remain separate outcomes.
