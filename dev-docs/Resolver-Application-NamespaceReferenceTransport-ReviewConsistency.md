# Namespace/reference transport amendment — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT DOCUMENT ONLY, `dev-docs/Resolver-Application-NamespaceReferenceTransport-DRAFT.md`, lines 1–402, at GARNS `2722d7a31732dfed09e8e9ad5d7ce5c70cc11bce`; pending combined amendment dated 2026-11-03.  
**Baseline:** Workspace root `0c1b8c9fd61a82c37024276261db96693a9ca361`; GARNS `2722d7a31732dfed09e8e9ad5d7ce5c70cc11bce`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was read through pinned Git objects. All three HEADs matched at review start and end.  
**Date:** 2026-11-03  
**Axis:** Consistency, including public API surface, exact supersessions, prior proof preservation, requirement provenance and review-loop classification. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 process/authorization finding blocks acceptance. **STOP for the operator’s redesign-or-accept decision:** the combined object includes further architectural remediation of the component protocol after its two remediation rounds. A new filename does not reset that cap. No additional technical blocking defect was established in the proposed combined contract.

---

## 0. Evidence base

Read or inspected:

- Complete canonical prompt `/tmp/garns-component-design-consistency-namespace.txt`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md` and `references/review-prompt-template.md`, including Surface duties, replacement-review closure requirements and the two-remediation cap.
- Pinned workspace `AGENTS.md`, `AGENTS_GWZ.md` and GARNS `AGENTS.md`.
- Before the proposal, public `garns/resolved_graph/api.py` and the source adapter in `garns/resolved_graph/adapter.py`. Subsequently reread expression getters, visitor dispatch, field/resource lookup and inventory behavior.
- Complete combined namespace/reference DRAFT, lines 1–402, with targeted rereads of:
  - contextual references and reverse-index validation, lines 73–137;
  - Surface partition, continuation, identity and supersessions, lines 153–242;
  - expression observations, lines 244–288;
  - named-base domains and provider-context ambiguity, lines 291–342;
  - pending member universes and known-negative Surface outcomes, lines 344–402.
- Complete accepted `Resolver-Application-ComponentTransport-DRAFT.md`, lines 1–144.
- Both original ComponentTransport axis reports, `RemPlan-1.md`, `RemPlan-2.md`, replacement `ReviewConsistency-1.md`, `ReviewSafety-1.md`, `ReviewConsistency-2.md`, `ReviewSafety-2.md`, and `ReviewVerdict.md`.
- Complete LiteralTransport DRAFT and both reviews and verdict.
- Complete `Resolver-Application-Phase3.md`, `Resolver-Application-WorldPublication-ReviewVerdict.md`, and `Resolver-Application-ParallelWork.md`.
- Complete existing authored schema, `native/resolver/src/resolved_graph/resolved_graph.taut.py`.
- `ResolvedGraphText-DRAFT.md:155–222,248–322,475–506`, covering identity, API mapping, expressions and immutable import.
- Pinned `garns/frontend/model.py:110–129`, establishing `surface` and `role_owner` as reference-identity inputs.
- Pinned `garns/frontend/resolver.py:503–564,690–752`, establishing Surface construction, contextual relation/resource field selection, named-base lookup and inherited traversal.
- The reviewed commit’s stat and history for the new document.

Two claimed native evidence paths are absent from the pinned commit:

- `native/resolver/tests/scheduler_composition.rs`;
- `native/resolver/src/templates/retained_selection/source_composition/lookup.rs`.

`git show` rejected both paths. Consequently, the native passing-test claims at DRAFT lines 297–319 were treated as recorded investigation claims about excluded work, not independently inspectable settled-source proof. Pinned Python source independently supports the central named-base-domain correction. Executable verification of the equal-actual/distinct-provider case remains an implementation gate.

No builds, tests, source probes, writes, Git mutations, dependency operations or additional agents were used. Mutable implementation and current parallel review reports were not inspected.

## Problem, requirement provenance, and scope

The operator requires the entire resolved graph to preserve identity, sharing and cycles through portable JSON backed by a GARNS-owned Taut definition and generated Rust/Python. Phase three also requires Python check/analyze/graph consumers to use the Rust scheduler while preserving existing consumer behavior.

The recorded problems are relevant to that outcome:

- `Ref.identity()` includes both Surface status and contextual role-owner identity.
- `Resource.fields()` and relation/resource namespace lookup can legitimately expose different field-reference identities.
- The existing adapter retains raw expression children and distinguishes literal payload availability, semantic result observations and visitor classes.
- Named inherited bases provide both qualified aliases and inherited unqualified names.
- A terminal generic namespace can be inspectable while its unresolved inherited remainder prevents deciding arbitrary subsequent names.

The localized GARNS representation is justified in principle. Canonicalizing contextual fields would lose identity; treating Source/View as Resource would change the public class; cloning Surface members would change ownership and identity; finite unavailable rows cannot represent an arbitrary unresolved member-name remainder.

The existing schema demonstrates the necessary messages, enums, nullable references and sequences. No upstream Taut, runtime, parser/grammar or dependency change is established as necessary. The separately user-approved `serde_json/arbitrary_precision` exception is not a prerequisite imposed by this design.

The editable review object is this document only. Potential later GARNS schema/generated/publication/import/binding changes remain behind design acceptance. Upstream dependencies, parser/grammar behavior and external application artifacts remain reference-only.

The scope problem is procedural rather than a lack of substantive phase-three authority. Broad authorization to complete phase three does not itself supply the specific redesign-or-accept decision required after the component review cap. `ParallelWork.md` records continued implementation authority and the separately explicit JSON-feature approval; it records no operator disposition of the component cap. P2-1 identifies that missing decision.

## 1. Findings

### [P2-1] The combined amendment continues architectural remediation of the capped component object without the required operator disposition

**Location:** NamespaceReferenceTransport DRAFT lines 3, 155, 223–240, 344–378 and 402; accepted ComponentTransport DRAFT lines 7–9, 33–36, 44 and 76–84; ComponentTransport `RemPlan-2.md`, final paragraph; review-loop skill Step 5.5–5.6.

**Violated invariant:** An object gets at most two remediation rounds. Further architectural root causes on that same object require stopping for an operator redesign-or-accept decision. Reviewer classification controls; neither an implementer declaration nor a new filename resets the cap.

**Reproduction and classification:**

1. The original component object already covered selected namespace facades, immutable `World.find`, terminal generic definitions, lookup outcomes, immediate-domain completeness and exposed-context closure.
2. Its first remediation materially changed the shared interface to repair continuation, outcome/completeness and identity defects. Replacement reviewers reviewed that architectural revision.
3. Its second remediation repaired exact inventory completeness. Both final reviewers classified that correction as bounded, and `RemPlan-2.md` explicitly states that a further new architectural root triggers the stop.
4. The new combined DRAFT identifies an architectural insufficiency in that same contract: the original finite-complete-domain assumption cannot preserve terminal generic inspection plus arbitrary unresolved next-name queries.
5. The proposed correction adds required `ComponentViewRecord.member_lookup_status`, changes the unknown-name execution contract, adds propagation and import rules, and changes Surface partition behavior. Lines 346, 378 and 402 explicitly identify the original component assumptions being corrected.
6. Surface projection also changes the shared component interface through a new role, borrowed partition inputs and facade/ownership exceptions. These are substantive namespace architecture changes, not merely new relation payload coverage or a bounded inventory check.
7. The supplied authority permits phase-three completion and parallel work, but contains no operator redesign-or-accept disposition for this exhausted component object.

This is therefore **further architectural remediation of the same component object**, incorporated into a combined amendment. Newly observed counterexamples establish that correction is necessary; they do not establish a new review budget.

The Source/View relation payload is a legitimate additional coverage slice, and expression-observation corrections amend the separately accepted literal object, which used no remediation rounds. Those classifications do not isolate the combined object from its component-protocol changes.

**Impact:** Accepting the document as a fresh amendment would bypass the mandatory stop precisely when evidence demonstrates that the previously accepted component architecture needs further changes. It would authorize implementation against an unratified continuation of the capped design.

**Required correction:** Stop this combined acceptance lane and present the operator with the architectural counterexamples and proposed consolidated redesign. Obtain and record the operator’s redesign-or-accept disposition, including the resulting review object and treatment of prior proofs. Do not create another nominal amendment or remediation filename to self-reset the cap.

**Closure check:** A subsequent review must trace the recorded operator decision to this component architecture, retain the actual two-remediation history, and independently retrace the original continuation, failure/completeness, identity and inventory counterexamples against the authorized consolidated object. Generic authorization to continue phase three is insufficient closure.

**Process classification:** New architectural root in the same capped component object; **STOP/NO-GO for redesign-or-accept**. This report does not authorize a third architectural patch.

## 2. Invariant analysis

### Prior proof closures

The original counterexamples were independently retraced at the design level:

| Prior proof | Combined-contract result |
| --- | --- |
| Different bound base views sharing one canonical creation need different terminal facades and continuations | Preserved. Existing explicit continuations remain mandatory. Named-base correction adds inherited names without merging qualified base contexts. |
| Inaccessible/ambiguous prefixes must stop; required rows cannot disappear into ordinary misses | Preserved for known domains. Pending fallback is explicitly subordinate to known authoritative rows. |
| Source-position changes must not change semantic identity | Preserved. Contextual keys use referent/role-owner identity; projection keys use the underlying semantic view. Coordinates remain observational metadata. |
| Inventory deletion while retaining membership must fail | Preserved. Projection borrowing and contextual facades add no inventory traversal. Canonical component/data inventory equality remains mandatory. |
| Shared providers retain their ownership and identities in multiple worlds | Preserved. Borrowed projection members and contextual role-owner references do not reassign physical owners. |

These are document-level conclusions, not executable implementation acceptance.

### Public surface and combined API

The proposal introduces no CLI family, flags or lifecycle commands. A CLI help walkthrough is therefore inapplicable.

The API-shape attacks did not establish an additional defect:

- Source/View remain generic `Declaration` wrappers with their existing kind. Private relation transport does not accidentally grant Resource properties.
- Governed Target remains Resource. `Resource.fields()` stays canonical while `World.find(Target.field)` returns the contextual Field.
- The contextual facade delegates observable metadata to the exact canonical referent, including cross-owner instance/binding context. The role owner does not replace the field’s environment.
- Direct contextual selection does not become a sticky annotation on nested fields.
- Alias selection preserves the contextual target rather than normalizing it away.
- Terminal generic lookup remains successful where supported. Known private names remain negative outcomes; unknown pending-tail names raise the explicitly specified unsupported query capability.
- The pending enum is required, has a closed vocabulary and rejects missing/invalid values. Complete empty namespaces retain ordinary missing-member behavior.
- Explicit unavailable rows retain their existing pending/unsupported distinction; the new unknown-universe fallback does not silently change those rows.

### Contextual domain and corruption checks

The reverse-index construction covers all paired declarations, including unused records. It requires exactly one facade per eligible owner/canonical-field pair and rejects extras, duplicates and omissions.

Deleting a Target contextual facade and its lookup row together still fails against retained canonical `ResourceDetails.fields`. Source/View additionally require ordered equality with their forwarded contextual sequence. Canonical fields stay in physical ownership lists; contextual facades cannot satisfy those lists.

Referent chains, contextual physical ownership, copied routines, wrong-row fields and altered delegated metadata are expressly rejected. Permitted field/query cycles remain references with terminating walks.

### Surface projection

The combined rules distinguish projection identity from borrowed member identity and source-candidate names from dereferenced targets.

I retraced public aliases to nonpublic formals, distinct aliases sharing one target, empty modules, only-private namespaces, generic definitions and repeated Surface. The shape preserves canonical borrowed identities, has no lexical fallback, and makes Surface idempotent.

The later pending/known-negative sections explicitly supersede the earlier blanket empty-partition/no-row language. Under the final combined contract:

- every known canonical name remains represented;
- nonempty public subsets require authoritative rows;
- known excluded names with captured inaccessible outcomes require negative rows and canonical excluded evidence;
- ordinary excluded absence remains E_MEMBER;
- unknown pending names use the defined fallback.

Joint removal of an entire known partition entry and its row fails canonical-name equality. Joint alteration of checked eligibility/outcome facts remains semantic-result forgery within the stated compiler-fact trust boundary. The document does not claim source authentication.

### Named bases and ambiguity

The amendment expressly replaces the accepted named-base exclusion rather than leaving competing rules implicit.

All inherited base edges contribute member domains, while named edges additionally provide aliases. The one-canonical-formal ambiguity exception requires actual formal descriptors and distinct derived provider/definition/full-binding contexts. Equal final actuals do not collapse distinct providers; repeated routes to one provider do not manufacture ambiguity.

The rule remains structural: import checks represented context evidence without selecting a semantic winner. The cited native regression evidence is unavailable in this tuple, so its executable result was not accepted by this review.

### Expression observations and literal compatibility

The amendment explicitly changes the accepted literal draft’s unconditional result-type requirements. Literal payload presence and semantic observation are independently represented.

The cold adapter supports the distinction: `_Literal.value` reads syntax directly, while `_Expression.result_type` depends on captured observations. Structural prefixes can retain declaration results without changing visitor class.

The proposal preserves:

- literal class and exact raw value when `result_type=None`;
- intrinsic checks when a literal result reference is present;
- real Callable/Declaration wrappers for structural result references;
- distinct parent-frame and concept-application observations;
- raw ordered traversal without executing skipped semantic work;
- existing decimal tuple, null-payload and constant-category boundaries.

No fake Type facet, evaluator expansion or new public expression subclass follows from the proposed transport correction.

### Versioning and scope

The combined document consistently requires one unreleased v2 allocation. V1 exact-field behavior and fixtures remain unchanged; old readers reject v2, and lossy downgrade is forbidden.

No dependency or grammar change is made a prerequisite. Source implementation, generated artifacts and production cutover remain unaccepted.

## 3. Risks and next action

The contract is detailed enough to support focused implementation tests, but this review provides no executable evidence for scheduler observation capture, generated validation, importer behavior or cross-language round trips. The unavailable pinned native test paths further limit the claimed native proof base.

The single next action is to obtain and record the operator’s **redesign-or-accept decision for the capped component architecture**, using this exact consolidated proposal and its retained prior proof obligations. Implementation acceptance and production activation remain separate gates.
