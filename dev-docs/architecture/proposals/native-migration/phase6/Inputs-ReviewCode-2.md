# Inputs — CODE-AXIS RE-REVIEW 1

**Review object:** GWZ `e7b59a1299ec7f1906f16ca9ea231cbbe14a6f4e`, garns `d5ed8733c72cf3d6807132e57760af684bfe03fe`  
**Baseline:** GWZ `d6085a18740e7eddad938cf7f42d1baf5278b7a7`, garns `c7acfd40d226c9f5722bb7f97e15345c03118433`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Parallel peer blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 remains open.

## 0. Evidence base

Verified immutable tuples and GWZ pin before and after. Reviewed `Inputs-RemPlan-1.md`, `inputrepair.gyld.py` and native diff `e8f6791..d5ed873`. Reran original counterexamples and adjacent controls using candidate k `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner requires structural operation input checking and selected graph preservation. The localized resolver, regression, Gyld and pin changes stay authorized. No dependency, Python implementation, grammar, SQL or application changes needed.

## 1. Prior-finding closure

| ID | Disposition | Evidence |
|---|---|---|
| P2-1 | Open | Direct self and sibling operation types now report `E_TYPE`. Union alternatives bypass the same carrier proof. |
| P2-2 | Closed | Local records round-trip with and without returns. Redirecting `w.a.f.x.field` to `w.b.R` fails import. |

### [P2-1] Union alternatives escape structural field type proof

`build/library/analysis/calls.rs:165–189` traverses optional, list and set arguments only. Reproduce with

```text
world W {operation f(x:{field:f | Text}) {returns {x.field}}}
create W as w build mainBuild {world w}
```

Library check and selected analysis both pass. `checked_graph` fails `E_GRAPH_UNSUPPORTED` for the operation declaration. Reversing alternatives, substituting sibling operation `g`, or wrapping in `list` reproduces. Validate every union alternative before retention. Add negative tests in both modes and preserve the successful `Text | Boolean` round-trip.

## 2. Invariant analysis

Direct list, optional, set and nested list operation carriers fail. Text collections and local enums round-trip. Bare resource identity fails before publication.

## 3. Risks and next action

Complete the existing carrier proof and rerun focused closure. No new architectural root identified.
