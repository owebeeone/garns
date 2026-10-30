# Square-bracket template switch — CODE-AXIS RE-REVIEW, ROUND 1

**Review object:** Corrected square-bracket implementation at member `65d572a254986573e9a2ec04de70ec2a09b0f351`, controlled by `dev-docs/SquareBracketTemplates-Implementation.md` at that revision. Remediation range: `45a74c1e107a85ecc2ff3912ee19808ae5171afe..65d572a254986573e9a2ec04de70ec2a09b0f351`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` HEAD `688a9a9a57fdd68ddeef2b3f453c3fd3a3eb3c25`; member HEAD `65d572a254986573e9a2ec04de70ec2a09b0f351`. Both verified at start and end. Sources were inspected from the pinned checkout and with read-only Git diffs.

**Date:** 2026-10-30

**Axis:** Code — architecture, interfaces, call graphs and compatibility reality, including the previously assigned syntax Surface mandate. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current re-verdict. Filed verbatim by the lane owner.

**Verdict: GO** — both prior Code P2 findings are closed. No new findings were established in the remediation range. This is the Code-axis verdict, not authorization to bypass remaining aggregate verification.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| P2-1 | Remove both spelling-based `identity` shortcuts; use lexical lookup before receiver dispatch. | Re-ran the original local `identity:list[Integer]` indexing counterexample in Python and native: both produce no diagnostics. The `supports(identity[0]+1)` variant also passes. The focused test verifies positive builtin `identity[Rows]` behavior in both engines. Both shortcut sites are removed. | Closed |
| P2-2 | Exclude comments from migration header lookaround while preserving original offsets and bytes. | Re-ran the exact original `module F// comment\n<type T> {}` counterexample. Output is exactly `module F// comment\n[type T] {}`, which parses in both engines. Also verified the same conversion through a Python fixture string. Expanded regression cases cover comments between header tokens, misleading delimiters inside comments, specialization headers and recipe headers. | Closed |

## Changed-range analysis

The implementation changes are confined to:

- `garns/frontend/semantics.py`: lexical lookup replaces the intrinsic-name bypass; catalogue key classification uses a dereferenced receiver; indexing preserves the original and resolved receiver dependency causes.
- `garns/frontend/templates.py`: lexical lookup replaces the second intrinsic-name bypass.
- `tools/migrate_square_brackets.py`: comment tokens are excluded from the sequence used for positional header recognition.
- Focused bracket and migration regression tests.

The remaining changed files are review/evidence documents and the controlling document's remediation status. Inspection confirms no changes in the grammar, CST helpers/schema publisher, generated native table or native parser implementation.

The catalogue correction is explicitly mapped to the prior State finding in the legitimate merged remediation plan. Its changed call path was inspected independently; direct, single-alias and chained-alias catalogue regressions pass in both engines.

These are bounded corrections within the existing receiver-dispatch and migration design. No new architectural root cause or implementation outside the remediation dispositions was established. This is remediation round 1.

## 0. Evidence base

Retained the original review's cold reading of `README.md`, `TEMPLATES.md`, applicable repository instructions, canonical CST contract and original operator scope.

For this round, read:

- `dev-docs/SquareBracketTemplates-RemPlan.md`, including both axes' prior dispositions.
- Updated `dev-docs/SquareBracketTemplates-Implementation.md`.
- The prior Code report and canonical re-verdict requirements.
- The complete remediation implementation/test diff and changed-file inventory.

Relevant inspected locations include `garns/frontend/semantics.py:123–156`, `garns/frontend/templates.py:109–119`, and `tools/migrate_square_brackets.py:18–32`.

All commands ran from `D:/projects/limbo/garns-wz/garns` using the authorized interpreter with `-B`:

| Focused command | Result |
|---|---|
| `tools/run_tests.py unit --pattern test_square_brackets.py` | 8 passed |
| `tools/run_tests.py unit --pattern test_square_bracket_migration.py` | 4 passed |
| `tools/run_tests.py unit --pattern test_protocols.py` | 22 passed |
| `tools/run_tests.py unit --pattern test_generic_declarations.py` | 30 passed |
| `tools/run_tests.py unit --pattern test_concepts*.py` | 142 passed |

Independently ran bounded inline probes reproducing both original Code failures and the Python fixture migration variant. All passed on the corrected tree.

The owner reported that the preceding tuple's full unit run completed with 778 tests and one existing Windows privilege skip. That result is historical evidence, not a corrected-tree full-suite result. The corrected full suite was still running when this re-review concluded.

No source files were modified, builds or installations performed, or Git mutations issued. No current State re-verdict was read.

## Problem, requirement provenance, and scope

The original operator selected square brackets after rejecting the previous application spelling and requested coordinated parser, semantic consumer, documentation, fixture and public-example migration. The required behavior includes specialization/concepts, the shared Python/Rust grammar, lexical receiver lookup and retained runtime indexing.

The remediation directly restores two requirements that the original implementation violated: local receiver shadowing and conversion of valid comment-separated formal headers. The catalogue correction similarly restores existing key behavior through aliases. None introduces a new feature, infrastructure prerequisite, dependency or scope expansion.

The original feasibility evidence remains applicable: a shared neutral bracket production addresses the application/index grammar overlap. These corrections operate within its existing semantic dispatch rather than replacing that design. Grammar and native-table bytes remain unchanged.

Database behavior, compile-time indexing and new elaboration/variadic features remain deferred. Other clones remain outside the reviewed implementation boundary. No new authority gap was identified.

## 1. Findings

None. Prior Code findings P2-1 and P2-2 are closed by original-counterexample verification and passing regression tests.

## 2. Invariant analysis

- **Lexical receiver selection:** Both affected resolver paths now look up the authored receiver. Local `identity` indexing and its validity-probe variant pass; builtin identity application remains functional.
- **Catalogue compatibility:** Classification uses the resolved receiver category. Direct and aliased Text-key catalogue access passes, while existing invalid Text list indexing remains rejected.
- **Dependency preservation:** The index result combines original receiver, resolved receiver, element and index substitution causes. The correction does not replace the original receiver observation.
- **Migration trivia:** Comments no longer disturb header lookbehind. Source offsets still drive edits, preserving comment bytes. Original and expanded comment cases pass in both engines.
- **Generic/concept compatibility:** All 172 selected generic and concepts methods pass after the shared lookup changes.
- **Surface and native contracts:** No command shape, default, syntax spelling, CST schema or native grammar boundary changed during remediation.

## 3. Risks and next action

The corrected full unit run and aggregate acceptance remain the lane owner's integration responsibilities. The historical 201-file parser parity evidence remains relevant because parser/table bytes did not change; corrected semantic verification must use the corrected tuple. TenantMind's disclosed baseline constant-evaluation failure remains outside these closed findings.

Next action: combine this GO with the independent State re-verdict and completed corrected-tree verification before recording acceptance or propagating the checkpoint into other lanes.
