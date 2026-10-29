# ExpressionValues Templates Gate 2 — CODE-AXIS REVIEW, REMEDIATION ROUND 2

**Review object:** Gate 2 integration checkpoint and final permitted remediation at `bd6244e70260958b2717e9abb63afe59c02839c3`, including `dev-docs/ExpressionValues-Templates-Checkpoint.md`. Implementation checkpoint; final acceptance remains later.

**Baseline:** `D:/projects/limbo/garns-wz/garns` HEAD was `bd6244e70260958b2717e9abb63afe59c02839c3` at review start and completion. Reviewed correction range `915553536e2982ca800ba294e291d3d62f8abee4..bd6244e70260958b2717e9abb63afe59c02839c3`, including `HEAD^..HEAD`. Sources were read using inspection commands; no writes or git mutations were performed.

**Date:** 29 October 2026

**Axis:** Code: architecture, public interfaces, shared algorithm ownership, compatibility, reference propagation and alias publication. Independent, adversarial, read-only. No current peer report was accessed or relied upon. Filed verbatim by the lane owner.

**Verdict: GO** — all three inherited Code findings are closed. No new P0, P1, P2 or P3 finding was established. This verdict accepts the bounded Gate 2 checkpoint only.

---

## 0. Evidence base

Read or inspected:

- Complete `ExpressionValues-Templates-PromptCode-2.md`.
- Workspace `AGENTS.md` and `AGENTS_GWZ.md`, member `AGENTS.md`, and `C:/Users/gianni/.codex/skills/review-loop/SKILL.md`.
- Controlling expression-values design, implementation plan, integration map, Gate 2 checkpoint and Gate 1 verdict; explicitly inspected the normative immediate-substitution table, seven closure cases and settled alias requirements.
- Original and round-1 Code reports, and both merged remediation plans. No current-round peer report was accessed.
- Public value API in `garns/values/__init__.py`, shared template API in `frontend/template_core.py`, and public instantiation result fields in `frontend/instantiation_context.py`.
- Shared substitution permissions and expansion guard.
- Correction diff in `composition.py`, `creation_binding.py`, `instantiation_context.py`, `module_creation.py`, `resolver.py`, `semantics.py` and `values/evaluator.py`.
- Reference member, lexical lookup, base, type and alias rebuilding paths; candidate binding, selection, publication, reference recording and context freezing.
- Generic declaration regression fixtures and their cross-route helper.

Executed the permitted focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols
```

Result: **166 tests passed**, in **59.973 seconds**.

Additional no-write in-memory parser/Resolver/collector/creation probes independently established:

- Original Code P2-1 alias/type mismatch produces hard declaration errors in both routes.
- Exact Code P2-2 `T.Inner.Missing` reproduction succeeds with primary fallback; both routes retain one candidate rejection.
- Chained `T.Chain.Missing`, with `Chain = Inner`, has the same result.
- Exact Code P2-3 nested applied module, profile and recipe alias examples produce no errors in either route.
- Those published targets retain one applied binding, preserve their target category, allocate only the enclosing component, and do not record the alias root as its own use.
- Ordinary unused parameterized alias declarations remain accepted without forced concrete publication.
- Two ordinary aliases to the same record publish equal target keys. Publishing `A = R` records a reference to `R`; publishing `B = A` records the actual alias and target dependencies. The result is frozen and `resolved_aliases` is a `mappingproxy`.

HEAD was checked at both ends and remained the exact requested SHA. No installations, builds, backend/database operations, file writes or git mutations were performed. Unrelated untracked drafts were not read or relied upon.

## Problem, requirement provenance, and scope

The operator authorized a common implementation of binding, evaluation, canonical identity, substitution, SFINAE, alias expansion and selection across templatable kinds, on main with staged independent reviews. Gate 2 specifically claims shared specialization/context and alias integration across the Ref/Symbol and candidate representations.

The concrete inherited problems were a missing declaration-kind check, loss of causal substitution evidence after successful reference lookup, and publication that incorrectly treated general aliases as schema types. Each obstructed the claimed integration directly.

The corrections use existing binding, context, selection and publication owners. No dependency or infrastructure prerequisite was introduced. No evidence was found of changes to reference-only naming scopes, migrator or PostgreSQL architecture.

The new `resolved_aliases` result surface is necessary to represent successful general-alias targets without conflating them with schema types. It is a localized publication extension: it preserves existing target objects and bindings and does not allocate components. The implementation remains within the authorized frontend, value, test and development-documentation boundary.

Deferred candidate imports, inheritance, general expression bodies and structural constraints do not become prerequisites for this checkpoint. Final all-family coverage, visitor exposure, broad regression groups and user documentation remain Gate 3 obligations.

## 1. Findings

No new findings.

## Prior-finding closure table

| Inherited finding | Status | Independently verified evidence |
| --- | --- | --- |
| Code P2-1: candidate selection admits a specialization of the wrong declaration kind | **Closed; closure retained** | `creation_selection.py:55–57` validates specialization body kind against the family before probing. Independently reran the original alias/type program: Resolver reports `E_SPECIALIZATION_FAMILY`; candidate creation reports `E_INSTANTIATE_RESOLUTION` with the matching-family diagnostic. The focused suite also reran record/type, module/record and module/world rejection fixtures. |
| Code P2-2: successful reference lookup discards causal substitution evidence | **Closed** | `Resolver.members` now combines owner and found-reference tokens; lexical, base, type and transparent-alias rebuilding retain corresponding evidence. Independently reran the exact `T.Inner.Missing` counterexample and a two-alias chain: both routes succeed through primary fallback and retain one rejected candidate. The focused suite reran source-order permutations and the literal-prefix hard-error control. Selected-body hard-error fixtures also pass. |
| Code P2-3: candidate publication treats general alias targets as schema types | **Closed** | `module_creation.py:354–363` resolves general aliases separately and publishes their targets in `resolved_aliases`. Independently reran nested applied module/profile/recipe aliases: both routes accept them, applied bindings survive, and only the enclosing component exists. Regression fixtures verify equal target identities and exclusion from `resolved_types`, while actual non-type field/type declarations remain rejected. Additional probes verified target reference recording, absence of root self-use and frozen publication. |

This fresh replacement reviewer independently reran the originating counterexamples. Closure does not rely on owner assertions or the previous reviewer’s pre-commitment.

## 2. Invariant analysis

### Changed-range analysis

The correction preserves existing shared owners:

- Reference rebuilding now carries transient candidate tokens through successful lookup and transparent expansion.
- General-alias publication uses the existing candidate resolver and stores its resulting `TemplateArgument`.
- `_record_root=False` suppresses only the synthetic publication root reference; real target resolution continues through normal reference recording.
- Schema field/type validation remains separate.
- List-shape and inferred-element checks retain expected-type dependence.
- Independent malformed constant subtrees are checked through the existing evaluator.

No second binding scheduler, evaluator, deduction traversal or specificity algorithm was introduced. Both representations continue to consume `template_core`, `values.evaluator` and `substitution_context`.

### Public surface

The immutable value constructors, kinds and canonical identities remain unchanged. Candidate tokens remain classification evidence outside canonical identity.

`InstantiationContext.resolved_aliases` has an empty default and the same frozen-mapping lifecycle as `resolved_types`. Its values preserve target category, binding and identity. Inspection and probes found no missing lifecycle counterpart, ambiguous option default or misleading command placement.

Parameterized alias declarations remain latent rather than being incorrectly forced into an argumentless concrete application during publication.

### Immediate-substitution boundaries

The focused gate exercised the seven required closure categories:

- Direct and alias-mediated dependent missing members reject candidates.
- Direct and alias-mediated substituted operand failures reject candidates.
- Needed dependent defaults reject; unused defaults remain unevaluated.
- Nondependent malformed lookup and constant operations remain hard.
- Nested no-viable selection rejects the enclosing candidate.
- Nested ambiguity and selected non-alias body failures remain hard.
- Explicit caller errors and direct, indirect and growing alias cycles remain hard.

The corrected successful-intermediate-reference path now retains sufficient evidence for the same classification. The negative literal-prefix control and selected-body fixtures passed, so the repair did not establish blanket error suppression.

The expected-type list correction also passed dependent rejection, valid list substitution, independent mismatch and malformed-inner-expression controls.

### Identity, allocation and references

Published aliases retain the resolver’s target key rather than constructing a new declaration identity. Module/profile/recipe probes preserve applied `Text` bindings without creating additional components.

Record aliases `A = R` and `B = A` publish equal target keys. Their actual target dependencies are recorded; the synthetic root used to publish each alias does not manufacture a self-use. Existing owner-identity, captured-member and component-alias tests pass.

The publication map is frozen with the completed instantiation context. No speculative reference publication defect was established in the inspected paths.

### Root classification

No new root cause was established: **zero new architectural roots and zero new local roots**.

The inherited Code findings remain local adapter roots and are closed. This review does not change the recorded Gate 2 ledger of one architectural root and ten local roots.

## 3. Risks and next action

The evidence is bounded to Gate 2 and the permitted focused suite. It does not establish final all-kind coverage, visitor exposure, user documentation or completion of the broader regression gate.

This is remediation round **2 of 2**. No further remediation is proposed or required by this Code verdict.

The next action is for the lane owner to merge this independent GO with the other axis’s verdict on the same exact tuple. Gate 2 acceptance requires both; Gate 3 obligations remain separate.

HEAD remained `bd6244e70260958b2717e9abb63afe59c02839c3` at review completion.
