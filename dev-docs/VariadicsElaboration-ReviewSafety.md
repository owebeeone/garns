# Variadic templates and schema elaboration — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/VariadicTemplates-DRAFT.md` and `dev-docs/Elaboration-DRAFT.md` at member revision `99ed3abde9ad54c8d87ecdb713153d933bad4677`. Combined exploratory design review, with separate document verdicts.  
**Baseline:** GARNS `D:/projects/limbo/garns-wz/garns` at `99ed3abde9ad54c8d87ecdb713153d933bad4677`; workspace `D:/projects/limbo/garns-wz` at `e2e490e64e1ebcf04da93e5d5422225a16f99608`. Controlling documents were read through immutable Git objects.  
**Date:** 30 October 2026.  
**Axis:** Safety: typed argument capture, failure classification, pending state, speculative publication, reference rebinding, identity and complete-schema consumption. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Variadic templates: GO** — no P0, P1, P2 or P3 findings established for the stated exploratory design scope.

**Elaboration: GO** — no P0, P1, P2 or P3 findings established for the stated exploratory design scope.

These verdicts accept coherent exploratory directions. They do not select the drafts’ unresolved policies, freeze syntax, establish implementation readiness or certify any proposed feature as implemented.

---

## 0. Evidence base

Read the complete generated `VariadicsElaboration-PromptSafety.md`, repository instructions and review-loop skill.

Verified the member/workspace tuple and these document blobs at review start and end:

| Document | Verified blob |
|---|---|
| `VariadicTemplates-DRAFT.md` | `490f6021b60f4ddbbb819cf1a99cba95745fd6df` |
| `Elaboration-DRAFT.md` | `6fca400ae566a67008b96d0650f7b2787408445e` |

Read at the exact member revision:

- `VariadicsElaboration-ReviewBrief.md`, complete.
- `VariadicTemplates-DRAFT.md`, complete: syntax and binding, lines 40–99; forwarding and specialization, 101–169; failure and identity rules, 171–198; acceptance examples and unresolved choices, 200–251.
- `Elaboration-DRAFT.md`, complete: computed identifiers, lines 49–75; dependency stages, 77–118; composition and metadata, 120–155; combined example, 157–197; identity, evidence and remaining decisions, 199–271.
- `TEMPLATES.md`, complete, including supported argument kinds, concept guards, failure barriers, graph identity and current entry-point limits.
- `LALR-CST-Contract.md` and `Concepts-GateC-Verdict.md`, complete.
- `ExpressionValues-DRAFT.md` sections on evaluation errors, list values, template arguments, specialization and the normative immediate-substitution boundary, including its seven closure cases.
- The supersession notice in `IdentifierAliases-DRAFT.md`.
- `RecordComposition-Probe.md`, `RecordComposition-RecursiveExample.md` and `tools/probes/record_composition.py`, complete.
- Reference implementation excerpts from `garns/frontend/template_core.py` and `garns/resolved_graph/adapter.py`, particularly shared arity/default scheduling and graph field enumeration.

Independently ran the permitted existing-feature probe:

```text
../.venv/Scripts/python.exe -B tools/probes/record_composition.py
```

It completed successfully through both installed Python and native engines. It reproduced:

- Trait-based member access validating while graph enumeration exposes only `active`.
- DDL mapping rejecting the trait version’s absent primary-key column.
- The explicit flat control exposing all four fields and producing both four-column table definitions.
- Distinct resource and field identities between the two creations.
- Positioned `E_MEMBER` diagnostics for a nonexistent predicate member.
- Repeated identical conformance being accepted.
- Conflicting trait contributions producing ambiguity.
- A local declaration winning over a trait declaration under present semantics.
- Unchanged authored syntax in every observed case.

This probe does not exercise proposed variadic, computed-name or composition syntax. No such implementation success is inferred.

No files were written, no builds or installations were performed, and no Git state was mutated. The final tracked diff was empty. Only the two generated review prompts were untracked. The tuple and both document blobs remained unchanged. No current peer report was accessed.

## Problem, requirement provenance, and scope

The operator requested an ordered, heterogeneous template-argument sequence rather than separate type-only and value-only pack mechanisms. Ordinary typed formals should check the positions consumed during unpacking. They separately requested a design for computed identifiers and structural record composition that produces concrete records before dependent functions are validated.

The combined-review instruction is explicit: assess the two documents as one coherent solution, retain variadics as a separately useful prerequisite for the proposed variable-length interface, and return separate GO/NO-GO verdicts.

The review brief correctly limits the necessity claim. Variadic parameters support this particular heterogeneous, variable-length API; fixed records, count-driven generation and existing database lowering are not made dependent on packs. The existing flat-record route demonstrably works, so the package does not misrepresent the current compiler as incapable of validating concrete records.

The runnable evidence identifies the localized deficiency relevant to composition: current trait lookup and graph enumeration do not expose the same effective field set, and existing precedence does not implement the proposed collision policy. That supports examining an effective-member service. It does not authorize a backend redesign or prove every future composition rule.

Authorized work remains documentation and synthetic evidence. Compiler source, native runtime, graph implementation, dependencies and database services are reference-only. No new infrastructure prerequisite is introduced. The alias-ID mechanism is expressly superseded rather than silently retained.

No unsupported blocking prerequisite or unauthorized scope expansion was established.

## 1. Findings

No P0, P1, P2 or P3 findings established within this exploratory review scope.

## 2. Variadic invariant analysis

**Heterogeneity does not erase argument kinds.** A captured sequence containing a type, string, integer, Boolean and module retains each element’s category, bindings and identity. Lines 77–89 distinguish heterogeneous capture from implicit conversion or component creation. Typed specialization formals perform admission at consumption. Forwarding alone does not need to inspect or homogenize the sequence.

**A valid heterogeneous input is not malformed merely because one pattern rejects it.** The `Pairs` discussion distinguishes a wrong-kind pattern match from an invalid explicit caller expression. Another candidate can accept a well-formed sequence. Conversely, malformed independent arguments cannot be hidden merely because the primary captures a pack.

**Dependent rejection cannot hide later independent errors.** Lines 179–184 preserve complete necessary-element validation and the existing causal boundary. The minimum cases explicitly require failures before and after an independent invalid element or default. This retains the accepted sibling-validation obligation rather than creating an early-return escape.

**Selected-body failure cannot retry another candidate.** The draft preserves the existing non-alias body barrier, including recursive applications in `Pairs`. A failure after entering a selected module body is not a reason to reinterpret its pack or choose another specialization.

**Empty, dependent and absent remain distinct.** Lines 87–95 prohibit treating unresolved sequences as empty or completed. Empty expansion contributes zero arguments without manufacturing scalar values or changing surrounding syntax. Pack defaults are not silently introduced.

**Ordering and multiplicity survive forwarding.** Repeated arguments remain present; a pack does not deduplicate entities or flatten list-valued elements into extra template arguments. Canonical applied identity retains pack length, ordered elements and formal binding structure.

**Pending representation and advanced expansion are honestly deferred.** Unknown-length representation, overlapping-pattern ordering, elementwise expansion, indexing and multiple expansion rules remain explicit decisions. The draft does not claim those are solved by borrowing C++ notation. These are readiness obligations, not contradictions in the limited exploratory direction.

## 3. Elaboration invariant analysis

**Computed names cannot inject syntax.** Lines 51–75 require one validated identifier per semantic name position. Strings containing dots or invalid characters cannot become paths. Name output is final, not recursively interpreted as another alias or source expression. Type-name lookup still checks that the resulting entity is an admitted type.

**The stages follow dependencies rather than an impossible global ordering.** Lines 81–91 retain stable binder identities and already-known lexical declarations while names are pending. They expressly avoid requiring every program name to finish before any lookup. Unresolvable dependency cycles remain diagnostics.

**No incomplete scope may be published as complete.** The effective-table stage checks all contributions before completion and forbids successful scope/reference/cache publication from rejected or pending construction. Final validation must discharge dependent obligations before the graph crosses the lowering boundary.

**Composition does not inherit accidental lookup precedence.** The proposed strict policy rejects independently competing names, including local members. It does not assume today’s local-over-trait lookup already supplies that behavior. The independent probe confirms the need for this distinction.

**Reference identity is not reconstructed from generated spelling.** Lines 143–148 and 201–209 require contributed-member identity mapping, lexical preservation for external references, owner context and per-use provenance. They explicitly warn against rebinding everything with matching text. Source-record versus destination/self behavior remains a required policy decision rather than an undocumented assumption.

**Storage and migration semantics do not spread accidentally.** Resource identity, uniqueness and storage policies remain at their declared owners. Migration annotations retain selectors and origins, with interpretation owned by the migrator. Metadata combinations must be specified; unsupported combinations cannot be silently dropped. The example does not claim to prove those transfers.

**Lookup and lowering must consume the same record.** One effective-member view is required across lookup, validation, graph access and lowering. The existing probe gives a concrete counterexample to accepting member lookup alone as composition success.

**Separate applications cannot share renamed mutable declarations.** The draft prohibits mutation of shared ASTs and original inventories. It requires binding-sensitive cache identity and distinct ownership for separately created instances. The probe verifies the existing flat target retains separate identities, without pretending to prove future composition caching.

## Integration assessment

The seam is coherent for the proposed minimal path:

1. Variadics preserve a sequence of argument bindings.
2. An elaboration specialization consumes a bound module specification and forwards the remainder.
3. The selected specification supplies a name and type to the application-specific construction.
4. Recursive composition produces a complete effective record.
5. Function validation and backend consumption use that record.

The elaboration example needs direct head/remainder deduction and forwarding. It does not depend on optional elementwise pack expansion, pack indexing, folds or runtime list conversion. Its reverse field order is stated explicitly rather than falsely attributed to argument capture order.

Variadic acceptance remains independent of record assembly. An elaboration implementation would require the relevant variadic contract first, but a future elaboration defect would not automatically invalidate sound standalone pack semantics. Neither draft introduces a dependency cycle in which implementing variadic capture itself requires record composition.

The drafts also preserve failure ownership across the seam: an independently invalid explicit specification is not concealed in a pack; a pattern mismatch may reject a candidate under existing rules; a selected non-alias body’s construction error remains hard. Failed construction cannot publish a partial graph for lowering.

No integration finding was established.

## 4. Risks and next action

Both drafts remain exploratory. Before implementation planning, the owner must resolve their listed syntax, ordering, dependent-pack, collision/deduplication, visibility, rebinding and metadata questions. These GO verdicts do not choose those policies.

Grammar feasibility is still unmeasured. The existing probe proves the explicit flat-record target and reproduces current gaps; it does not prove variadic deduction, computed identifiers, recursive assembly, metadata transfer or performance.

The next action is to merge this report with the independent Consistency report, recording separate document dispositions and the integration assessment without promoting exploratory acceptance into an implementation freeze.
