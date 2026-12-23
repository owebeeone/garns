# Bodies — CODE-AXIS REVIEW 3

**Review object:** GWZ `3f55e7a685aa094e68c90343dfbc368174ebb7c9`, garns `d40bc334fe4a4ca2f8dc39f7fcd7a417bbcb07d9`, Phase 6 second remediation candidate  
**Baseline:** GWZ `3993ccf3ba46b5addafa017806bd4e419452a22a`, garns `45d04f5f3b0b1867e04911827b8e4f4cb58506a1`, prior candidate `47656ff3` via `git show/diff`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — no open findings.

---

## 0. Evidence base

Verified immutable revisions and GWZ pins at both boundaries. Read `Bodies-RemPlan-2.md`, `library.rs:1620–1629`, `analysis/contracts.rs:491–641` and `library_protocols.rs:300–340`. Ran in-memory checks against the installed candidate wheel.

## Problem, requirement provenance, and scope

The owner requires lexical and instantiated declaration checking. The previous candidate lost symbolic base bindings. Local resolver changes restore comparisons without additional infrastructure. Synthetic tests and evidence remain authorized. Python, grammar, SQL, applications and dependencies remain reference-only.

## 2. Invariant analysis

| Finding | Closure |
|---|---|
| P2-1 | Equivalent aliases pass. Incompatible aliases fail. |
| P2-2 | Scalar shadow rejected. Renamed control passes. |
| P2-3 | Invalid targets rejected. Resource formal passes. |
| P2-4 | Missing key rejected. Declared key passes. |
| P2-5 | Original open and instantiated counterexamples corrected in both modes. |

All 96 additional policy and operation checks matched expectations across reordered formals, direct and transitive inheritance, matching and mismatching creations. Ten nested-list and fixed-substitution probes also matched. Union evidence controls held.

## 3. Risks and next action

Merge this verdict with the independent review and regression evidence. Approval covers the scoped batch only.
