# Observations repair — CODE-AXIS REVIEW

**Review object:** GWZ c48c71d2879cf8e38a1ee179314b5bce44682528, garns 58d88a979011fa4e0cacdcb1f546a4f306d1c596, test-only revision  
**Baseline:** GWZ 24a15f280e2e417485425b4452c00ac01fd58935, garns 4c9d8350c5656d46059be58861a2dae270a794b1  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — all three prior Code findings closed. No new findings.

---

## 0. Evidence base

Verified both tuples and GWZ pins twice. Read `observationsrepair.gyld.py`, `Observations-RemPlan.md` and `git diff 825af24..58d88a9`. Verified the tested files against the revision. Six focused candidate-wheel tests passed. Rust logs passed 57 tests. Index matches all 354 legacy IDs, with 1,278 retained IDs.

## Problem, requirement provenance, and scope

The owner requested migration of observable assertions while retaining private checks. Repairs use existing report and graph APIs within authorized tests and review records. No compiler or dependency changes required.

## 1. Prior finding closure

| ID | `tests/test_candidate_contracts.py` | In-memory counterexample | Result |
|---|---|---|---|
| P3-1 | 56–62, 465–478 | Swapped fixture 179 winners and independently removed fixture 183’s concrete child | Both rejected |
| P3-2 | 531–540 | Replaced captured predicate with constant true | Rejected |
| P3-3 | 69–75 | Merged declared-type identities while preserving paths | Rejected |

## 2. Invariant analysis

Concrete winner multiplicity, opposing Boolean values and owner-sensitive record identities now survive the original attacks. Import and target-naming controls also passed.

## 3. Risks and next action

Lane owner should verify pending cumulative runs before acceptance. Diagnostic fidelity, query evidence and private checks remain retirement holds.
