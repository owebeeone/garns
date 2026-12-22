# KeylessPass — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/keylesspass.gyld.py` and companion subjects.  
**Baseline:** GWZ 76d5e23..e81aca7609f387e66efd51af97c38690a5c0b0ff, GARNS 7c68ac0..c124c631adb1f32456ebc5cb5ab2882d3ac73f32. Tuple verified at start and end.  
**Date:** 2026-12-23  
**Axis:** Graph state and recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — both local findings closed. No new blockers.

## 0. Evidence base

Read `KeylessPass-RemPlan.md`, committed native diff from 42a420e, `import.rs:2223–2480`, `import/keyless.rs:11–120` and changed regression tests. Replayed both counterexamples with installed release snapshots and JSON import. Focused log `t` showed 17 passes.

## Problem, requirement provenance, and scope

Owner-approved keyless writes require preservation of the selected resource and Boolean filter. Original import accepted contradictory bindings and rejected valid grouped targets. Local resolver, importer and regression changes address those failures within scope. No dependency, upstream, SQL or Python production changes required.

## 1. Closure

| Finding | Result |
|---|---|
| P2-1 | Closed. Removing the owner and redirecting to keyed `Others` now returns `E_GRAPH_FORMAT` for new, set and remove. Alias and two qualified module append variants also rejected. |
| P2-2 | Closed. Parenthesized remove and triple-parenthesized set reload byte-for-byte. Redirected grouped targets fail. |

## 2. Invariant analysis

Genuine keyed constructors retain structural name children and round-trip alongside keyless resources. The importer validates grouped syntax and expression edges together.

## 3. Risks and next action

Full suites were running. Confirm their results before acceptance. No backend execution assessed.
