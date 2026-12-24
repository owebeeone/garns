# Permanent — Code-AXIS REVIEW

**Review object:** Phase 6 `permanent.gyld.py` and native historical suite, candidate GWZ `75d51eed1a9994396a35c6bd12d1cfe1be81a9a1`, garns `95184927fc14afeae8b677d448f8f6cae8007d2d`.
**Baseline:** GWZ `89550baae51a8501fe47ac1f9d9f905718e4acb6`, garns `e927572b6e0c97ac84b137ed2fd4612c851618cc`. Inspected Git diffs and matching scoped files.
**Date:** 2026-12-24 AEDT  
**Axis:** Code, call paths and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Verified both tuples and GWZ pin before and after. Read workspace rules, review-loop, architecture index, Phase 6 entry, permanent, acceptance18, diagnosticsverdict, inputverdict and supplementverdict. Inspected `historical.rs` 1–179, all 36 included files, `library.rs` 156–215, `library/analysis.rs` 56–220, bridge defaults, `accepted_history.rs` and `collection_contracts.rs` 159–207.

## Problem, requirement provenance, and scope

The owner requested permanent compiler regression coverage before Python retirement. Historical comparisons depended on Python instrumentation. Native tests using existing parser and resolver APIs preserve these cases without dependency changes. The diff stays within tests, Gyld and GWZ bookkeeping. Production, grammar, legacy tests and dependencies remain reference-only. No expanded prerequisites.

## 2. Invariant analysis

Independently reconciled IDs, test provenance, sources, basenames, entries and ordered codes against `i/replay`, recovering 1457 from legacy `test_validation_cli.py` 22–35. All 18 disposition changes matched `eighteen/evidence.tsv`. Both installed wheels (`supplement-d`, `permanent-a`) reproduced all 2,765 calls each in memory. Library results were 294 complete, 383 open and 631 rejected in both modes. Strict exits distinguished pending successes from rejection. Selected analysis yielded 93 failures, 23 covered successes and 33 uncovered successes with exit one. No selected success carried pending obligations.

## 3. Risks and next action

The Rust log was still partial during inspection. Confirm the completed native run before recording acceptance. Preserve Python consumers and their remaining assertions pending separate migration.
