# Triad round 2 — STATE-AXIS REVIEW

**Review object:** Phase 6 `triadrepair.gyld.py`, candidate GWZ `60b3af46f6c4f63e8e245cbab76e36fb5c3343d6`, garns `6d217f9949901824f87e3569c39d3bc482a5b775`  
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`  
**Date:** 2026-12-24 AEDT  
**Axis:** Ownership and graph recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — three prior findings closed, none open.

## 0. Evidence base

Verified both tuples and pins twice. Read `Triad-RemPlan.md` and `git diff cf821cf1..6d217f99` for engine, completion, override contracts and fixtures. Replayed all original counterexamples with `b/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner requested historical parity. `frontend/inheritance.py` requires named instantiated storage. Both synthetic fixture changes preserve separate owners and access assertions. Local native fixes suffice. Compiler Python, grammar, applications and dependencies remain reference-only.

## 1. Prior-finding closure

| ID | Result |
|---|---|
| P2-1 | Closed. Target and component aliases reject unnamed inheritance on both routes. Named controls round-trip. |
| P2-2 | Closed. `Base[Types.Label] as Types` and renamed control pass both routes. |
| P2-3 | Closed. Both qualified queries and unqualified lookup retain accepted `x.first.Rows` through graph reimport. |

## 2. Invariant analysis

Reversed and unequal diamond branches agreed with renamer paths. Private qualified reads failed. Separate creations retained distinct paths and access flags. Incompatible and ambiguous overrides blocked graph publication. A valid concrete diamond completed selected analysis while generic library obligations retained strict exit 3.

## 3. Risks and next action

Merge with the independent verdict and regression evidence. Phase 6 remains open.
