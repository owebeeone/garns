# Bodies — STATE-AXIS REVIEW 2

**Review object:** GWZ `3b059584bc89dad8539bf3db9a9ea8b9b1a89972`, garns `47656ff3ecc88762477235498ffc5d57f8933337`, first remediation  
**Baseline:** GWZ `3993ccf3ba46b5addafa017806bd4e419452a22a`, garns `45d04f5f3b0b1867e04911827b8e4f4cb58506a1`. Remediation diff from `21e3e4c7` via `git diff`.  
**Date:** 2026-12-24 AEDT  
**Axis:** Fail-closed resolution. Independent, adversarial, read-only. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one new P2 regression. I pre-commit to GO on resolution of P2-4 as specified.

---

## 0. Evidence base

Verified tuple and pin twice. Read `Bodies-RemPlan.md`, `bodiesrepair.gyld.py`, native delta and tests. Compared both wheels using in-memory `check(True,128)`.

## Problem, requirement provenance, and scope

Owner requires lexical and instantiated declaration checking. Remediation stayed within native resolution, synthetic tests and evidence. No dependency changes needed.

## 1. Findings

### [P2-4] Missing open base frames produce false override errors

`library.rs:1621–1629` retains only available contexts. `analysis/contracts.rs:503–533` treats missing pairs as incompatibility.

```garns
module Base[type T] {public replaceable policy P(x:Text):true}
module Child[type T] inherits Base[T] {public override policy P(x:Text):false}
```

Previously complete, now `E_OVERRIDE_CONTRACT`. Adding `create Child[Text] as C` restores completion. Same regression with both parameters `x:T`. Resolve open inherited contracts symbolically. Test both variants with and without creation, retaining rejection of incompatible concrete types.

## 2. Invariant analysis

| Original | Replay |
|---|---|
| P2-1 | Closed. Alias mismatch rejected, matching accepted. |
| P2-2 | Closed. Shadowing rejected, rename accepted. |
| P2-3 | Closed. Both union orders and nested evidence rejected, scalar unions accepted. |

Invalid task key and Boolean policy target rejected.

## 3. Risks and next action

Repair open-frame comparison and replay direct and transitive inheritance.
