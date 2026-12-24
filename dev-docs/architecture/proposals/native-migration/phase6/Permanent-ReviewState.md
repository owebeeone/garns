# Permanent historical compiler contracts — STATE-AXIS REVIEW

**Review object:** GWZ `75d51eed1a9994396a35c6bd12d1cfe1be81a9a1`, garns `95184927fc14afeae8b677d448f8f6cae8007d2d`, proposed Phase 6 test checkpoint.  
**Baseline:** GWZ `89550baae51a8501fe47ac1f9d9f905718e4acb6`, garns `e927572b6e0c97ac84b137ed2fd4612c851618cc`. Used `git diff` and compared changed member files byte-for-byte with `git show`.  
**Date:** 2026-12-24 AEDT  
**Axis:** State, case preservation and failure semantics. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Verified both revision pairs and GWZ pin at start and finish. Read workspace rules, architecture index, Phase 6 permanent, acceptance18, diagnosticsverdict, inputverdict and supplementverdict records, `historical.rs` lines 1–179 and all 36 included suites. Compared IDs, method comments, sources, routes and ordered codes against `i/replay`. Checked missing sources against `legacy/tests/test_validation_cli.py` lines 22–48 and all reviewed counts and strict exits against `eighteen/evidence.tsv`.

## Problem, requirement provenance, and scope

The owner requires permanent historical compiler regression coverage before Python retirement. Temporary comparisons alone cannot detect later drift. The supported in-memory Rust API exercised these inputs through both isolated wheels. No dependency change or additional prerequisite was necessary. Changes stay within resolver tests, Gyld evidence and GWZ-managed records. Production and historical Python remain reference-only.

## 2. Invariant analysis

All 1,457 IDs occurred exactly once. Prior-wheel replay and candidate-wheel replay with reversed file order agreed on all expectations. Both library modes reproduced 631 rejections, 294 complete and 383 open checks. Analyses retained selected entries, 93 rejections, 23 fully covered passes and 33 incomplete-coverage exits. The harness checks ordered diagnostics and distinguishes pending obligations from rejection. In-memory parsing avoids filesystem cache writes and introduces no durable restart state.

## 3. Risks and next action

The native suite log was still progressing during inspection. Confirm its final result before recording acceptance. Keep Python active for remaining CLI, graph and private inspection assertions.
