# Concepts Gate C — STATE-AXIS REVIEW

**Review object:** Concepts Gate C plus authorized native LALR integration at member `cddc7a4e889baee08482892bda792a179fe7e2c9`; controlling `dev-docs/Concepts-DRAFT.md`, with syntax amendments recorded in the Gate C brief and CST contract. Final acceptance candidate, 29 October 2026.  
**Baseline:** GARNS `D:/projects/limbo/garns-wz/garns` at `cddc7a4e889baee08482892bda792a179fe7e2c9`; workspace `D:/projects/limbo/garns-wz` at `cfdc7c8bf2c83e8f3af28527de6ca182dfc07512`. Reviewed tracked working-tree sources, checked against Git diff `fe0f9f3f6d0d9f853f04a3c946acea459edca84a..cddc7a4e889baee08482892bda792a179fe7e2c9`. Both SHAs verified at start and end; neither moved.  
**Date:** 29 October 2026  
**Axis:** State transitions, speculative isolation, recovery, parser failure boundaries, caches and concurrent reuse. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings established.

---

## 0. Evidence base

Read the workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and `C:/Users/gianni/.codex/skills/review-loop/SKILL.md`.

Read the controlling material:

- `Concepts-GateC-ReviewBrief.md`: original authority, scope amendments, required invariants, migration and evidence limits.
- `Concepts-DRAFT.md`: condition modes, pending states, selection, failure boundaries, isolation and identity.
- `Concepts-ImplementationPlan-DRAFT.md`: implementation boundaries, A1–D7 minimum cases and F breadth obligations.
- `Concepts-Coverage.md`: minimum-case mapping, cross-route evidence and outstanding Gate C obligations.
- `Concepts-GateB-Verdict.md`: accepted baseline and callable-signature remediation.
- `ExpressionValues-DRAFT.md`: shared value identity, argument validation and immediate-substitution boundaries.
- `LALR-CST-Contract.md`, `LALR-Corpus-Migration-Audit.md`, `Concepts-CorpusBaselineFindings.md`, `README.md` and `native/parser/README.md`.

Inspected the changed-file inventory and relevant implementation:

- `garns/parser.py:50–228`: table cache, parser dispatch, document depth check and worker reporting.
- `garns/native_parser.py:34–80`: locked initialization, compatibility validation and typed exception translation.
- `native/parser/src/runtime.rs` and `src/lib.rs`: immutable parser ownership, Unicode positions, reductions, depth handling, conversion and GIL release.
- `tools/generate_native_parser.py`: deterministic export, scoped Lark patch, fingerprint and atomic artifact replacement.
- `garns/frontend/substitution_context.py`: effect journal, candidate tokens, body barriers and expansion guards.
- `garns/frontend/concepts.py:20–238`, `conditions.py`, `creation_conditions.py`, `creation_selection.py` and `creation_probe.py`: guard evaluation, candidate scheduling, publication and cleanup.
- `garns/values/evaluator.py`: flat Boolean evaluation and deferred independent-subtree validation.
- `garns/resolved_graph/api.py` and relevant adapter sections: requirement environments, concept values, readonly syntax and selected identities.
- Relevant acceptance, boundary, graph and native tests, including the explicit A1–D7/F mapping.

Executed independently, using `../.venv/Scripts/python.exe -B`:

| Command | Result |
|---|---|
| `tools/run_tests.py unit --pattern 'test_concepts*.py'` | 142 passed |
| `tools/run_tests.py unit --pattern 'test_native*.py'` | 31 passed |
| `-m unittest discover -s native/parser/tests -v` | 7 passed |
| `tools/run_tests.py unit --pattern test_public_inventory.py` | 17 passed |
| `tools/run_tests.py unit --pattern test_postgresql_probe.py` | 15 passed |

The native generation suite exercised cross-process reproducibility and the nonwriting artifact drift check. Its safety suite executed deadline-limited child processes for large flat chains, nested depth, malformed input and diagnostic parity.

Additional independent probes:

1. Compared complete Python/native documents and failure outcomes for valid input, Unicode/CRLF input, Boolean precedence, excessive grouping and malformed syntax. Reused the native parser for 120 mixed requests across eight threads; every result matched the corresponding Python outcome.
2. Loaded the pre-concepts Python package directly from Git at `bf9ed9e38095b09e8f1bfe5212999525c95f14ae` through an in-memory importer. The TenantMind-style runtime-host argument reproduced `E_CONSTANT_RUNTIME` on both baseline and current source. Baseline location was line 2, column 62; current application-marker syntax moved it to column 64. An initial equality assertion intentionally exposed that source-position difference; the diagnostic class and source cause agree.
3. Compared both TacticalRMM evidence scripts with their pre-concepts Git blobs. Their bytes are unchanged, with actual SHA-256 values `d85fa221a208102da9a2763914ee9643e68032f752d9ce90ead4dcb38bf861f7` and `9fba484c45d00eb6dfd6e3676d1ca8cc2ce7afe47a5051603ac990ff82aaf0af`.

The lane owner separately reported the final settled full-unit result: 754 passed, one existing Windows symlink-privilege skip, 107.515 seconds. This is attributed evidence, not an independent full-suite run by this reviewer.

Final status inspection showed no tracked changes. Only the two authorized Gate C prompt files and excluded `ScopedTemplateExtensions-DRAFT.md` were untracked. No source edits, builds, installations or Git mutations were performed.

## Problem, requirement provenance, and scope

The requested outcome is completion of concepts through Gate C, including trustworthy graph exposure and preservation of shared binding, selection, value, identity and failure semantics.

The Gate C brief records a concrete parser problem: a roughly 94 KB source took approximately 35 seconds under Earley and exceeded the existing worker deadline. It also records explicit operator authorization for efficient LALR grammar work, syntax changes, Rust and bridge experiments, production native integration with Python fallback, removal of the byte cap, and subsequent Gate C review. Native integration therefore has direct authority; it is not justified merely by a generated plan or prior GO.

The implemented response addresses that problem through one grammar and direct CST consumers. The existing Python route remains supported. The recorded Python LALR timings establish that deterministic grammar factoring itself was viable; Rust is an explicitly authorized additional component, rather than an unsupported prerequisite asserted necessary to make concepts possible. Retaining original selector words and named-argument spelling after factoring also demonstrates consideration of localized grammar remedies.

The changed components fit the authorized boundary: parser/native runtime and build component, both resolver routes, shared values, graph/probe/audit consumers, tests, current documentation and audited corpus syntax migration. External projects and database services remain reference-only. No new live-database dependency or lowering architecture was introduced.

The minimum contract was assessed by its named cases: Boolean identity and mode distinctions; pending-to-bound checks; independent sibling validation; nested failure barriers; probe rollback; family/local selection; wrapper parity; recursion; captures; receiver identity; canonical identity and provenance; and the all-kind, both-route breadth matrix. Aggregate counts alone were not treated as proof.

The TenantMind and TacticalRMM shortcomings are independently corroborated baseline debt. They do not establish strict full-corpus GO, and they do not demonstrate an introduced regression. No blocking authorization or necessity gap was identified.

## 2. Invariant analysis

**Speculation cannot invent accepted state.** The promoted route journals list lengths, collection contents and publication hooks, restoring them in `finally` paths. Candidate tokens distinguish causal dependence from unrelated errors. The candidate route buffers references and commits them through the enclosing probe rather than publishing rejected inner work directly. The B9 and nested-rejection tests passed, including cache, observer, allocation and ordinary-later-use controls.

**Pending, false and hard failure remain distinct.** Explicit condition modes share the value evaluator. Pending conditions retain obligations; false guards exclude candidates; unsupported operations, recursion limits, ambiguity and selected-body failures remain hard. The boundary suites passed direct, named and alias forms, including later independent argument/default/signature errors after an earlier dependent rejection.

**Selection is irreversible after entering the selected body.** Body contexts mask outer substitution permission. Selected false concept results do not retry a primary. Family admission and candidate-local guards use separate environments, and eligibility precedes specificity. The selected-specialization graph tests preserved primary-family arguments while exposing the selected local guard.

**Identity follows bindings and receivers.** Canonically equivalent arguments retain equal applied identity while authored occurrences retain distinct provenance. Captured/defaulted arguments and same-named receiver members remain instance-specific. D6/D7 and graph fixtures passed without merging instances by display spelling.

**Native errors cannot become Python success.** Compatibility checks happen before parsing. Only `NativeUnavailable` permits automatic fallback; native syntax, depth and internal errors propagate through their respective channels. Boundary tests explicitly verified that fallback was not called after those failures.

**A failed parse cannot poison later reuse.** Native parsing keeps stacks, values, source positions and statistics local to each call; shared tables and regexes are immutable. The mixed concurrent reuse probe alternated successful documents, syntax errors and depth failures without observable contamination.

**Depth and source accounting remain bounded and truthful.** Native reductions bound retained tree depth before recursive Python conversion and destruction. Over-budget payloads are discarded while recognition continues, preserving syntax-error priority. Flat Boolean chains remain shallow. Installed-native safety and parity tests passed, including Unicode character offsets and CRLF positions.

**Cache interruption loses work rather than manufacturing progress.** Python cache names incorporate grammar, parser options, Lark version and Python version. Cache and generated-artifact writes use temporary files followed by replacement; unreadable common cache failures rebuild the parser. Native loading validates API, depth metadata, table format, grammar fingerprint and generator version before use. No persistent semantic-success cache or database transition was introduced. Crash/kill testing of filesystem writes was not performed; the ordering assessment is from code inspection.

**Graph reads preserve analysis state in the exercised cases.** Concept-value reads use speculative rollback, requirement views preserve binding environments, and syntax is recursively exposed through readonly mappings and tuples. Graph tests checked unchanged input documents, stable resolver state, unvisited short-circuit syntax, receiver-specific links and visitor separation from runtime calls.

## 3. Risks and next action

This verdict covers the specified Windows candidate and inspected state boundaries. It does not certify untested-platform wheel availability, strict full-corpus success, live database behavior or future alias/migration features.

The next action is for the lane owner to merge the two independent reports and file the settled Gate C verdict with the final unit evidence and explicit corpus limitations.
