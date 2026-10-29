# Concepts Gate C remediation round 1 — CODE-AXIS REVIEW

**Review object:** Concepts Gate C plus authorized native LALR integration at GARNS `00aeb355f2d0428795a28c1b8979fa8d1394fcd5`; focused remediation candidate governed by `dev-docs/Concepts-DRAFT.md`, the Gate C brief and CST contract.
**Baseline:** Initial reviewed member `cddc7a4e889baee08482892bda792a179fe7e2c9`; revised workspace `47afa19121d5a2fa4b244a5c4f7f824b112b8513`. Correction sources were read from the unchanged checkout and through `git diff`.
**Date:** 2026-10-30
**Axis:** Code architecture, interfaces, compatibility and public surface; focused verification of the original findings and adjacent admission boundaries. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — P2-1 and P3-1 are closed. No new findings.

---

## 0. Evidence base

Verified the exact member/workspace tuple at review start and end. Both remained unchanged. Final status contained only the two authorized re-review prompts and excluded scoped-template draft as untracked files. No files were written or modified during this review.

Read:

- Canonical `Concepts-GateC-PromptCode-1.md`, the original Code report and `Concepts-GateC-RemPlan-1.md`.
- Complete correction diff from `cddc7a4e889baee08482892bda792a179fe7e2c9` to `00aeb355f2d0428795a28c1b8979fa8d1394fcd5`, excluding the other axis’s report.
- `garns/cst.py`: conservative static-name view, required admission helper, static-role owner inventory and traversal.
- Both frontend admission entry points; changed static-name consumers in analysis, composition, collections, representations, renamers, model and semantics.
- Public inventory admission and extraction changes.
- Complete new static admission and public validator tests.
- Grammar uses of `path`, remaining `static_names` consumers and remaining token-slicing sites.
- Native README’s complete installation/use/removal instructions.
- Adjacent timing-policy and protocol checks while probing additional metadata roles.

Executed independently with workspace `../.venv/Scripts/python.exe -B`:

| Command | Result |
|---|---|
| `tools/run_tests.py unit --pattern test_static_path*.py` | 15 tests passed, including both installed engines and public subprocess checks |
| `tools/run_tests.py unit --pattern test_public_inventory.py` | 17 tests passed |
| `tools/run_tests.py unit --pattern test_concepts*.py` | 142 tests passed |

Additional independent probes:

- All six original label/alias variants through the public validator’s JSONL entry point, using temporary source files and both engines: call, index and application suffixes on field labels and `alias … as …` targets.
- Six additional static-slot cases through both engines and both frontend admission routes: deletion policy, inverse name, primitive base, dependency assertion, build world reference and context reference.
- Inspected valid dotted-binding, ordinary alias and intentional application-alias controls exercised by the focused suite.

The original-counterexample validator probes all returned status 1 with positioned diagnostic records and no `E_INTERNAL`. Additional slot probes all produced positioned static-admission diagnostics in both routes.

A targeted diff confirmed no correction changes to the grammar, parser, native wrapper/runtime/table or shared value evaluator.

The canonical prompt attributes a settled full unit result of 769 tests passed with one existing Windows symlink privilege skip, and corpus admission of all 201 files covering 10,514 static slots. These are supporting lane evidence, not independently repeated full-suite or corpus runs here.

## Problem, requirement provenance, and scope

The operator-authorized outcome remains completion of concepts and its final graph/documentation/regression gate, including the explicitly requested native LALR integration and Python fallback. The original performance problem and authority were established in the initial report; this focused revision introduces no new infrastructure prerequisite.

The concrete remediation problem was reproducible: generalized reference spines reached dotted-name-only consumers, which consumed a nullable name view and raised host exceptions. A second bounded issue was missing native removal documentation.

The correction addresses those problems locally. It retains the neutral CST and intentional expression/type application syntax, adds shared admission for static-only roles, and applies that admission to both frontend representations and public inventory. Consumer-side checks protect important resolution boundaries as well. No old-AST reconstruction, grammar redesign, backend implementation or external-project mutation was introduced.

The revised native instructions supply the missing lifecycle documentation using the actual distribution name and selected interpreter.

The pre-existing TenantMind and TacticalRMM limitations remain separate from this correction. Their initial independence evidence is unchanged; no corpus policy relaxation or unrelated evidence rewrite appears in the correction.

## 1. Prior-finding closure

| Finding | Disposition | Independent closure evidence |
|---|---|---|
| **P2-1 — generalized paths reach static-only consumers without admission checks** | **Closed** | Original call/index/application field-label and static alias examples now produce positioned public semantic diagnostics through both engines. Both frontend routes reject these shapes. Additional metadata/key/configuration cases pass the rejection checks; valid dotted bindings, ordinary aliases and intentional application aliases remain supported. |
| **P3-1 — native installation instructions omit removal** | **Closed** | Native README now identifies `garns-native-parser` versus `_garns_native`, shows installation and removal with the same interpreter selector, explains explicit Python selection and automatic fallback, and describes clearing forced-native selection and starting a fresh process after installation changes. |

No new findings were established.

## 2. Invariant analysis

### Static admission is explicit and shared

`require_static_names` rejects a reference spine containing calls, indices or applications instead of flattening or truncating it. `static_path_uses` identifies owning declaration, label and metadata roles, preserving the original offending node for diagnostics.

The promoted resolver records hard, positioned admission errors independently of generic substitution. The standalone collector records corresponding positioned collection diagnostics. This prevents unsupported static shapes inside unused generic specializations from being silently accepted or treated as candidate-local substitution failures.

Public inventory applies the same admission before extracting names. Its regression confirms malformed keys are rejected before accounting can manufacture a misleading static name.

### Original failures no longer escape as host exceptions

For each engine, I reran:

```garns
module M {
    record R { x:Integer }
    operation P() {
        effects { new R { x() =1 } }
    }
}
```

and its `x[0]` and `x::<Integer>` variants. I also reran static aliases with `A()`, `A[0]` and `A::<Integer>` targets.

All twelve public validator observations returned status 1 with source locations. None produced the original `TypeError`, an unpositioned diagnostic or `E_INTERNAL`.

### Supported references retain their distinctions

Static admission does not globally classify every `path` as a dotted name. Expression/type reference spines remain outside static-only admission solely because of their node name.

The focused controls preserve:

- Dotted nested field bindings.
- Ordinary `alias A as B`.
- Application aliases using `alias Applied=Box::<Integer>`.
- Conservative dynamic lineage.
- Placement wildcard suffixes represented outside the admitted path.
- Dedicated callable-path syntax.

The remaining static-name consumers inspected either retain conservative optional-view behavior or explicitly reject unsupported shapes. Remaining token slicing identified in changed semantic code concerns capability `name_list` syntax, rather than generalized reference spines.

### Adjacent metadata attacks fail safely

Additional deletion, inverse, primitive-base, dependency, world-reference and context-reference probes were rejected by both frontend routes under both engines, with the offending source position retained.

Operation timing paths are not covered by the new role inventory, but the inspected timing-policy consumer independently compares the complete token sequence against its registered policy. A call-suffixed probe produced the existing positioned timing-policy diagnostic rather than truncation or a host exception. This did not establish a remaining correctness defect.

### Native lifecycle is discoverable

The revised guide supports the complete documentation walkthrough: build/install, use `parse_document`, force Python, remove the extension from the selected interpreter, and understand subsequent automatic or forced-native behavior. The import/distribution naming distinction and fresh-process caveat eliminate the original guessing points.

No installation or removal was performed in the shared environment.

## 3. Risks and next action

The static-role inventory must remain aligned with future grammar additions. The shared helper, explicit role traversal and adversarial tests make that obligation visible; no concrete remaining omission meeting the finding threshold was reproduced.

This is a focused re-verdict. The unchanged parser, ABI, evaluator and broader concepts architecture retain the evidence and limitations recorded in the initial review.

The next action is for the lane owner to merge the independent round-1 verdicts at this exact tuple and record Gate C acceptance if both axes report GO.
