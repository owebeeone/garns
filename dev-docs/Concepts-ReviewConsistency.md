# Concepts-DRAFT.md — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/Concepts-DRAFT.md`, draft-stage design at `63c6a593ec402100a7772e65fa6c76c58a41e4a7`, dated 29 October 2026.  
**Baseline:** Member repository `D:/projects/limbo/garns-wz/garns` at immutable revision `63c6a593ec402100a7772e65fa6c76c58a41e4a7`; document blob `b22189104c978181b6a99fc4abb67a283b6bd985`. Review sources were read using `git show <revision>:<path>`.  
**Date:** 29 October 2026.  
**Axis:** Consistency plus Surface: internal coherence, agreement with controlling contracts, and usability of the proposed declaration/guard interface. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — No P0, P1, P2 or P3 findings. This verdict accepts the document design only.

---

## 0. Evidence base

Read:

- The canonical `Concepts-PromptConsistency.md` in full.
- `Concepts-DRAFT.md`, lines 1–321, at the immutable revision. Syntax and examples were examined before the controlling design documents.
- `Concepts-ReviewBrief.md` in full at that revision, including the recorded original operator selections.
- `ExpressionValues-DRAFT.md` in full at that revision, particularly the value extension contract, normative immediate-substitution table, seven closure cases, uniform specialization syntax and alias transparency rules.
- `ExpressionValues-Verdict.md`, `ExpressionValues-ImplementationPlan-DRAFT.md` and `ExpressionValues-Integration.md` in full at that revision.
- Applicable workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop `SKILL.md`.
- Targeted immutable `garns/grammar.lark` productions for declaration tails, existing value predicates, parameter kinds and Boolean literals.

The immutable revision and document blob were checked at the beginning and end. Both checks returned the specified revision and blob. No tests, builds, writes or Git mutations were performed. No current-round peer report was read. Moving implementation HEAD and working-tree changes were excluded.

## Problem, requirement provenance, and scope

The operator requested a concepts plan/specification while a separate implementation effort continues. The concrete design need is reusable resolution-time template conditions, with explicit validity versus value-evaluation modes and predictable specialization eligibility.

The review brief directly authorizes the principal outcomes: `concept`, `requires`, candidate-local ordinary guards, primary-only family guards, explicit `supports`/`evaluate`, BooleanValue, shared concept specialization and identical-pattern guarded alternatives. These are operator choices, not prerequisites inferred from an implementation plan.

The proposal addresses that need through additions to the existing template and value contracts. Its reuse of binding, evaluation, identity, substitution classification and selection follows the controlling consolidation requirement. No new external dependency or infrastructure change is made a prerequisite. Waiting before editing unsettled shared interfaces is implementation sequencing; it does not prevent delivery or acceptance of this document.

Documentation, review materials and reports are the authorized editable components. Compiler source, tests, dependencies and the parallel implementation remain reference-only. Implementation incompleteness does not establish a defect in this document-only deliverable.

Localized inline guards remain available where naming a concept adds no value. Shared services and thin adapters avoid requiring a broader replacement resolver. No unauthorized scope expansion or blocking necessity-evidence gap was found.

## 2. Invariant analysis

### Surface: declaration, application, removal and defaults

The cold examples establish a usable first sequence: declare `Positive`, apply it with `requires evaluate(Positive<N>)`, or write the equivalent inline condition. Guard placement is stated uniformly before the existing definition tail for primary, full and partial forms.

The two-clause example makes the important scope distinction observable: zero may select its specialization despite the primary’s false local guard, while negative arguments fail family admission. Absence of `requires all` explicitly supplies no inferred family restriction. Removing a local guard removes that candidate’s extra eligibility condition; removing the primary’s family clause removes the family restriction. This is authored syntax, so no separate imperative removal command is needed.

The guarded intent example distinguishes the header guard from the existing value predicate. Immutable grammar inspection confirmed that `=` is an admitted intent definition separator; the example does not accidentally depend on an unsupported replacement for the existing tail.

All-kind placement is governed by the uniform placement rule and the controlling declaration inventory, rather than by treating the illustrated module and alias cases as an exhaustive list.

### Explicit modes and Boolean integration

The text consistently separates well-formedness from successful constant evaluation. A false constant can satisfy `supports` and fail an evaluated truth condition; a runtime-only expression may type-check without becoming resolution-time evaluable.

BooleanValue extends the earlier value contract explicitly. Kind-distinct identity, immutable payloads, shared parameter admission and typed-list handling preserve that contract rather than importing Python Boolean/integer equivalence. The earlier initial-kind list is not silently represented as already supporting Boolean.

### Eligibility and specialization

The proposed order is consistent throughout: form arguments, enforce family admission, establish candidate eligibility, order surviving patterns, then enter the selected body. Conditions do not supply a second specificity relation.

Identical patterns with different guards are expressly admitted. Disjoint guards can leave one survivor; overlapping guards can leave ambiguity. Declaration order cannot repair that ambiguity.

Concept-definition selection is distinguished from consumer eligibility. A selected concept condition yielding false completes that application; it does not trigger retry of a less-specific concept definition.

### Failure boundaries and named-condition parity

The direct-versus-named parity requirement agrees with the explicit transparency rule for named concept expansion during candidate-interface checking. Read together, that specific rule makes the concept condition transparent while preserving hard barriers for separately selected non-alias bodies reached through it.

Dependent immediate-substitution failures, malformed nondependent definitions, nested ambiguity, unsupported operations and recursion/budget failures retain the classifications required by the controlling design. The document does not authorize false results to conceal previously encountered hard errors.

Pending conditions remain pending until binding, and concrete uses must discharge them. This preserves the earlier distinction between dependent expressions and invalid concrete caller arguments.

### Shared ownership, identity and isolation

Concepts explicitly reuse the existing parameter kinds, defaults, captures, forwarding, deduction, aliases and canonical applied identities. The proposal does not introduce a concept-specific binder or ordering algorithm.

Speculation must discard rejected-candidate effects. Shared-definition reuse must retain captures and selected-instance identity. Memoization cannot treat display names, persisted Python hashes or pending results as sufficient evidence of satisfaction.

### Acceptance evidence

The evidence requirements are satisfiable as design-level obligations: they call for later implementation fixtures and shared-call-site evidence without claiming those fixtures currently execute. They cover the selected scope distinctions, mode distinctions, specialization behavior, identity and failure boundaries. No demand for implementation acceptance is hidden in the draft-stage GO.

## 3. Risks and next action

Exact parser productions and operand-category adapters remain implementation work, as expressly disclosed. Their later review must preserve the stated distinction between condition syntax, expression syntax and entity applications, including template delimiters and existing value predicates.

The next action is to merge this independent verdict with the Safety-axis report and record the resulting document-design disposition at the reviewed immutable tuple.
