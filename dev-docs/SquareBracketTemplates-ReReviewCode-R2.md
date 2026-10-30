# Square-bracket template switch — CODE-AXIS RE-REVIEW, ROUND 2

**Review object:** Square-bracket implementation at member `0513a12a17b341a88f3c9122886b7c6d92f31bed`. Remediation range: `65d572a254986573e9a2ec04de70ec2a09b0f351..0513a12a17b341a88f3c9122886b7c6d92f31bed`. Controlling document: `dev-docs/SquareBracketTemplates-Implementation.md`; disposition: round-2 section of `dev-docs/SquareBracketTemplates-RemPlan.md`.

**Baseline:** Workspace HEAD `caeb8082abfa9cff43fd5003739ceace3f9fda8e`; member HEAD `0513a12a17b341a88f3c9122886b7c6d92f31bed`. Both verified at start and end. Sources were inspected from the pinned checkout and through read-only Git diffs.

**Date:** 2026-10-30

**Axis:** Code — architecture, interfaces, call graphs and compatibility reality, retaining the syntax Surface mandate. Independent, adversarial, read-only. Nothing here relies on the current State re-verdict. Filed verbatim by the lane owner.

**Verdict: GO** — both prior Code findings are closed on this tuple, including the retained constructor compatibility regression exposed after round 1. No new findings were established. Aggregate acceptance still requires the other axis and completed final verification.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| P2-1 | Resolve lexical bindings first; preserve ordinary values/families; retain builtin constructor interpretation when bracketed `identity` resolves to a selected component. | Re-ran original local list indexing, its `supports` variant, ordinary builtin identity application, and the existing `identity[identity.R]` selected-component case in both engines. All pass. Additional family, component-alias, invalid-index and unbracketed-local probes pass their expected outcomes. | Closed |
| P2-2 | Ignore comment trivia in migration header lookaround while preserving source bytes. | Re-ran the exact original comment-separated header counterexample; conversion is exact and parses in both engines. All four migration methods pass. Migrator implementation is unchanged this round. | Closed |

## Changed-range analysis

A shared `reference_head` helper in `garns/frontend/templates.py:14–27` now performs lexical lookup first. Only a bracketed head named `identity` whose resolved binding satisfies the existing selected-component predicate receives the retained builtin constructor interpretation. Both reference resolution and expression resolution use this helper.

The change also adds:

- A dual-engine regression for the existing selected-component constructor idiom.
- A `TEMPLATES.md` explanation distinguishing that compatibility case from local value indexing.
- Remediation and verification records.

No grammar, native runtime/table, CST/schema, catalogue-index correction or migrator implementation changed.

This is a bounded continuation of P2-1: round 1 restored local shadowing but removed a retained constructor idiom. The new helper reconciles those categories using existing resolution and selected-component services. No new architectural root cause was established. This is the second and final allowed remediation round.

## 0. Evidence base

Read the complete round-2 remediation disposition, changed documentation, implementation/test diff, existing `test_identity_identifier_does_not_capture_instance`, and relevant lookup/selected-component code.

Inspected:

- `garns/frontend/templates.py`: shared helper and reference-head call site.
- `garns/frontend/semantics.py`: expression-head call site.
- `garns/frontend/composition.py:13–18`: selected-component classification.
- `tests/test_frontend.py:216–218`: existing compatibility cases.
- Expanded bracket regression and unchanged migration regression.

Authorized focused commands ran from `D:/projects/limbo/garns-wz/garns` using `../.venv/Scripts/python.exe -B`:

| Command | Result |
|---|---|
| `tools/run_tests.py unit --pattern test_square_brackets.py` | 8 passed |
| `tools/run_tests.py unit --pattern test_square_bracket_migration.py` | 4 passed |
| `tools/run_tests.py unit --pattern test_generic_declarations.py` | 30 passed |
| `tools/run_tests.py unit --pattern test_protocols.py` | 22 passed |

Independent inline probes exercised both engines:

- Original local `identity:list[Integer]` indexing.
- `supports(identity[0]+1)`.
- Builtin `identity[R]`.
- Selected component named `identity`, with `identity[identity.R]`.
- Ordinary template family named `identity`.
- Alias named `identity` targeting a selected component.
- Invalid Text index on a local list named `identity`.
- Unbracketed Integer local named `identity`.

The first six positive cases and the unbracketed local produced no diagnostics; the invalid list index produced `E_INDEX_TYPE`. The original migration counterexample converted exactly and parsed in both engines.

The owner reported that round 1's full run exposed the existing selected-component failure and that all 35 frontend methods pass after this correction. These are supplied results, distinguished from independently executed checks. The new full unit run remained active when this report concluded.

No implementation files were modified, builds or installations performed, or Git mutations issued. No current-round State re-verdict was read.

## Problem, requirement provenance, and scope

The original operator requested the square-bracket switch while retaining supported frontend behavior, including template families, concepts, indexing and the shared Python/Rust grammar.

The round-2 correction addresses a demonstrated compatibility regression in an existing test. It restores the selected-component constructor idiom without reinstating the original spelling-only override of local list values. Its necessity follows from the retained behavior requirement and concrete failing full-suite case, rather than a new implementation preference.

The shared helper and documentation remain within the authorized semantic-consumer and syntax-documentation scope. No infrastructure prerequisite, dependency, database behavior or elaboration/variadic feature was added. Other clones remain outside this review.

## 1. Findings

None. P2-1 and P2-2 are closed on the reviewed tuple.

## 2. Invariant analysis

- **Lexical values:** Local indexable values retain indexing, including under `supports`; invalid key types remain rejected.
- **Ordinary families:** A template family named `identity` retains its lexical binding and resolves normally.
- **Retained constructor compatibility:** A selected component named `identity`, including through an alias, does not capture the outer builtin constructor.
- **Unbracketed lookup:** A local named `identity` remains an ordinary lexical reference.
- **Shared behavior:** Both semantic paths use the same category decision. The focused generic and protocol gates pass.
- **Prior corrections:** Comment-preserving migration and catalogue-alias regression coverage remain passing.
- **Parser/native boundary:** Grammar, table, schema and native runtime bytes are unchanged this round.

## 3. Risks and next action

Round 1 demonstrated that focused passing tests did not establish complete compatibility. The final full unit result therefore remains necessary integration evidence; this report does not substitute for it.

Next action: combine this GO with the independent State re-verdict and completed corrected-tree verification before recording aggregate acceptance or propagating the checkpoint into other lanes.
