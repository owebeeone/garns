# Predicates — CODE-AXIS REVIEW

**Review object:** GWZ `d55a80456660f2505a57b041bdd3f23dcc04e15a`, GARNS `b5c69468c5313408fbf7d3a8c239d30fb30b64b8`, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`  
**Baseline:** GWZ `4df98e6`, GARNS `16d47a0`, committed blobs via `git show` and `git diff`  
**Date:** 2026-12-22 AEDT  
**Axis:** Code, call paths and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — four prior Code findings remain closed. No new focused findings.

---

## 0. Evidence base

Verified both HEADs unchanged at start and end. Read workspace instructions, architecture index, review-loop guidance, DRAFT, adjacent Switch and Strings evidence, three prior Code reports and RemPlan-3. Inspected `reference.rs` 534–620, `library.rs` 442–605 and 1131–1234, `analysis.rs` 394–444 and 594–649, `analysis/runtime.rs` changes and `tests/test_library_predicates.py` 1–173. Ran isolated installed-wheel `clean/bin/python -I -B` probes.

### Closure table

| ID | Result |
|---|---|
| P2-1 | Closed. Open and instantiated type formals failed `E_TYPE` column 41. Value controls passed. |
| P2-2 | Closed. `requires Text` failed `E_TYPE` column 35 in check and analysis. |
| P2-3 | Closed. Integer direct and grouped references failed column 49. Boolean controls passed. |
| P2-4 | Closed. Different list carriers failed `E_ARGUMENT_KIND` column 91. Matching controls passed. |
| State P2-5 | Reproduction corrected in both check modes. Integer failed column 39 for parameters, fields and nested lists. Text returned 0/3. |

### Changed-range analysis

`5aa153a..b5c6946` requests existing selection for concrete library-session records outside registration and admits record owners into the bound visitor. Dependent applications still return before selection.

## Problem, requirement provenance, and scope

The owner requested whole-library predicate checking after IsLong failed. IsLong now passes both checks and selected analysis. The missing bound record environment justifies localized Rust selection and visitor changes. No dependency change or redesign prerequisite emerged.

## 2. Invariant analysis

Specialized and recursive records passed ordinary checks. Selected and library sessions rejected mismatched record arguments.

## 3. Risks and next action

Track selected generic intents separately. Even `world App {intent R[type T]:T requires $=="abc"}` with the standard build suffix fails analysis at columns 29 and 40 without any record. Investigate open-owner scheduling at `analysis.rs` 423–432 before Switch approval. This independent limitation does not block focused library acceptance.
