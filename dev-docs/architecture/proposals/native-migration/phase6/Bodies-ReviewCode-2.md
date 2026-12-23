# Bodies — CODE-AXIS REVIEW 2

**Review object:** GWZ `3b059584bc89dad8539bf3db9a9ea8b9b1a89972`, garns `47656ff3ecc88762477235498ffc5d57f8933337`, Phase 6 remediation candidate  
**Baseline:** GWZ `3993ccf3ba46b5addafa017806bd4e419452a22a`, garns `45d04f5f3b0b1867e04911827b8e4f4cb58506a1`, prior candidate `21e3e4c7` via `git show/diff`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 regression blocks.

---

## 0. Evidence base

Verified revisions and pins at both boundaries. Read `Bodies-RemPlan.md`, `bodiesrepair.gyld.py`, native remediation and tests. Compared installed candidate wheels using in-memory `check(False)` and `check(True)`.

## Problem, requirement provenance, and scope

The owner requires lexical and instantiated declaration checking. Resolver-local repairs and synthetic tests suffice. No dependency, grammar, Python or runtime changes required.

## 1. Findings

### [P2-5] Override checking requires a concrete base frame

`library.rs:1621–1629` and `analysis/contracts.rs:503–546` compare only retained frames. Missing pairs become contract failures.

```garns
module A[type T] {public replaceable policy P(x:T):true}
module B[type T] inherits A[T] {public override policy P(x:T):false}
```

Both modes previously passed complete. Both now emit `E_OVERRIDE_CONTRACT`. Adding `create B[Text] as b` restores success. Conversely, changing the override parameter to `Integer` and creating `B[Integer]` masks the generic incompatibility.

Compare symbolic base substitutions independently of concrete creations. Regress both cases with and without creation, including transitive inheritance.

## 2. Invariant analysis

| Prior finding | Closure |
|---|---|
| P2-1 | Alias controls pass. Generic regression P2-5 remains. |
| P2-2 | Shadowed scalar rejected, renamed parameter accepted. |
| P2-3 | Invalid targets rejected, resource formal accepted. |
| P2-4 | Missing key rejected, declared key accepted. |

Union evidence rejected. Scalar union accepted.

## 3. Risks and next action

Repair and retest symbolic override comparisons.
