# Concepts implementation plan — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Concepts-ImplementationPlan-DRAFT.md`, plan draft at member revision `e63bb1dd3119d4e3d0319d9d313092b6ada4087b`; documentation-only readiness review, 29 October 2026.  
**Baseline:** `D:/projects/limbo/garns-wz/garns` at the immutable revision above. Plan blob `7f04615123bf534541b24c055d7856098199d18f`. Sources were read through `git show <revision>:<path>`, independently of moving HEAD. Accepted concepts design baseline: `63c6a593ec402100a7772e65fa6c76c58a41e4a7`, document blob `b22189104c978181b6a99fc4abb67a283b6bd985`.  
**Date:** 29 October 2026.  
**Axis:** Safety: expected outcomes, failure boundaries, speculative isolation, binding identity and implementation sequencing. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings. This accepts implementation-plan readiness only.

---

## 0. Evidence base

Read the following immutable documents at `e63bb1dd3119d4e3d0319d9d313092b6ada4087b`:

- `Concepts-ImplementationPlan-DRAFT.md`: outcome/boundaries, stages 0–5, gates A–C, acceptance cases A1–D7, source fixtures E1–E4, breadth matrix F and delivery discipline.
- `Concepts-Plan-ReviewBrief.md`: original operator authority, selected outcomes, axis mandates and immutable-review rules.
- `Concepts-DRAFT.md`: explicit modes, Boolean identity, pending conditions, family/local scope, failure boundaries, guarded alternatives and concept specialization.
- `Concepts-Verdict.md` and `Concepts-ReviewBrief.md`: acceptance scope and recorded operator selections.
- `ExpressionValues-DRAFT.md`: value/evaluation contracts, normative immediate-substitution table, seven required closure cases, alias transparency, identity and selected-body barriers.
- `ExpressionValues-ImplementationPlan-DRAFT.md` and `ExpressionValues-Integration.md`: shared-service ownership, representation adapters, consolidation gates and entry-path obligations.

Also read the generated Safety prompt, review-loop `SKILL.md`, workspace `AGENTS.md` and `AGENTS_GWZ.md`. No current peer report was accessed.

At both review start and review end, `git rev-parse e63bb1dd3119d4e3d0319d9d313092b6ada4087b:dev-docs/Concepts-ImplementationPlan-DRAFT.md` returned `7f04615123bf534541b24c055d7856098199d18f`. The controlling concepts document at that revision returned accepted blob `b22189104c978181b6a99fc4abb67a283b6bd985`.

No tests, builds, writes or Git mutations were performed. No implementation capability is inferred from this review.

## Problem, requirement provenance, and scope

The requested outcome is a concrete implementation plan for the accepted concepts design, including expected-result tests whose enumerated coverage is a minimum. The observed planning problem is integrating explicit validity/truth conditions and guards into two existing frontend representations without duplicating shared binding, evaluation, substitution or selection machinery.

The plan traces its language outcomes to recorded operator choices: explicit `supports`/`evaluate`, BooleanValue, candidate-local `requires`, primary-only `requires all`, full concept specialization and guarded identical patterns. It does not introduce constraint-strength ranking or silently substitute C++ rules.

Waiting for accepted expression-values/shared-template implementation before editing shared interfaces is supported by the accepted concepts design’s bounded sequence and verdict. It is not an agent-created infrastructure prerequisite. Stage zero requires inspection of the eventual accepted APIs rather than treating a moving checkpoint as accepted.

The proposed remedy remains localized to values, grammar/parser, shared frontend services and adapters, graph exposure, tests and documentation. Dependencies remain reference-only; no new dependency, backend work or database operation is required. The present deliverable remains documentation only. Existing unsupported routes must be inventoried and resolved within the agreed outcome, rather than becoming permission for an unrelated rewrite.

No unsupported prerequisite or unauthorized scope expansion was established. Exact parser adapters and future implementation results remain implementation work, with explicit review gates.

## 2. Invariant analysis

**Validity, truth and pending are separate states.** A4–A6 and E1 distinguish a supported false member from an evaluated false guard and from a runtime-only expression. Stage three explicitly requires typed error classification for invalid evaluation. A9 requires genuine unbound conditions to remain pending and forbids early Boolean caching; stage four requires discharge before concrete acceptance. These obligations prevent a passing suite from treating unresolved conditions as satisfied.

**Short-circuit evaluation does not become error suppression.** A7 checks suppression of the dependent missing right operand after false `supports`; A8 checks an unneeded right operand after true `or`. A8 separately preserves validation of malformed nondependent declarations. Together with B5 and stage three’s hard-error requirements, this does not authorize hiding needed independent errors behind false eligibility.

**Failure permission follows causal context.** B1–B8 distinguish dependent immediate failures, invalid needed nondependent definitions, nested no-viable selection, nested ambiguity and selected-body failures. E4 repeats the hard cases through direct, named-concept and alias-mediated forms. Stage three explicitly requires resolved causal evidence rather than syntactic presence of a parameter name. The plan therefore does not substitute broad exception catching for the accepted boundary table.

**Selected definitions cannot silently retry.** D3 requires a selected false concept specialization to remain false even when its primary would return true. Stage four separately forbids retry after selected-body errors. B7 preserves the hard barrier when a non-alias body is reached through `supports`. These close distinct false-result and hard-failure fallback paths.

**Family admission cannot be bypassed by specialization.** C1–C4 and E2 exercise primary-local false eligibility, family rejection despite a matching specialization, coexistence of both scopes and rejection of specialization-level `requires all`. Stage four places family admission after actual binding and before candidate selection, and forbids recursive re-entry into the same selection.

**Filtering cannot alter specificity.** C5–C8 and E3 require filtering before ordering, overlap ambiguity, declaration-order independence and no preference for a stronger-looking condition. Duplicate-registration changes are expressly bounded to admitting different guards while retaining genuine duplicate checks.

**Speculation cannot publish successful state prematurely.** Stage three routes references, caches and publication through rollback boundaries and forbids merging separate creations or caching pending/failed checks as true. B9 requires a subsequent candidate and ordinary resolution to observe no leaked state. B2 checks allocation-free formation probes. Gates B and C demand failure/isolation traces and reference evidence, rather than relying solely on output equality.

**Identity and ownership survive reuse.** A1–A2 protect Boolean/integer separation and typed-list admission. D4, D6 and D7 require captures/defaults, receiver-specific results, canonical identity and per-use provenance. Stage zero inventories applied identity and publication seams in both representations; breadth matrix F requires evidence that each claimed route reaches shared owners.

**Implementation expansion is gated.** Stage zero establishes the accepted dependency baseline and call-site inventory. Gate A precedes broad integration; gate B examines failure/identity/isolation traces; gate C requires complete kind/route coverage and regression evidence. The plan neither claims current implementation success nor allows aggregate test counts to replace explicit case coverage.

## 3. Risks and next action

The expected-result matrix remains a minimum. Concrete implementations may expose additional context-unwinding, cache-lifetime or parser cases requiring tests. That is anticipated by the explicit permission to add relevant coverage and by the staged review gates.

The next action is for the lane owner to merge the independent plan verdicts. Implementation must still await its existing authorization and the recorded accepted shared-template baseline; this GO supplies neither implementation acceptance nor evidence that tests have passed.
