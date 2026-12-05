# Square-bracket templates — STATE-AXIS REVIEW

**Review object:** Remediation round 2 of the square-bracket template switch, member `65d572a254986573e9a2ec04de70ec2a09b0f351..0513a12a17b341a88f3c9122886b7c6d92f31bed`. Controlling document: `dev-docs/SquareBracketTemplates-Implementation.md`, implementation checkpoint with acceptance pending, supplemented by the appended round-2 remediation plan and `TEMPLATES.md` compatibility explanation.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` HEAD `caeb8082abfa9cff43fd5003739ceace3f9fda8e`; member `garns` HEAD `0513a12a17b341a88f3c9122886b7c6d92f31bed`. Both HEADs matched at review start and end. Sources were read from the settled tree and through `git diff` against the round-1 revision.

**Date:** 2026-10-30

**Axis:** State: receiver identity, dependency preservation, selection side effects, speculative-state integrity and compatibility boundaries. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current re-verdict. Filed verbatim by the lane owner.

**Verdict: GO** — State P2-1 remains closed. No new findings were established in the round-2 range.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
| --- | --- | --- | --- |
| State P2-1 | Classify catalogue indexes using the dereferenced receiver while retaining dependency evidence. | Reran the original catalogue-alias/Text-key counterexample through both engines: no diagnostics. The direct/single/chained-alias regression method also passes. | Closed; closure preserved |

## Changed-range analysis

The implementation adds `reference_head` in `garns/frontend/templates.py:14–27` and calls it from both expression and reference resolution.

The helper first performs lexical lookup. For a bracketed head named `identity`, it checks whether the resolved binding denotes a selected component. Only that case selects the builtin identity constructor. Local indexable values and ordinary template families retain their lexical binding.

This restores the retained `identity[identity.R]` idiom that failed in the round-1 full suite, while preserving the local-value shadowing correction. The new documentation describes that compatibility rule, and the dual-engine regression method includes the existing full-suite source.

The catalogue correction, migration tool, grammar, CST, native runtime/table, parser and native-loader boundaries are unchanged. Report and verification filings are excluded noise under the review instructions.

This is a bounded continuation of the identity correction. No new architectural root cause was established.

## 0. Evidence base

Read or retraced:

- The original State finding and its closure requirements.
- The appended round-2 section of `dev-docs/SquareBracketTemplates-RemPlan.md`.
- The complete round-2 implementation, documentation and test diff.
- `garns/frontend/composition.py:13–27` for selected-component classification and projection.
- `garns/frontend/composition.py:54–112` for component creation, speculative-allocation rejection and cleanup.
- `garns/frontend/resolver.py:361–415` for lexical lookup and substitution evidence.
- The original authority, scope and canonical report requirements retained from the preceding reviews.

Executed independently with the permitted interpreter and `-B`:

| Check | Result |
| --- | --- |
| `tools/run_tests.py unit --pattern test_square_brackets.py` | 8 passed |
| `tools/run_tests.py unit --pattern test_square_bracket_migration.py` | 4 passed |
| `tools/run_tests.py unit --pattern test_concepts*.py` | 142 passed |
| Original catalogue-alias counterexample, both engines | No diagnostics |
| Selected component named `identity`, with `identity[identity.R]`, both engines | No diagnostics |
| Local list named `identity` inside `supports(identity[0]+1)`, both engines | No diagnostics |
| Ordinary template family named `identity`, both engines | No diagnostics |
| Alias named `identity` targeting a selected component, both engines | No diagnostics |
| Selection-state inspection after synthetic cases | Expected component counts; empty `checking` and `active_refs` |
| Diff of grammar/CST/native/parser/migrator files against round 1 | Empty |
| Start/end tuple verification | Exact requested tuple, unchanged |

Synthetic component cases selected two expected components when both `Data` and `Uses` were created. Catalogue, local-value and ordinary-family cases selected one. No additional component appeared in these bounded probes.

The lane owner reported that the round-1 full suite ran 781 tests and exposed the retained constructor case. The corrected round-2 full suite was still active when this report was completed; this report does not claim its result.

No files were modified, no builds or installs were performed, and no git mutations were made.

## Problem, requirement provenance, and scope

The original operator requested square-bracket templates while preserving supported frontend behavior, specialization, concepts and the shared Python/Rust grammar.

Round 1 correctly restored lexical indexing for local values named `identity`, but its full regression run demonstrated that removing both old shortcuts also removed an existing supported constructor/component idiom. Restoring that idiom is justified by concrete baseline compatibility evidence, rather than by a new feature preference.

The round-2 remedy remains localized to the two semantic receiver-entry paths, their shared helper, documentation and regression coverage. It adds no infrastructure prerequisite, database behavior, compile-time indexing capability or elaboration feature. The original grammar feasibility and scope conclusions remain applicable.

No unauthorized expansion or unsupported prerequisite was established.

## 2. Invariant analysis

**Catalogue alias transparency:** The original State counterexample remains fixed through both parser engines. The round-2 helper does not change catalogue classification or its dependency union.

**Lexical receiver identity:** The helper preserves local list indexing and ordinary family application. The selected-component exception restores the documented builtin constructor case, including a selected component reached through an alias.

**Selection side effects:** The helper’s classification uses the existing dereference and selected-component services. Inspection confirmed that speculative creation remains guarded by `E_SPECULATIVE_CREATION`. Bounded synthetic runs produced expected component counts and left no active resolution/checking frames.

**Dependency and speculative-state integrity:** The helper returns the lexical reference unchanged outside the selected-component constructor exception. Constructor arguments still pass through ordinary resolution. All 142 concept tests passed, including the existing dependency, candidate-rejection and speculative-isolation coverage.

**Both semantic paths:** Expression resolution and reference resolution call the same helper, avoiding a divergent identity policy between those entry paths.

**Migration and persistent compatibility boundaries:** The migration tool, schema, parser cache, native loader, grammar and generated table are unchanged. Their preceding review analysis remains applicable; the migration regression selection still passes.

## 3. Risks and next action

This focused GO does not substitute for the active corrected full-suite result. The round-1 escape demonstrates why that final gate remains necessary.

Live database behavior, compile-time indexing and disclosed baseline application debt remain outside this correction.

The next action is for the lane owner to combine both independent round-2 re-verdicts with the final corrected verification evidence before recording acceptance.
