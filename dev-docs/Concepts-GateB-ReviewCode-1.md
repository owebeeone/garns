# Concepts Gate B — Code-AXIS REVIEW

**Review object:** Concepts Gate B integration and failure boundaries, `31b22dbb0929850cdae342ad6c7bdce14add118d..fe0f9f3f6d0d9f853f04a3c946acea459edca84a`; remediation round 1. Controlling `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md` remain DRAFT.
**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `e5a037b8442ca07c16b494bfd03ad6e4dfd9c4f8`; member at `fe0f9f3f6d0d9f853f04a3c946acea459edca84a`. Sources were read from the committed working tree and compared with previously reviewed member `9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf`. Start and end tuples matched. Only the two authorized round-1 review prompts were untracked.
**Date:** 29 October 2026.
**Axis:** Code plus Surface: shared ownership, call graphs, interface compatibility and all-kind integration. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: GO** — zero new findings. The prior Code GO remains valid against the corrected tuple within Gate B scope.

---

## 0. Evidence base

This review continues the same Code reviewer context. The original cold public-surface inspection and broader source review are recorded in `Concepts-GateB-ReviewCode.md`; that report was reread. No current peer report was read.

Additional inputs:

- `Concepts-GateB-PromptCode-1.md`, including exact tuple, remediation mandate and command restrictions.
- `Concepts-GateB-RemPlan-1.md`, including the prior State finding’s disposition, required counterexamples and editable-component boundary.
- Complete source/test diff `9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf..fe0f9f3f6d0d9f853f04a3c946acea459edca84a`.
- `garns/frontend/semantics.py:494–562`: complete promoted signature/actual scheduling before call mapping and compatibility checks.
- `garns/frontend/creation_conditions.py:62–71,136–241`: captured dependence, complete candidate signature scheduling, mapping and pending-result propagation.
- `garns/frontend/resolver.py:750–765`: existing declaration-type resolution and owner-frame cleanup.
- `garns/frontend/substitution_context.py:1–108`: existing rejection permission, body boundary and typed lookup bridge.
- New regression assertions at `tests/test_concepts_boundaries.py:91–150` and `tests/test_concepts_candidate_boundaries.py:438–492`.

Independent runs on the corrected tuple:

| Command pattern | Result |
|---|---|
| `test_concepts*.py` | 120 passed, 88.646 seconds |
| `test_template_acceptance.py` | 12 passed, 11.321 seconds |
| `test_call_binding.py` | 2 passed |
| `test_argument_scheduling.py` | 4 passed |

All used the permitted `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern …` invocation.

Additional in-memory probes exercised both standalone creation and selected-world analysis:

- A valid reordered named call to a predicate whose body is `Unknown`: succeeds without evaluating the body.
- A dependent first signature type followed by independent malformed actual `1+"x"`: remains a hard operand diagnostic in both routes, with no standalone candidate rejection.
- A dependent signature-only failure with otherwise valid arguments: retains legitimate fallback.
- An independent missing member in a function’s return type, alongside an actual mismatch: remains hard in both routes, with no standalone candidate rejection.

No review files, source files or Git state were changed. The reported initial full-suite result of 680 passed and one skipped was not used to certify this correction.

## Problem, requirement provenance, and scope

The operator-authorized outcome remains concepts and guards across all supported template families and entry paths, using shared evaluation, binding, failure classification and selection.

The remediation addresses a concrete failure of that outcome: an early dependent call mismatch could end validity checking before a later independent malformed parameter or return type was validated. The normative immediate-substitution contract requires such independent definition errors to remain hard. This necessity follows from the selected semantics, rather than from the remediation plan alone.

The correction stays within the two affected validity adapters and focused tests. It reuses existing `bind_formals`, call mapping, type resolution and typed failure services. No new shared interface, dependency, interpreter, selection policy or runtime body execution is introduced.

The localized scheduling correction is sufficient; no parser, infrastructure or graph API change is required. Public grammar, guard placement, defaults and CLI shape remain unchanged. External dependencies remain reference-only. No unauthorized expansion or unsupported prerequisite was established.

## 1. Prior-finding closure table

| Prior item | Verification on corrected tuple | Code-axis disposition |
|---|---|---|
| Original Code report: GO, no findings | Reviewed all changed source ranges and ran expanded concepts and template compatibility suites | Prior GO retained |
| State P2-1, as supplied through the merged remediation plan | Positional/reordered named mismatches, malformed later formal/return types, mapping/arity controls and dependent-first signature cases are covered by passing regressions; additional independent probes preserve hard errors and legitimate fallback | Repair independently supported; formal originating-finding closure remains with the State reviewer |

No new findings were established.

## 2. Invariant analysis

### Changed-range analysis

`semantics.py` now builds signature and actual-validation slots before mapping or comparing arguments. The existing shared scheduler retains permitted dependent failures while subsequent independent slots are checked. Expected formal types are reused for compatibility checking. Normal calls outside supports retain their existing path.

`creation_conditions.py` now validates every needed formal type and declared return type before dependent actual errors or mapping/mismatch failures escape. Signature formation uses the existing shared scheduler and typed lookup bridge. Its environment adjustment carries the receiver’s causal evidence into captured bindings; fixed independent references retain their own classification. Pending signature or actual types remain pending.

The shared scheduler, matcher, specificity algorithm, condition evaluator, substitution permission service, parser and public syntax contract did not change. The correction adds calls into existing owners rather than replacing them with an adapter-specific scheduling algorithm.

### Attacks and results

**Independent errors after dependent failures.** The new fixtures exercise malformed later formals and return types, including dependent earlier signature formation. These remain hard, including selected-world analysis where whole-file definition checking cannot supply the result accidentally. The independent malformed-actual probe also remains hard.

**Argument names and arity.** Signature validation now occurs before mapping errors can terminate checking. Correct signatures still allow dependent receiver-specific mapping/mismatch rejection. Fixed-target arity remains hard; unrelated dependent arguments do not provide permission.

**Noncomputing validity.** A valid call with an invalid runtime predicate body still succeeds as a signature probe. The correction does not execute that body to obtain validity.

**Pending and causal behavior.** Dependent signature-only failures retain fallback, while independent missing return-type members stay hard. Recovery does not turn pending types into successful concrete types.

**Shared ownership and prior integration.** All 120 concepts tests passed, including the existing fourteen-kind breadth, shared-call instrumentation, selection, identity, isolation, observer and CLI fixtures. The unchanged public-template compatibility suite also passed. No change invalidating the earlier parser, registration or public-surface analysis was found.

## 3. Risks and next action

Focused passing tests do not certify the corrected complete unit suite or final Gate C acceptance. Final graph exposure, broader authored AST preservation and final language documentation remain outside this verdict.

The next action is to merge this GO with the independent State re-verdict at the same exact tuple.
