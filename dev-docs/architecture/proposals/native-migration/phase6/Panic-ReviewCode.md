# Panic — CODE-AXIS REVIEW

**Review object:** GWZ `353edade12c280090060e0e8da86f8cb314c29dd`, garns `16000cf40a6cf7915a19fca83a80b35d17525662`, DRAFT `dev-docs/architecture/proposals/native-migration/phase6/panic.gyld.py`
**Baseline:** GWZ `94ca25602898c461b6746e7a3cbf7a47b9c93fc6`, garns `14de5c420b089d28fff52a89ae74037c29b10d07`
**Date:** 2026-12-23 AEDT
**Axis:** Code and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — No findings.

## 0. Evidence base

Verified both tuples and GWZ pin before and after inspection. Read `git diff`, `git show`, DRAFT lines 1–35, `binding.rs` 300–390 and 527–585, `driver.rs` 90–116, `db/constant.rs` 19–114, `scalar/types.rs` 141–212, `references.rs` 130–190 and `test_empty_lists.py`. Compared both replay multisets and recounted `differences.tsv` with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized panic repair and triage. Empty nominal lists reached `references.rs:178` without a materialized constant. Local argument admission reuses descriptor validation and preserves identity. Grammar, dependencies, applications and formatter remained reference-only. No additional prerequisites.

## 2. Invariant analysis

In-memory probes rejected omitted record-list defaults, accepted transparent integer defaults, nested alias lists and empty record field defaults. The formerly exceptional replay reports `E_CONSTANT_OPERAND_TYPE`. All 268 differences across 115 tests reconcile, including 109 unsupported-report calls. Python-only cases split into 41 successful, seven incomplete and one failing exit.

## 3. Risks and next action

Grouping identifies investigation areas. IDs 8 and 51 remain provisional. Review their language authority before changing semantics. No retirement verdict.
