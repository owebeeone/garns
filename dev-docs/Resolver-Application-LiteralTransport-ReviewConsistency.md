# Authored numeric and null literal transport — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/Resolver-Application-LiteralTransport-DRAFT.md`, proposed design dated 2026-11-03, with `dev-docs/Resolver-Application-NumericLiteralTransport-FINDING.md`, at GARNS `96d92c68ced70a2b617ab158cef192633c0db994`. Document-only review.
**Baseline:** Workspace `09c87c78a74a94994f02c1664e719656eb9423be`; GARNS `96d92c68ced70a2b617ab158cef192633c0db994`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was read through pinned `git show` objects. The exact HEAD tuple matched at review start and end.
**Date:** 2026-11-03
**Axis:** Consistency and cold Surface review: consumer contracts, requirement provenance, numeric representation, null semantics, category boundaries, compatibility and satisfiable acceptance criteria. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero P0, P1, P2 or P3 findings. This accepts the proposed literal transport design only, not an executable implementation or phase-three completion.

---

## 0. Evidence base

Read the complete canonical prompt `/tmp/garns-component-design-consistency-literal.txt` and applied the review-loop process previously read from `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.

Repository evidence was inspected at the pinned tuple:

- Workspace `AGENTS.md` and `AGENTS_GWZ.md`; GARNS `AGENTS.md`.
- Cold, before the literal draft: complete `garns/resolved_graph/api.py`, including `Declaration.constant_value` and `LiteralExpression.value`; relevant `garns/resolved_graph/adapter.py` implementations, particularly lines 93–106 and 467–477.
- Complete literal draft, lines 1–89.
- Complete `Resolver-Application-NumericLiteralTransport-FINDING.md`, lines 1–19. The abbreviated `NumericLiteralTransport-FINDING.md` filename supplied in the dispatch is not present; the draft links to the existing prefixed filename.
- Complete `Resolver-Application-Phase3.md` and `Resolver-Application-WorldPublication-ReviewVerdict.md`.
- Complete `native/resolver/src/resolved_graph/resolved_graph.taut.py`.
- Targeted `garns/frontend/semantics.py` numeric/null handling; `garns/frontend/templates.py` null-type construction and compatibility; `garns/frontend/collection_types.py` data-shape admission, assignability and literal lowering.
- Targeted `garns/values/evaluator.py` number admission, unary negation and unsupported-expression handling.
- Targeted `native/values/src/evaluate.rs` exact integer admission and unary negation.
- `native/resolver/src/templates/constants.rs` constant categories and intrinsic checks; `templates/model.rs` nominal-term representation and categories.
- `native/resolver/src/declarations/kinds.rs:1–170`, including the closed kind vocabulary.
- `native/resolver/src/resolved_graph/import.rs:105–155`, including current declaration-kind admission.
- `garns/grammar.lark` NUMBER, unary-minus and null productions.
- Accepted component design compatibility and inventory/lookup provisions, particularly lines 60–100 and 122–144.
- `ResolvedGraphText-DRAFT.md:248–272,304–322,475–505` and `schemas/ResolvedGraphTaut-DRAFT.md:49–67,123–147`.

No tests, builds, source probes or generator runs were performed. The draft’s historical wheel/frontend and scratch-generator results were treated as recorded investigation evidence, not independently rerun results. Mutable implementation work, including component-v2 source, was neither reviewed nor accepted. No files or Git state were modified.

## Problem, requirement provenance, and scope

The operator requires the entire resolved graph to preserve identity, sharing and cycles through GARNS-owned, Taut-generated portable transport. Phase three requires Python application consumers to obtain semantics from the native scheduler while preserving existing consumer behavior and avoiding production Python semantic fallback.

The concrete literal problem is supported by pinned source:

- The public literal adapter constructs `Decimal` directly from every NUMBER token, including digit-only tokens, and returns Python `None` for null.
- NUMBER grammar admits decimal-point and exponent spellings.
- Existing constant evaluators admit digit-only integer tokens and reject decimal/exponent spellings.
- Existing transport value categories are integer, Boolean, text and typed list; there is no decimal tuple or present-null payload.
- Native declaration-kind admission has no null kind, while the Python runtime/type routes explicitly construct and recognize null semantic references.

These are distinct gaps. Storing spelling in syntax alone does not implement the literal-value accessor, and broadening integer constants would change a separate existing contract.

The proposed remedy remains localized: ordinary exact tuple fields and a tagged empty null payload in the GARNS graph contract, with a synthetic native null intrinsic represented through the existing declaration shape. Existing enums, strings, messages, references and oneof rules support this approach. The recorded scratch generator probe corroborates shape feasibility; pinned schema use independently demonstrates the relevant mechanisms.

No upstream Taut, dependency, parser or grammar change is established as necessary. A new native term variant is also not imposed as a prerequisite: the existing nominal-term mechanism supplies a concrete supported route for a genuine null intrinsic.

The authorized object is the design and its investigation record. Potential later implementation components are GARNS publication, import, native semantic services and bindings needed for parity. Root constant evaluation, decimal arithmetic and unrelated language changes remain outside the proposal. No scope-expansion blocker was found.

## 2. Invariant analysis

**Cold consumer surface.** The draft preserves the distinction between runtime literal primitives and immutable GARNS constant wrappers. It does not repurpose `alias_target` or `Declaration.constant_value`. Its final compatibility rule explicitly reconstructs Decimal at a numeric expression edge without relabeling a shared integer constant node.

**Exact value versus representation versus spelling.** The sign/coefficient/exponent tuple preserves trailing coefficient zeros and exponent quantum. The examples for `1.50`, `1.5`, `0.00` and `1.2300e4` are internally consistent. Canonical coefficient normalization removes leading zeros, while zero retains its exponent. Exponent case and authored plus signs remain syntax facts. Mathematical normalization is expressly separate from stored representation and does not authorize new evaluation rules.

**Unary minus.** The pinned grammar gives unary negation its own expression node. The draft preserves that node and keeps the unsigned NUMBER child unchanged. A general signed payload therefore does not silently authorize signed NUMBER tokens or constant folding.

**Precision and exponent growth.** Exact string/integer conversion, prohibition of floating conversion and Decimal-context arithmetic, and prohibition of exponent-sized expansion address the relevant precision and growth hazards. Arbitrary exponent strings do not require host-sized exponent admission at graph import.

**Lazy accessor failure.** The design expressly retains exact transport even when Python Decimal cannot materialize an exponent. It preserves the old lazy accessor failure rather than rejecting the source eagerly, rounding it, changing its return type or introducing a fallback object. This is a specified compatibility requirement for implementation, not a claim that the current implementation already meets it.

**Present null versus absence.** A selected empty-message arm represents a present null value. Missing optional fields or absent selected arms cannot substitute for it. A null literal always has a value edge and a genuine null result type; a structural no-value body remains distinct.

**Null semantic representation.** The exact synthetic declaration shape is compatible with the existing authored Taut fields. The draft correctly identifies the present GARNS kind/admission gap instead of describing it as a Taut limitation. A genuine intrinsic nominal identity avoids aliasing an authored schema type. Exact descriptor-shape restrictions and retained source null-type rules prevent generic declaration admission from becoming blanket semantic permission.

**Assignability and constant categories.** The proposed native work traces to existing Python null construction, null compatibility and optional assignment. Decimal/null runtime payloads do not enter `ScalarValueKind`, root constants, binding constants or homogeneous typed constant lists merely because they share value-node storage. Validators must enforce those categories independently.

**Identity.** Tagged representational keys distinguish scale and runtime decimal payloads from evaluated Integer constants. Expression occurrence identity remains separate, so payload sharing cannot merge authored expressions or their provenance.

**Version coordination.** The proposal requires one coordinated component/literal v2 allocation, not two incompatible formats bearing the same version. It rejects v2 arms in v1 documents, preserves existing v1 constant meanings, and forbids relabeling or field-presence guessing. The final paragraph makes v1 numeric-expression Decimal reconstruction concrete rather than leaving it optional. Existing component-design v1 preservation remains compatible because accessor reconstruction does not rewrite the shared constant node or its serialized identity.

**Validation and acceptance.** Generated oneof checks, canonical payload checks, category/result-type linking and consistent publication/import/materialization obligations are complementary. Rejected literals cannot hide in generic structural nodes. The requested acceptance matrix covers the substantive counterexamples: scale, large coefficients/exponents, unary syntax, null/no-value distinction, category-confused constants, malformed tuples, cross-version readers, parser-free access and cross-language JSON/CBOR round trips.

No contradiction requiring correction was established.

## 3. Risks and next action

Implementation acceptance must demonstrate the specified lazy Decimal failure behavior, category separation and exact native null assignability. The recorded investigation and generator probe do not replace those cross-language tests or review of the eventual source.

The next action is scoped implementation against the single coordinated v2 schema, followed by implementation review and the acceptance matrix stated in the draft. No dependency or grammar change is implied by this GO.
