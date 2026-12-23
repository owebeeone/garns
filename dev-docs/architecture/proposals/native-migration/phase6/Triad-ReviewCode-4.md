# Triad — CODE-AXIS RE-REVIEW

**Review object:** GWZ `fda4d44a25847c4bc81b8a756991fc4f6d46539e`, garns `c63ff1a24f17dbdb59d76ba93517b9133664f575`, qualified-key correction.
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`.
**Date:** 2026-12-24 AEDT
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero open findings. No remaining architectural cause identified.

## 0. Evidence base

Verified immutable tuples and GWZ pin before and after. Read `Triad-RemPlan-3.md` and `git diff 17d65a2f c63ff1a2` covering `analysis/contracts.rs:645–861` and collection regression tests. Ran candidate `clean/bin/python -IB` in-memory library checks, selected analysis, checked graph export and JSON reimport.

## Problem, requirement provenance, and scope

Owner requested native parity across named inheritance and collection contracts. Qualified keys previously failed declaration-level comparison. The local resolver correction preserves provider identity within authorized scope. No dependency, grammar, compiler-host or graph-contract changes required.

## 2. Invariant analysis

| Finding | Closure evidence |
|---|---|
| P2-1 | Incompatible selected key types reject publication. |
| P2-2 | Both conflicting base orders reject. Equivalent diamond paths succeed. |
| P2-3 | Original and renamed header labels pass. |
| P2-4 | Unselected invalid override remains a library-only rejection. |
| P2-5 | Direct, transitive, generic and composite qualified keys pass both library modes and selected graph round trips. Distinct providers still reject, including identical generic arguments. |

## 3. Risks and next action

Accept this correction at the pinned revision. This verdict covers the reviewed batch only and grants no Phase 6 exit.
