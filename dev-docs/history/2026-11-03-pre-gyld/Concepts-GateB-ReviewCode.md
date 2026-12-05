# Concepts Gate B — Code-AXIS REVIEW

**Review object:** Concepts Gate B integration and failure boundaries, member `31b22dbb0929850cdae342ad6c7bdce14add118d..9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf`; controlling `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md` remain DRAFT.
**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `2b5ec83dd7d60c14057a1280a132e838842a1a9a`; member `garns` at `9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf`. Sources were read from the clean committed working tree and compared using `git diff 31b22dbb..HEAD`. Start and end tuple checks matched; only the two authorized Gate B prompt documents were untracked.
**Date:** 29 October 2026.
**Axis:** Code plus Surface: shared ownership, call graphs, compatibility, declaration breadth, public syntax and entry paths. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings. This accepts the reviewed Gate B scope only.

---

## 0. Evidence base

Public surface was read cold, before implementation/design inspection:

- `dev-docs/Concepts-SyntaxContract.md`: declaration headers, distinct guard roles, explicit mode operands, reference normalization, ambiguity and positioned CST contract.
- `dev-docs/Concepts-Coverage.md`: fourteen declaration spellings, both representation routes, A1–D7 matrix, CLI entry paths and recorded limitations.

Authority and semantic contracts read:

- Workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop `SKILL.md`.
- `Concepts-DRAFT.md`: selected syntax, eligibility-only semantics, family/local distinction, concept specialization, failure boundaries and canonical identity.
- `Concepts-ImplementationPlan-DRAFT.md`: integration baseline and stages 1–5, including Gate B ownership and evidence requirements.
- `Concepts-GateA-Verdict.md` and `Concepts-GateB-Checkpoint.md`.
- `ExpressionValues-DRAFT.md`: normative immediate-substitution table and selected non-alias body barrier.

Source inspection covered the Gate B source diff and relevant surrounding code:

- `template_core.py:21–92`: formal scheduling, recovery and shared named/positional call mapping.
- `creation_binding.py`: raw syntax formation, formal-aware binding, recovery arguments, definition dependence and registration-only binding.
- `creation_selection.py:35–321`: declaration validation, canonical full heads, guarded duplicates, matching/default scheduling and selection.
- `templates.py:133–270`, `specialization.py:224–355`: promoted argument formation, recovery, candidate checking and accepted-guard publication.
- `creation_conditions.py:15–278`, `concepts.py:11–232`: noncomputing validity adapters, selected schema validation, modes, pending conditions, observer staging and concept expansion.
- `semantics.py:494–541` and changed guard/body traversal sites; changes in `composition.py`, `module_creation.py`, `resolver.py`, `creation_probe.py` and `substitution_context.py`.
- `parser.py:43–186`: early local ambiguity canonicalization, memoized normalization, reference joining and ambiguity rejection.

Test assertions inspected included:

- `test_concepts_acceptance.py:20–177`: all-kind cross-route outcomes and instrumentation of shared binding/matching/ordering.
- `test_concepts_boundaries.py:39–354`: B/D failures, wrapper parity, rejected effects, selected observer evidence, receiver edges and per-use provenance.
- `test_concepts_candidate_boundaries.py:11–436`: signature validity, independent errors, pending captures, canonical duplicates and registration without target-family selection.
- `test_concepts_entrypoints.py:14–116`: subprocess parse/check/analyze behavior and completeness diagnostics.
- `test_parser_normalization.py`, `test_argument_scheduling.py`, `test_call_binding.py` and `test_substitution_effects.py`.

Independent allowed test runs, using `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern …`:

| Pattern | Result |
|---|---|
| `test_concepts*.py` | 113 passed, 85.325 seconds |
| `test_parser_normalization.py` | 3 passed, 11.655 seconds |
| `test_argument_scheduling.py` | 4 passed |
| `test_call_binding.py` | 2 passed |
| `test_substitution_effects.py` | 1 passed |
| `test_template_acceptance.py` | 12 passed, 11.137 seconds |

An additional in-memory cross-route probe placed a dependent missing member before and after an independent malformed call argument: `M.Check(M.Missing,1+"x")` and its reversal. Both routes retained a hard operand diagnostic. The dependent-only control `M.Check(M.Missing,1)` permitted fallback without diagnostics.

No files were written or Git state mutated. The separately running complete unit suite was not treated as completed evidence.

## Problem, requirement provenance, and scope

The operator-authorized outcome is reusable resolution-time conditions across every templatable declaration and both representation routes, using shared services. Selected requirements include BooleanValue, explicit `supports`/`evaluate`, local `requires`, primary-only `requires all`, concept specialization, filtering before ordering, canonical identity and hard failure boundaries.

The concrete Gate B problems were integration gaps: guard nodes reaching old runtime/configuration traversals, pending obligations missing standard diagnostic fields, incomplete callable validity support, and early dependent formation failures concealing independent later errors. The changes address these problems in existing frontend owners. Shared formal scheduling and call argument mapping are justified by the required cross-kind parity and independent-error rules.

Parser normalization is within the authorized parser/frontend boundary. The checkpoint supplies a concrete unchanged public-document fixture that suffered equivalent-reference expansion, rather than asserting a new infrastructure prerequisite. Inspection shows a localized tree-construction/normalization correction with unchanged grammar priorities and explicit preservation of genuinely distinct alternatives. The exact public-document regression and genuine-ambiguity controls passed independently. Changing parser technology or introducing a dependency was unnecessary.

Editable components remain frontend services/adapters, parser, tests and documentation. External dependencies remain reference-only; this diff introduces no backend, migration, naming-policy or dependency work. No unsupported prerequisite or unauthorized component expansion was established.

Final graph explorer exposure and language-documentation acceptance remain Gate C obligations. Their deferral does not excuse malformed current syntax or observer lifecycle; neither produced a finding here.

## 2. Invariant analysis

**Surface and guard scope.** The public contract places guards uniformly before existing definition tails and distinguishes local from family guards. The fourteen-kind fixtures exercise primaries, full/partial specializations, pending declarations and concrete positive/negative cases through both routes. Negative assertions exclude unsupported/internal diagnostics. Family rejection remains independent of local candidate filtering; specialization `requires all` is diagnosed.

**Shared ownership.** `conditions.py` owns clause scheduling and mode dispatch, the value evaluator owns recursive condition computation, and `template_core.py` owns binding scheduling, call mapping, matching and specificity. Representation-specific lookup and type descriptions remain adapters. The breadth tests instrument shared calls rather than relying solely on equal results. No concept-specific ordering algorithm was found.

**Failure scheduling.** The shared binder retains permitted dependent failures while adapters install pending placeholders, checks subsequent actual/default/extra slots, and rethrows before successful results escape. Tests cover reversed arguments, extra actuals, recovered expected types, defaults and specialization patterns. The additional call-argument counterexamples did not suppress independent errors.

**Validity versus execution.** Callable probes validate signatures and actual types while allowing runtime-only implementations to remain unevaluated. Selected schema validation and promoted body checks retain the non-alias hard barrier. Fixtures distinguish invalid dependent formation from independent definitions, nested ambiguity, unsupported operations, recursion and budgets. No unsupported negative fixture was needed to establish false guards.

**Selection and registration.** Guards filter before shared specificity. Disjoint identical patterns survive registration; overlapping viable patterns remain ambiguous at use. Canonically equivalent closed full heads are detected, while differing guards remain separately eligible. Registration-only binding bypasses selection of the family being registered and stages references; CREATE-dependent heads are deferred. The relevant fixtures passed.

**Identity and publication.** Canonical argument identities remain separate from authored use provenance. Tests verify equal identity for `C<2>` and `C<1+1>`, differing use origins, captured receiver bindings, and receiver-specific runtime edges. Rejected probes restore recorded collections and hooks, avoid concrete component allocation, and do not publish losing concept references. Accepted compile-time observer evidence is tested separately from runtime use edges.

**Parser compatibility.** Early canonicalization removes equivalent reference derivations before parent expansion; memoization distinguishes argument context. The unchanged public template examples completed, normalized tokens retained source positions, and both operator ambiguity and a deliberately ambiguous custom grammar remained errors.

## 3. Risks and next action

The finite fixture matrix does not prove every recursive combination or resource-limit interleaving. Final graph views, broader authored AST preservation and final documentation remain explicit Gate C work. No complete-suite result is inferred from focused checks.

The next action is to merge this independent GO with the other axis’s verdict at the same tuple, then proceed according to the merged Gate B result.
