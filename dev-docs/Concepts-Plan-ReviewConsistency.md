# Concepts implementation plan — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/Concepts-ImplementationPlan-DRAFT.md`, plan draft at `e63bb1dd3119d4e3d0319d9d313092b6ada4087b`, 29 October 2026. Documentation-only implementation-plan review.

**Baseline:** Member repository `D:/projects/limbo/garns-wz/garns` at immutable revision `e63bb1dd3119d4e3d0319d9d313092b6ada4087b`. Documents and reference source were read using `git show <exact-sha>:<path>`. Accepted concepts design baseline: `63c6a593ec402100a7772e65fa6c76c58a41e4a7`.

**Date:** 29 October 2026.

**Axis:** Consistency plus Surface: controlling-contract alignment, shared ownership, sequencing, public syntax, and all-kind/entry-path coverage. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings. This accepts plan readiness only; it does not accept or authorize implementation.

---

## 0. Evidence base

Read the complete generated `Concepts-Plan-PromptConsistency.md` and read the plan cold before its related design and authority documents.

Read at the exact review revision:

- `Concepts-ImplementationPlan-DRAFT.md`, complete: boundaries and baseline, lines 1–51; shared values and syntax, 52–98; condition resolution and selection, 99–164; acceptance process, 165–213; expected-result matrix and source fixtures, 214–320; breadth and delivery requirements, 321–357.
- `Concepts-Plan-ReviewBrief.md`, complete.
- `Concepts-DRAFT.md`, complete.
- `Concepts-Verdict.md`, complete.
- `Concepts-ReviewBrief.md`, complete.
- `ExpressionValues-DRAFT.md`, complete, including the normative immediate-substitution table and seven closure cases.
- `ExpressionValues-ImplementationPlan-DRAFT.md`, complete.
- `ExpressionValues-Integration.md`, complete.
- Reference source `garns/values/evaluator.py` and `garns/frontend/template_core.py`, complete.

Read applicable process instructions directly: workspace `AGENTS.md`, workspace `AGENTS_GWZ.md`, member `AGENTS.md`, and `C:/Users/gianni/.codex/skills/review-loop/SKILL.md`.

Verified the reviewed plan blob at start and end:

```text
7f04615123bf534541b24c055d7856098199d18f
```

Also verified the accepted design baseline’s blob:

```text
b22189104c978181b6a99fc4abb67a283b6bd985
```

No tests, builds, writes or Git mutations were performed. No current peer report or other-chat evidence was consulted. Later implementation HEAD and working-tree changes were excluded.

## Problem, requirement provenance, and scope

The requested outcome is an implementation plan following accepted concepts design, with concrete expected-result tests sufficient to assess breadth. The operator expressly made the listed tests minimum coverage rather than a ceiling. The observed planning problem is how to add explicit condition modes, Boolean values and template guards across existing shared services without creating a concept-only evaluator or selector.

The plan preserves the selections recorded in the original concepts review brief: named concepts, explicit `supports` and `evaluate`, candidate-local guards, primary-only family guards, full shared concept specialization, and eligibility filtering before existing pattern ordering. These are operator-selected outcomes, rather than prerequisites inferred from a prior review.

Waiting for the shared-template/value implementation to settle is traceable to the accepted design’s bounded sequence and verdict’s next action. The separate implementation plan explicitly records incomplete acceptance, while its integration map identifies shared owners and incomplete all-family integration. Thus step zero’s requirement to record an accepted baseline is supported; a committed checkpoint is correctly distinguished from acceptance. It does not prevent this documentation-only plan from being reviewed now.

No dependency or infrastructure expansion is proposed. The immutable reference source provides concrete evidence for a localized extension route: the evaluator already separates AST evaluation from lookup and diagnostic classification, and `template_core.py` already owns representation-independent binding, matching and ordering. These observations support extending existing owners; they do not establish that the future integration is complete.

Editable products for this review are the plan and its review documentation. Future implementation components are explicitly bounded, while source, tests and external dependencies remain reference-only now. Backend, migration, naming and identifier work are excluded. No unsupported prerequisite or unauthorized scope expansion was found.

## 2. Invariant analysis

### Surface review

The cold read gives an implementer distinct public roles for `supports(operand)`, `evaluate(expression)`, local `requires`, and primary-only `requires all`. Steps 2–4 carry these roles into distinct syntax/model representation, resolution and selection obligations.

The plan explicitly preserves each declaration kind’s existing definition tail and existing value predicates. It requires guard placement before that tail, rejects family clauses on specializations, and requires repeated-clause diagnostics rather than leaving declaration order or parser ambiguity to choose semantics.

The proposed fixtures provide concrete first-use outcomes: a false constant is supported but fails an evaluated guard; a zero specialization survives a false primary-local guard; a negative specialization cannot bypass family admission; overlapping identical-pattern guards remain ambiguous. Syntax is correctly described as proposed feature fixtures rather than currently accepted grammar.

There is no new command family, lifecycle operation or configuration option requiring an inverse operation or unstated default. Absence of a family guard is explicitly distinguished from inheriting the primary’s local guard. Exact parser productions remain implementation work, with their verification placed before broad integration.

### Shared ownership and sequencing

The plan assigns AST traversal to the existing shared evaluator and resolution differences to representation callbacks. `supports` receives its unevaluated operand, avoiding an eager-evaluation implementation that would break validity probes.

Step zero requires a call-site matrix covering collection, binding, evaluation, eligibility, selected-body entry, rollback, identity and publication across both representations. The declaration inventory matches the controlling shared-template inventory and adds concepts as another adapter.

Gates A and B inspect shared ownership before broad acceptance. Gate C and section F require all-kind and entry-path evidence; similar outputs from separate implementations cannot satisfy the contract. The actual baseline matrix is a required first implementation product, appropriately deferred until the moving dependency is accepted.

### Eligibility and selection

The plan separates ordinary argument formation, primary-family admission, candidate deduction/local guards, survivor ordering and selected-body entry. It expressly prevents the primary’s local guard from restricting specializations.

Cases C1–C8 cover family/local separation, specialization restrictions, same-pattern admission, overlap ambiguity, eligible specificity and declaration-order independence. D2–D3 separately cover concept specialization and completed false results without retry. These obligations agree with the accepted design rather than introducing condition-strength ordering.

### Values, failure boundaries and effects

Boolean identity is distinct from Integer identity, including payload admission, equality/hashing, defaults and typed lists. Existing String/Integer operation policies remain protected.

Sections 3–4 and cases A/B/D retain false, pending, permitted dependent failure and hard-error distinctions. Named concept expansion is transparent during candidate-interface checking; entering a selected non-alias body retains the hard-error barrier. Explicit caller arguments remain ahead of eligibility checks.

Speculative publication, references, reusable results and canonical identity have identified rollback and identity obligations. B9 and D6–D7 provide concrete isolation and identity evidence. Short-circuit cases preserve lookup suppression without exempting malformed nondependent declarations from accepted validation rules.

### Acceptance completeness

The matrix is explicitly a minimum, and the final coverage map must record fixtures, routes, observed results and diagnostic origins. Section F combines all-kind smoke coverage with deeper shared-service fixtures without demanding an unnecessary Cartesian product.

Unsupported promised families or routes are acceptance gaps, not silently successful skips. Regression totals cannot replace the explicit coverage map. Documentation, graph exposure, receiver-use edges, authored ASTs and unaffected PostgreSQL probe output are included without expanding into backend or live-database implementation.

## 3. Risks and next action

The accepted dependency revision, final adapter signatures and concrete grammar productions are intentionally unresolved implementation inputs. Their resolution is required by step zero and the staged gates; this GO is not evidence that those tasks have succeeded.

The next action is to record the plan’s review disposition, then establish the accepted shared-template/value baseline before any separately authorized concepts implementation begins.
