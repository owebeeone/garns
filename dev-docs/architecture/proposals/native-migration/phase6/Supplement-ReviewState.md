# Supplement — STATE-AXIS REVIEW

**Review object:** Phase 6 `supplement.gyld.py`, candidate GWZ `3e9385d35fec02ae0f79b7dec2fcbab7acea1301`, garns `3084cf3bc5d85b9b65c3bf0c569582e4b0db5709`  
**Baseline:** GWZ `ca0a7fd99b5d431400b81744387a091842f627fc`, garns `3cbdc984f095261cc2890635732a2010ceb1adc8`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph state and fail-closed import. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — One P2 blocks. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Verified both tuples and pin at start and end via `git rev-parse` and `git diff`. Read workspace instructions, architecture index, review-loop, SelectedPass, qualified verdict, supplement, complete diff including `extended.rs` 1–454 and `selected_extended.rs` 1–165. Probed the candidate wheel with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized eleven missing selected forms and reference preservation. Native resolver, tests, Gyld and GWZ bookkeeping stay within scope. Existing graph carriers suffice. No parser, Python, SQL, application or dependency changes required.

## 1. Findings

### [P2-1] Import accepts invented declaration links on lexical paths

`extended.rs` 102–112, 235–288, 353–414 checks registered edges and labels only. Other local paths can acquire arbitrary declaration links through `import/expressions.rs` 133–148, violating the supplement’s lexical scope contract.

Reproduce with 87.1 plus `public create A as other`. On `app.W`’s `work.result` expression `n-d59cc26e85d208e4`, set `view` to `name` and add `name_details={"referenced_declaration":{"ref":"n-3273b73bf06bc83c"}}` (`other.R`). Import succeeds and re-export preserves the forged graph exactly. Syntax remains unchanged. Also reproduced on 85.2 `input.value`, 83.1 `input.values` and 81.1 `present(id)`’s argument.

Require structural links on local-only paths and validate other permitted references against their owners. Regression-test those injections alongside legitimate round trips.

## 2. Invariant analysis

All eleven strict positives and invalid counterparts behaved correctly. Single and repeated instances round-tripped. All 28 existing app-name substitutions failed import. The three expected unused-resource reports cleared with explicit queries.

## 3. Risks and next action

No filesystem transition changed. Coordinated rewrites remain outside scope. Remediate P2-1 and replay the probes.
