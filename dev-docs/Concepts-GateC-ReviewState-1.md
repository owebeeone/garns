# Concepts Gate C remediation round 1 — STATE-AXIS REVIEW

**Review object:** Concepts Gate C plus authorized native LALR integration at member `00aeb355f2d0428795a28c1b8979fa8d1394fcd5`; controlling `dev-docs/Concepts-DRAFT.md`, with operator syntax amendments in the Gate C brief and CST contract. Focused remediation acceptance candidate.  
**Baseline:** GARNS `D:/projects/limbo/garns-wz/garns` at `00aeb355f2d0428795a28c1b8979fa8d1394fcd5`; workspace `D:/projects/limbo/garns-wz` at `47afa19121d5a2fa4b244a5c4f7f824b112b8513`. Read tracked sources and correction diff `cddc7a4e889baee08482892bda792a179fe7e2c9..00aeb355f2d0428795a28c1b8979fa8d1394fcd5`. Both SHAs verified at start and end; neither moved.  
**Date:** 30 October 2026  
**Axis:** State transitions, hard/dependent failure classification, speculative isolation, graph publication and native reuse. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no new P0, P1, P2 or P3 findings established. The initial State acceptance survives this correction.

---

## 0. Evidence base

Read the complete canonical `Concepts-GateC-PromptState-1.md`, merged `Concepts-GateC-RemPlan-1.md`, and my initial `Concepts-GateC-ReviewState.md`. Retained the controlling requirements and authority examined in the initial review. No other current-round report was accessed.

Inspected the complete correction diff, concentrating on:

- `garns/cst.py:160–224`: dedicated callable-path handling, required static-name admission and the authored-role walker.
- `garns/frontend/resolver.py:57–70`: document admission and hard positioned diagnostics; changed static-path consumers elsewhere in the resolver.
- `garns/frontend/module_collector.py:78` and `:324`: ordinary alias target preservation and candidate-route admission.
- Changed consumers in analysis, collection types/contracts, composition, model naming, renamers, representations and semantics.
- `tools/check_public_inventory.py`: admission before static extraction.
- `tests/test_static_path_admission.py` and `tests/test_static_path_cli.py`.
- `native/parser/README.md`: distribution name, installation/removal symmetry, fallback, forced-engine setting and fresh-process instructions.

Verified that the correction does not change the grammar, native table/runtime, parser dispatch/cache, value evaluator, substitution owner, concept adapters or resolved-graph implementation.

Executed independently with `../.venv/Scripts/python.exe -B`:

| Command | Result |
|---|---|
| `tools/run_tests.py unit --pattern 'test_static_path*.py'` | 15 passed, 59.938 seconds |
| `tools/run_tests.py unit --pattern 'test_concepts*.py'` | 142 passed, 26.968 seconds |
| `tools/run_tests.py unit --pattern 'test_native*.py'` | 31 passed, 1.661 seconds |
| `tools/run_tests.py unit --pattern test_public_inventory.py` | 17 passed, 12.435 seconds |
| `tools/run_tests.py unit --pattern test_postgresql_probe.py` | 15 passed, 4.302 seconds |

The static-path suite exercised actual public validator subprocesses with both installed native and Python engines, as well as direct promoted/candidate admission, source positions and positive controls.

Independent synthetic probes exercised four cases through each engine:

1. A dependent missing member in a specialization guard still rejects that specialization and permits the primary.
2. A malformed static alias inside a false-guarded specialization remains a hard authored-shape diagnostic.
3. A malformed static alias in an unused generic definition remains hard.
4. A malformed static alias inside a specialization whose guard independently rejects remains hard.

For all eight route/engine observations, promoted diagnostics contained no `E_INTERNAL`; candidate collection passed only the valid control. After resolution, substitution frames and candidate tokens were empty, speculation was zero, and both concept and alias expansion sets were empty.

A further probe parsed `alias Dynamic = Factory::<Integer>().member[0];` through both engines and confirmed that its intentional dynamic reference spine was not classified as a static-only use.

The prompt and remediation plan attribute a settled full-unit result of 769 passed with one existing Windows symlink-privilege skip, plus complete corpus admission covering 201 files and 10,514 static slots. These are attributed evidence; this reviewer did not rerun the full unit or corpus suites.

Final status inspection showed no tracked modifications. Only the two re-review prompts and excluded scoped-template draft were untracked. No files were written, no builds or installations were run, and no Git state was mutated.

## Problem, requirement provenance, and scope

The original requested outcome remains concepts completion through Gate C, including faithful direct CST consumption and preservation of shared semantic boundaries. The initial review established the operator authority for deterministic/native integration and its limited component scope.

The remediation addresses a concrete integration defect identified in the merged plan: generalized reference spines could reach consumers requiring plain dotted names, allowing suffixes to be discarded or causing host exceptions. This violates the existing static-role contract; correcting admission is necessary to preserve that contract, rather than an expansion of language semantics.

The patch uses a localized shared admission helper and existing diagnostics. It does not introduce a second grammar, change native ABI/table ownership, alter evaluator semantics or redesign selection. Plain dotted labels and ordinary aliases remain supported, while intentional type/expression applications, calls and indices retain their separate spine representation. The native guide correction completes the documented optional-component lifecycle.

Changes remain within authorized CST consumers, frontend routes, public inventory, tests and documentation. No new dependency or infrastructure prerequisite was added. External projects and database services remain reference-only.

The previously corroborated TenantMind runtime-value and TacticalRMM evidence-hash debt remains separate from this correction. No changed source in this slice establishes a new cause for either baseline issue. This review does not convert the recorded corpus limitations into strict full-corpus GO.

### Prior-finding closure table

| Prior item | State disposition |
|---|---|
| Initial State report: no findings; GO | Acceptance survives. Focused regression and independent adversarial probes found no introduced State defect. |
| Merged plan Code P2-1: static-only consumers admit generalized spines | Independently checked for State consequences: authored-shape failures remain hard, positioned and independent of substitution; dynamic spines remain available. Originating Code reviewer retains responsibility for closing its finding. |
| Merged plan Code P3-1: native lifecycle instructions | Inspected corrected instructions: distribution naming, same-interpreter removal, automatic fallback, forced-native override and process restart are explicit. Originating Code reviewer retains closure responsibility. |

## 2. Invariant analysis

**Authored shape errors cannot become candidate fallback.** Admission precedes semantic selection in both routes. The promoted helper emits `E_STATIC_PATH` with `dependent=False`; the candidate collector records `E_COLLECT_STATIC_PATH`. Invalid shape is therefore not conditional on whether a template parameter is bound, a guard is false, or a definition is selected. Independent probes confirmed these cases.

**Ordinary dependent rejection remains local.** The new walker targets authored static roles rather than every node named `path`. A missing dependent member inside `supports` still permits candidate rejection. The concepts suite retained sibling-validation, selected-body, ambiguity, cycle, pending and wrapper-parity checks.

**Failure leaves no active speculative context.** The independent hard/fallback probes checked candidate tokens, substitution frames, speculation counters and expansion sets after resolution. All returned to their inactive states. The existing isolation fixtures also passed, including rejected nested references, cache restoration and observer publication.

**Dynamic references are not fabricated static identities.** Required admission rejects suffix-bearing static labels and aliases instead of truncating them. The optional `static_names` view remains conservative for dynamic lineage. The dynamic-spine probe and positive application-alias controls passed.

**Graph publication and receiver identity survive.** The full concepts-pattern run includes graph tests for readonly authored syntax, requirement environments, canonical bindings, receiver-specific links and rejected-probe evidence. Those tests passed. The correction does not change graph or concept publication owners.

**Native failure and reuse boundaries remain intact.** No native grammar, table, runtime, ABI or dispatch changes occurred. Native boundary tests passed, and both-engine public validator tests produced positioned semantic failures rather than host/internal errors. Semantic admission follows parsing; it does not retry a rejected native parse through Python.

**Durable-state exposure did not grow.** The correction introduces no persisted semantic-success cache, filesystem transaction or database operation. The initial cache/artifact ordering analysis remains applicable because those implementations are unchanged. The documentation accurately notes that uninstalling the optional extension requires a fresh process to replace already imported native state.

## 3. Risks and next action

The initial platform, corpus and runtime limitations remain: this is not cross-platform wheel certification, strict full-corpus success or live database acceptance. No additional State risk reached the finding threshold.

The next action is for the lane owner to merge this report with the independent Code re-verdict and file the bounded round-1 Gate C decision.
