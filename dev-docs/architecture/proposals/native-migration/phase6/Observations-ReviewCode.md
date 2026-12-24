# Observations — CODE-AXIS REVIEW

**Review object:** GWZ ad485960a9656413b8a66900513b2d4a5e7d594e, garns 825af242244d30c1e53ffa68d4f22d05caeeb859, test-only candidate  
**Baseline:** GWZ 24a15f280e2e417485425b4452c00ac01fd58935, garns 4c9d8350c5656d46059be58861a2dae270a794b1  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — scoped subset only. Three P3 coverage gaps remain.

---

## 0. Evidence base

Verified commits and GWZ pins twice. Read `git diff`, `git show`, observations, inspectionverdict and acceptance18. Index matches 354 legacy IDs. Rehearsal matches 1,276 retained IDs. Logs passed 1,630 combined, 438 isolated and 57 Rust tests. Probed candidate wheel in memory.

## Problem, requirement provenance, and scope

Owner requested observable migration while keeping private checks active. Changes confined to tests and audit. Existing graph and report APIs suffice.

## 1. Findings

### [P3-1] Winner sets erase creation paths

`tests/test_candidate_contracts.py:38–50,435,444` accepts swapped fixture 179 winners. Fixture 183 still passes after dropping `app.child` because an empty-path specialization remains. Assert concrete path-to-winner maps for `different`/`same` and `app`/`app.child`. Reject both mutations.

### [P3-2] Distinct captures can return identical values

`test_candidate_contracts.py:497–508` misses constant-true `Positive` despite legacy `test_concepts_candidate_boundaries.py:80`. Expose both creations in App and assert `result` values true/false as confirmed by wheel.

### [P3-3] Owned record identity unchecked

`test_candidate_carryover.py:32–47` checks fixture 178 diagnostics alone. Merging `Link.row` types passes despite legacy `test_module_creation.py:171`. Wrap creations in App and assert distinct declared-type identities. Wheel confirmed inequality.

## 2. Invariant analysis

Rust owner controls distinguish fresh components and preserve forwarded targets. Legacy assertions remain active.

## 3. Risks and next action

Close these gaps before retirement alongside documented diagnostic and query evidence gaps.
