# AfterDefaults — STATE-AXIS REVIEW

**Review object:** `relationships/afterdefaults.gyld.py` and companion subjects, DRAFT, 2026-12-23  
**Baseline:** GWZ b53250c..e606f34c2a86d3eaecc73d9c7afb2027ad81ad71, GARNS 70a2312..0518a1e66340488c931bc72ebcd5793845610a22, committed diffs. Both heads verified before and after.  
**Date:** 2026-12-23 AEDT  
**Axis:** State and graph integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace instructions, architecture index, six changed Gyld subjects, changed tests, resolver diffs and logs `t` and `final`. Ran installed synthetic check, analyze and checked_graph probes.

## Problem, requirement provenance, and scope

Owner authorized native corrections for rejected application declarations, unique-only calculations and explicit T2 existence. Keyless remains design only. Parser, Python production, SQL and dependencies remain reference-only. A local resolver correction suffices.

## 1. Findings

### [P2-1] Ordered resource comparisons lose declared field types

`build/library/analysis/runtime.rs:1437–1462` restricts declared-field comparison to equality operators. `guards16` requires matching field terms. Probe inside a selected world:

```garns
intent A:Integer requires $<=3
intent B:Integer requires $<=4
record R {a:A b:B}
resource Items of R {identity(a) supplied rule {a < b}}
```

Both modes pass and publish a checked graph. Equality correctly fails. Require matching terms before numeric ordering. Test all four ordering operators, preserving same-type and literal success.

## 2. Invariant analysis

Reversing check/analyze preserved outcomes. Equality rejected mismatched intents consistently. No durable writes introduced.

## 3. Risks and next action

Full suites unverified. Correct and replay P2-1.
