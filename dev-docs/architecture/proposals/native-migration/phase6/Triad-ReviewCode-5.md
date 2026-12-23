# Triad — CODE-AXIS RE-REVIEW

**Review object:** GWZ `0890467fdcee5ea3f715382047babc9816e5d770`, garns `679c3983da213474d1a6fd2d705a1e148719c112`, partial-qualifier correction.
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`.
**Date:** 2026-12-24 AEDT
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero open findings. No new architectural cause identified.

## 0. Evidence base

Verified immutable tuples and GWZ pin before and after. Read `Triad-RemPlan-4.md`, `triadpartial.gyld.py` and `git diff c63ff1a2 679c3983`. Ran candidate `clean/bin/python -IB` snapshots through ordinary and strict library checking, selected analysis, checked graph export and JSON reimport.

## Problem, requirement provenance, and scope

The owner authorized this additional P2-5 correction. Partial qualification previously lost provider equivalence. The resolver now follows lexical and selected paths while retaining instance identity. Changes remain local to contract comparison, tests and evidence. External dependencies remain reference-only.

## 2. Invariant analysis

| Finding | Closure evidence |
|---|---|
| P2-1–3 | Incompatible keys and either ambiguous base order reject. Both header labels pass. |
| P2-4 | An unselected invalid override still fails library checking alone. |
| P2-5 | All 60 qualifier combinations across one through four levels, covering record and identity references, passed both library modes and selected graph round trips. Generic and diamond controls passed. Separate creations and private declarations rejected. |

## 3. Risks and next action

Accept the focused correction at the pinned revision. Historical comparison differences and Phase 6 exit remain separate.
