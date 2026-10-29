# Concepts-DRAFT.md — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Concepts-DRAFT.md`, draft-stage design at `63c6a593ec402100a7772e65fa6c76c58a41e4a7`, 29 October 2026.  
**Baseline:** Member repository `D:/projects/limbo/garns-wz/garns` at immutable document revision `63c6a593ec402100a7772e65fa6c76c58a41e4a7`. Design and controlling documents were read using `git show <exact-sha>:<path>`. `Concepts-DRAFT.md` blob verified at start and end as `b22189104c978181b6a99fc4abb67a283b6bd985`. Parallel implementation HEAD and working-tree changes were excluded.  
**Date:** 29 October 2026.  
**Axis:** Safety: executable state traces, failure concealment, pending evaluation, selected-body barriers, recursion and speculative effects. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — No P0, P1, P2 or P3 findings. This verdict accepts the reviewed draft design only.

---

## 0. Evidence base

Read in full:

- Canonical `Concepts-PromptSafety.md`, including scope, immutable tuple, commands and report requirements.
- Immutable `Concepts-ReviewBrief.md`, including original operator selections, authorized deliverables and review focus.
- Immutable `Concepts-DRAFT.md`, lines 1–321. Particular scrutiny covered conditions and probes, lines 117–180; resolution and failure boundaries, lines 182–216; identical guarded patterns, lines 218–229; selected concept results, lines 238–257; and required acceptance evidence, lines 259–298.
- Immutable `ExpressionValues-DRAFT.md`, including its normative immediate-substitution table and seven semantic closure cases.
- Immutable `ExpressionValues-Verdict.md`, `ExpressionValues-ImplementationPlan-DRAFT.md` and `ExpressionValues-Integration.md`.
- Review-loop `SKILL.md`, member `AGENTS.md`, and the actual workspace instructions at `D:/projects/limbo/garns-wz/AGENTS.md` and `AGENTS_GWZ.md`.

Initial attempts to read workspace instructions directly under `D:/projects/limbo` found no such files; the member instructions identified the correct parent workspace.

Inspection consisted of read-only document commands and immutable Git object reads. No source implementation, current peer report, tests or builds were examined or run. No files or Git state were modified.

Both immutable blob checks returned the required blob. No tuple discrepancy occurred.

## Problem, requirement provenance, and scope

The requested outcome is a specification for reusable resolution-time concepts and template eligibility while shared expression-value/template implementation proceeds separately. The concrete design problem is expressing whether supplied template arguments meet a named or inline condition without executing runtime code or replacing existing pattern ordering.

The original operator selections are recorded explicitly in `Concepts-ReviewBrief.md`: `concept` and `requires`; Boolean eligibility; candidate-local ordinary guards; primary-only family-wide `requires all`; explicit `supports` and `evaluate`; BooleanValue; shared concept specialization; and identical patterns distinguished by conditions.

The draft addresses these requirements directly. It preserves the accepted shared binder, evaluator, substitution boundaries, identity and selection services rather than introducing a second algorithm. Inline conditions provide the localized route for simple cases; named concepts add reusable conditions through the same services.

Authorized work is documentation and its review records. Compiler source, tests, dependencies and ongoing implementation remain reference-only. No dependency or infrastructure change is proposed as necessary for this documentation deliverable. Waiting before editing shared implementation interfaces is an implementation sequencing precaution, not a prerequisite to accepting the design.

The related implementation plan records incomplete implementation gates. Those are separate from this review and do not establish a contradiction in the concepts design. No unsupported prerequisite, unauthorized expansion or blocking authority gap was identified. Implementation feasibility and grammar verification remain implementation-review responsibilities expressly reserved by this draft.

## 2. Invariant analysis

The following attempted counterexamples did not refute the design.

**False does not mean invalid, and validity does not mean truth.** For a bound module containing a constant Boolean false, `supports(M.enabled)` succeeds while `evaluate(M.enabled)` produces false. For a runtime-only member, validity can succeed while constant evaluation cannot. Lines 138–158 distinguish resolution/type checking from computation and prohibit runtime/host execution. Lines 149–151 require evaluation failures to follow error classification rather than becoming false automatically.

**Short-circuiting does not require a missing member to resolve.** With no `M.enabled`, `supports(M.enabled) and evaluate(M.enabled)` stops at false. A genuinely unbound `M` remains pending rather than being treated as absent or eligible. Lines 166–170 require discharge before concrete acceptance. Logical operations require BooleanValue, preventing integer or string truthiness from admitting a candidate.

**Primary-local rejection cannot accidentally reject a specialization.** For the documented family with family rule `N >= 0`, primary-local rule `N > 0` and specialization `<0>`, argument zero admits the specialization. Negative arguments fail family admission regardless of a matching specialization. Lines 23–27, 77–81 and 186–195 give the same scope and ordering. An omitted family guard introduces no implicit family restriction.

**Named concepts do not conceal failures through fallback.** A candidate checking a dependent `T.Missing` directly or through a named concept may be rejected under the immediate-substitution rules. A malformed nondependent reference, unsupported compiler operation, host exception or exhausted budget remains hard. Lines 203–210 explicitly preserve these distinctions and make concept expansion transparent during candidate-interface checking.

**Nested selected-body errors cannot unwind into candidate nonviability.** Consider an outer guarded candidate whose probe reaches a nested non-alias application. A dependent failure forming its arguments may reject the outer candidate under the controlling table. Once nested selection succeeds and its non-alias body is entered, a failing lookup is hard, even if the outer probe could otherwise become false. Lines 207–210 preserve that barrier; the accepted ExpressionValues table supplies the corresponding context and exit rules. Nested ambiguity likewise remains hard.

**A selected concept result cannot trigger less-specific retry.** A more-specific concept specialization returning false completes concept evaluation. It may reject the consumer candidate, but it does not cause selection of a less-specific concept definition. Lines 250–257 explicitly prevent this error-concealing interpretation.

**Overlapping conditions cannot create declaration-order selection.** Two identical patterns with disjoint guards leave at most one eligible survivor. If both guards succeed, equal specificity produces ambiguity. A more-specific eligible pattern may still win. Lines 220–229 prohibit logical-strength ranking and source-order tie-breaking.

**Rejected probes cannot contaminate later selection.** A trace that speculatively resolves an application for candidate A, rejects A, then considers B cannot reuse published graph effects or references from A. Lines 212–216 prohibit publication from rejected candidates, require semantic binding identity and preserve captures and selected-instance identity. Pending and failed checks cannot become cached true. BooleanValue’s distinct identity also prevents Boolean true from matching IntegerValue(1).

**Cycles cannot manufacture eligibility.** Direct or indirect concept recursion, including re-entry through family admission, must report a resolution cycle or shared budget failure. Lines 200–207 and 255–257 prohibit assuming eligibility or treating exhaustion as ordinary rejection.

These conclusions concern the normative text. They are not claims that current implementation satisfies the invariants.

## 3. Risks and next action

Operand-category adapters, nested mode syntax, exact parser productions and cross-entry-point integration still require implementation planning and verification. The draft identifies these tasks without authorizing changes to the selected semantics. Its required acceptance cases cover the principal failure traces above, including call validity, selected-body errors, rejected-probe isolation, recursion and identity.

The next action is to merge this independent design verdict with the other axis’s report. Implementation acceptance must remain a separate gate.
