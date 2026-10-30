# Square-bracket templates — STATE-AXIS REVIEW

**Review object:** Remediation round 1 of the square-bracket template switch, member `45a74c1e107a85ecc2ff3912ee19808ae5171afe..65d572a254986573e9a2ec04de70ec2a09b0f351`. Controlling document: `dev-docs/SquareBracketTemplates-Implementation.md`, implementation checkpoint with independent acceptance pending, 2026-10-30.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` HEAD `688a9a9a57fdd68ddeef2b3f453c3fd3a3eb3c25`; member `garns` HEAD `65d572a254986573e9a2ec04de70ec2a09b0f351`. Both HEADs matched at review start and end. Sources were read from the settled working tree and through `git diff` against the previously reviewed member revision.

**Date:** 2026-10-30

**Axis:** State: receiver and value identity, dependency preservation, speculative-state integrity, noncomputing validity probes and compatibility boundaries. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current re-verdict. Filed verbatim by the lane owner.

**Verdict: GO** — State P2-1 is closed. No new findings were established in the remediation range.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
| --- | --- | --- | --- |
| State P2-1 | Classify catalogue indexes using the dereferenced receiver while retaining original and resolved dependency causes. | Reran the original `C["x"].id` catalogue-alias counterexample through both Python and native parsing: no diagnostics. Direct, single-alias and chained-alias regression cases pass. Text list indexes still produce `E_INDEX_TYPE`. | Closed |

## Changed-range analysis

The implementation changes are localized:

- `garns/frontend/semantics.py:123–156` removes the spelling-based `identity` lookup bypass, obtains a dereferenced receiver before bracket dispatch, uses that receiver for the catalogue exemption and includes its substitution causes in index errors/results.
- `garns/frontend/templates.py:111–117` removes the corresponding `identity` spelling bypass from reference resolution.
- `tools/migrate_square_brackets.py:18–20` excludes comment tokens from significant-token lookaround while retaining source offsets for edits.
- Bracket and migration tests add the reported counterexamples and controls.
- The controlling document records remediation and evidence status. Review documents and inventory filing outputs are excluded implementation noise as authorized.

These changes match the remediation dispositions. The original authored reference remains available for observations and element resolution; the resolved receiver augments classification and dependency evidence rather than replacing that reference.

No grammar, generated table, CST, parser-cache or native-loader changes appear in this range. No new architectural root cause was established.

## 0. Evidence base

Read or retraced:

- The original complete State review and its P2-1 reproduction and closure requirements.
- `dev-docs/SquareBracketTemplates-RemPlan.md`.
- The updated controlling implementation document.
- The canonical review prompt/report template, including remediation closure-table and changed-range requirements.
- The complete focused implementation/test diff from `45a74c1` to `65d572a`.
- The offline migration implementation.
- The unchanged original authority and scope evidence retained from the first review: repository instructions, `TEMPLATES.md`, the CST contract and historical feasibility probe.

Executed independently with the permitted interpreter and `-B`:

| Check | Result |
| --- | --- |
| `tools/run_tests.py unit --pattern test_square_brackets.py` | 8 passed |
| `tools/run_tests.py unit --pattern test_square_bracket_migration.py` | 4 passed |
| `tools/run_tests.py unit --pattern test_protocols.py` | 22 passed |
| `tools/run_tests.py unit --pattern test_concepts*.py` | 142 passed |
| Original catalogue-alias counterexample, Python engine | No diagnostics |
| Original catalogue-alias counterexample, native engine | No diagnostics |
| `supports(xs["bad"])`, both engines | `E_INDEX_TYPE` |
| `supports(xs[1/0])`, both engines | No diagnostics; no division execution |
| Local `identity:list[Integer]` used in `supports(identity[0]+1)`, both engines | No diagnostics |
| Diff of grammar, native table, parser, native loader and CST against prior review | Empty |
| Start/end member and workspace HEAD checks | Exact requested tuple, unchanged |

The bracket regression selection independently exercised direct, single-alias and chained-alias Text catalogue keys through both engines, local `identity` shadowing and positive builtin `identity[Rows]` application.

No files were modified, no builds or installs were performed, and no git mutations were made.

## Problem, requirement provenance, and scope

The original operator requested square-bracket template syntax after rejecting the double-colon spelling, together with preserved specialization/concepts, a shared Python/Rust grammar, documentation migration and public-example verification.

The first State review demonstrated a concrete regression: a valid Text-key catalogue lookup failed after introducing an otherwise transparent alias. The original baseline accepted it. Correcting receiver classification is therefore necessary to preserve the requested semantic behavior.

The remediation remains within the authorized semantic-consumer, migration-tool and test components. It uses a localized correction and adds no infrastructure prerequisite, database behavior, compile-time indexing capability or new elaboration feature. The comment and identity corrections also address existing requirements to preserve source trivia and perform receiver-based lexical dispatch.

No new scope amendment or unsupported prerequisite was introduced. The prior feasibility evidence for the shared bracket grammar remains applicable because this remediation does not change the grammar or parsing architecture.

## 2. Invariant analysis

**Catalogue alias transparency:** The original failing source now resolves without diagnostics through both engines. Direct, single-alias and chained-alias catalogue accesses agree. List indexing retains its Integer restriction.

**Dependency preservation:** Index validation now incorporates both original-reference and dereferenced-receiver substitution evidence. Successful index results combine original, resolved receiver, element and index causes. The correction retains the authored reference for existing observation and element-resolution paths.

**Lexical identity:** Removing the two spelling bypasses allows local values named `identity` to select indexing. Positive builtin identity application still passes. Both expression and reference-resolution paths were changed consistently.

**Noncomputing validity and speculative isolation:** Division-by-zero index operands still pass `supports` without execution. All 142 concept tests pass, including existing independent-error, candidate-rejection, recursion and speculative-state checks.

**Migration integrity:** Significant-token header recognition now skips comments without deleting their bytes. The four migration methods pass, including comment-separated headers and misleading delimiter text inside comments. This remains an offline operation.

**Schema, native boundary and parity:** The relevant grammar, generated table, CST and parser/native-loader files are unchanged from the first review. The prior schema/cache and native-failure-boundary analysis therefore remains applicable. Both engines independently pass the corrected semantic counterexample.

## 3. Risks and next action

The corrected full-unit and public semantic reruns were still in progress when this report was completed; this report does not claim their results. The focused remediation and concept checks above passed independently.

Live database behavior, compile-time indexing and the disclosed TenantMind baseline failure remain outside this correction.

The next action is for the lane owner to merge both independent re-verdicts with the final verification evidence before recording acceptance.
