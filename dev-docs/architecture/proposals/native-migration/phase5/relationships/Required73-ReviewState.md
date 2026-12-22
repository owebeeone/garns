# Required73 — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/required73.gyld.py`, DRAFT, GARNS `090c66c3fe789b068285028998d1ea3e06c0d58a`, GWZ `8773f3038530b7dd3f9b3d2e9c048e66d8c13e93`  
**Baseline:** GARNS `60a822d`, GWZ `900ee22`, committed diffs.  
**Date:** 2026-12-22  
**Axis:** Selected state and graph recovery. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero blocking findings for required relationship equality.

---

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, Parity948, Delta73, Required73, `query.rs` 300–386, `navigation.rs` 22–47, `runtime.rs` 260–272 and 1225–1285, `test_runtime_repairs.py` 1–97. Focused log reports six passes. Ran installed candidate synthetic probes with `-I -B`.

## Problem, requirement provenance, and scope

Owner-authorized G1/D1 work addresses four diagnostics eliminated by explicit identity spelling. Reusing checked endpoints locally preserves provider identity without a new graph format or external prerequisites. Changes stayed within Rust resolution, tests, records and managed metadata. Parser, Python product, applications, SQL and dependencies remain untouched.

## 2. Invariant analysis

Repeated check/analyze/check accepted same-provider comparisons and rejected sibling `Data[Text]` instances despite matching declarations and arguments. Both spellings rejected wrong owners, accepted reversed inequality and self-equality, and round-tripped successful graphs byte-for-byte. Optional shorthand failed closed. No durable mutation added.

## 3. Risks and next action

Outside equality scope, `edge.parent<owner` passed explicit identity and failed shorthand at `runtime.rs` 1249. Review ordering semantics separately before broadening equivalence. Continue aggregate verification.
