# EmptyShape — CODE-AXIS RE-REVIEW

**Review object:** GWZ `76feac5822e5b7cf0554d4d09c0265f780203a6b`, garns `3223c5280238c4b6a0611713faa78ff068e1f015`, candidate
**Baseline:** GWZ `59da9a85631c4e7ab2d44905ccd8c9576f309480`, garns `ade5225973a54619daa07aec7001915d61556a3b`
**Date:** 2026-12-24
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — P2-1 closed. No new blockers.

## 0. Evidence base

Verified original, prior and revised tuples and GWZ pins before and after. Read `EmptyShape-RemPlan.md`, `emptyshaperepair.gyld.py` and native `git diff`. Replayed in memory using `b/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner approved record-only structural admission. Callable probes previously erased distinct value declarations. The correction reuses native record classification and adds synthetic tests. Reference dependencies and public interfaces remain unchanged.

## 1. Prior-finding closure

| Finding | Result | Evidence |
|---|---|---|
| P2-1 | Closed | `scalar/types.rs:45–59,104–107,132–135` preserves declared operands. Both check and analyze select the primary for `value W=R` and the specialization for `type W=R`, including function results and named operands. |

## 2. Invariant analysis

Nested aliases, direct constraints, scalar compatibility, exact patterns, deferred substitutions, case 51.1 and ordinary object defaults retained expected outcomes. Graph round-trip was identical.

## 3. Risks and next action

Focused review only. Complete the concurrent regression gates before checkpoint acceptance.
