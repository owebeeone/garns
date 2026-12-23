# Diagnostics — CODE-AXIS REVIEW 2

**Review object:** Phase 6 candidate GWZ `9bb665835feb65eaf9a92dd037c15f992e6f9677`, garns `b314899b93906c00fff13a0a6049df34e59b3f0e`.  
**Baseline:** GWZ `a1a927b5856be27967c8eb67c0b46acc6a63cea1`, garns `d85af31b1851434db41bf2cd7097d27d739813ff`.  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and call paths. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — One P2 blocks. I pre-commit to GO on a revision resolving P2-4 as specified.

---

## 0. Evidence base

Reverified immutable tuple and pin twice. Reviewed `git diff d12efe27 b314899b`, `Diagnostics-RemPlan-1.md`, correction Gyld and original mandate. Replayed 1,457 inputs under `h/clean/bin/python -IB`, reconstructing 1457 from `test_validation_cli.py:22–30`. No acceptance changes. All 18 approved outcomes retained.

## Problem, requirement provenance, and scope

The owner’s diagnostic accuracy mandate requires independent sibling faults and locations. Native changes remain authorized. No dependency, syntax, Python, application or infrastructure changes needed.

## Prior-finding closure

| Finding | Result |
|---|---|
| P2-1 | Closed. Ordinary and specialized guards preserve both names once with and without creation. Selected analysis agrees. |
| P2-2 | Closed. Original nested alias reports columns 26, 34 and 42. Deeper and reversed groups pass. |
| P2-3 | Closed. Both concrete Source sites and forwarding notes survive single and chained aliases. |

## 1. Findings

### [P2-4] Other declaration consumers still discard grouped diagnostics

`facade.rs:91–98,175–183`, `library.rs:966–973`, `analysis/calls.rs:208–210` retain single-error reporting outside the repaired guard path.

```garns
module F[type T=object[Missing,Absent]] {}
```

Only generic E_NAME at column 24. Adding `create F as f` duplicates column 24 and finally reports 32.

```garns
module M {public operation f(x:object[Missing,Absent]) {}}
```

Only generic E_NAME at 39. Expand argument groups before recording these declaration failures. Assert both names once at their written sites with and without creation, preserving valid controls and default admission. This extends the existing presentation correction within the same architecture.

## 2. Invariant analysis

Forwarded predicate, specialized identity and scalar default controls passed. Replay 826 now identifies only Missing.

## 3. Risks and next action

Correct P2-4 and rerun focused probes. General structural-input support remains separately documented and nonblocking.
