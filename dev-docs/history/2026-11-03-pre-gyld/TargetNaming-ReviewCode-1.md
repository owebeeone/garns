# TargetNaming — CODE-AXIS CLOSURE REVIEW 1

**Review object:** Documentation correction from GARNS `1719cf7c1269cf03e3df1539dc347a88f603fb05` to `1bce298083425992356af06d6d47d9bb5ba8ff25`, governed by `dev-docs/TargetNaming-RemPlan-1.md`.

**Baseline:** Corrected GARNS `1bce298083425992356af06d6d47d9bb5ba8ff25`; workspace root `09a5e21d42f48d15760c7c9360c2b5e43af67a26`. Both HEADs were verified at the start and end and remained unchanged. Sources were read from the checked-out files and exact prior-to-corrected Git diff.

**Date:** 2026-10-29

**Axis:** Code and public Surface closure review. Independent, adversarial, read-only. No current peer report was read or used. Filed verbatim by the lane owner.

**Verdict: GO** — owner-origin OC-1 is closed; no new findings established.

---

## 0. Evidence base

Read `dev-docs/TargetNaming-RemPlan-1.md`, the corrected target naming section of `TEMPLATES.md`, the exact revision diff and the existing documentation acceptance test at `tests/test_template_acceptance.py:165–169`.

The diff contains exactly:

- Four added module-definition lines in `TEMPLATES.md`.
- The 17-line remediation record.

No implementation, API, grammar or test expectation changed.

Ran the requested counterexample through the existing acceptance test:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_template_acceptance.TemplateAcceptanceTests.test_public_documentation_examples_parse_and_resolve_together
```

Result:

```text
Ran 1 test in 18.440s
OK
```

The test extracts and concatenates all GARNS fences in `TEMPLATES.md`, then submits the combined source to its existing frontend-route checks.

Start/end status showed only the authorized untracked drafts, prompts and initial review reports. No files were edited, helpers used, full suite run or Git state mutated.

## Problem, requirement provenance, and scope

The original operator scope authorizes documentation and examples supporting ordinary module attachments. The owner’s full regression identified a concrete defect missed by the initial focused review: the new documentation fences relied on external definitions, while the established acceptance test evaluates the fences together without loading that illustrative library.

The correction supplies ordinary `prefix`, `Tag`, `Accounts` and `Name` definitions directly in the examples. This is a localized remedy for the missing context. It requires no dependency, infrastructure, language or test-policy change.

The change stays within the authorized documentation boundary. Deferred backend naming, composition, collisions and migration remain deferred. The original implementation review remains applicable because the source, interfaces, binding paths and test expectations are unchanged.

## 1. Prior-finding closure

| ID | Origin | Original defect | Correction and evidence | Status |
| --- | --- | --- | --- | --- |
| OC-1 | Owner regression | Aggregated documentation fences lacked definitions required by the new target naming examples, producing unresolved names. | The creation fence now defines `prefix`, `Tag` and `Accounts`; the resource fence defines `Name`. The original documentation acceptance counterexample passes unchanged. | Closed |

The initial Code review reported GO without finding this documentation integration defect. The owner’s broader regression exposed it; this closure review independently verifies the correction.

## 2. Changed-range and invariant analysis

The first fence now defines every name needed by `create Accounts as personal target_scope Tag<"crm">`. `Tag` retains its public text parameter and ordinary module parameter default of `prefix`.

The second fence now defines `Name` before the parameterized `AccountStore` resource uses it. Its `TableName` argument remains bound through the enclosing module parameter.

The additions neither allocate metadata components nor imply backend naming support. They demonstrate the existing ordinary module contracts. Existing explanatory text still states omission behavior, clause singularity, explorer accessors and the backend deferral.

The successful aggregate test establishes that these declarations coexist with the preceding documentation examples without a naming collision or semantic regression in the tested routes. No changed implementation range requires a new architectural proof.

No new P0, P1, P2 or P3 finding was established.

## 3. Risks and next action

This closure verifies the documentation counterexample and preserves the prior Code verdict for unchanged implementation. It does not substitute for the owner’s required full regression or the independent other-axis verdict.

Next action: combine this GO with the other closure verdict and owner regression evidence for the corrected settled tuple.
