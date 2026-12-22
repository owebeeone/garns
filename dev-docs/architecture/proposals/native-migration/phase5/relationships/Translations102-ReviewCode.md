# Translations102 — CODE-AXIS REVIEW

**Review object:** `phase5/relationships/translations102.gyld.py`, DRAFT  
**Baseline:** GWZ d804b44 → 0358a43451a6b9e177b013b7fdd26bfcd57761b6, GARNS 1f6ce3e → ebd947cb361848e209527437773714a7e2038fe3  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Inspected committed diffs, READMEs, relationshiptargets, regression tests, inventories, mappings and selected resource keys via `git show`, `rg` and Python. Read trtests, syntax, au, hafinal and log.

## Problem, requirement provenance, and scope

Owner authorized D2–D4 translation corrections and evidence. Scalar relationships lacked nominal targets. Local edits suffice. Compiler, upstream, SQL and dependencies remain untouched. No additional prerequisites.

## 1. Findings

### [P2-1] CourseScope mapping claims incompatible storage

`openedx/mapping.json:179224–179261` newly asserts `optional<Integer>` storage for `CourseScope.course_overview`. Follow its selected endpoint to `schema-edx-platform-10.garns:77,129–132`. The key is Text. An alphanumeric course ID cannot inhabit that integer carrier. The linked profile also takes integers (`field-profiles-edx-platform-0.garns:34–35`). Correct the mapping to optional Text and explicitly flag the incompatible provider as unresolved or bind a supported matching provider. Regression-test all four CourseOverview references against the key, including provider disposition.

## 2. Invariant analysis

Concrete one-to-one links retain uniqueness. Silk navigation traverses both association endpoints. Existing tests compare nominal carriers but miss contradictory storage.

## 3. Risks and next action

Recheck corrected metadata and refreshed pins. Static audit success alone missed this mismatch.
