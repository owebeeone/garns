# Inputs — STATE-AXIS REVIEW 3

**Review object:** Phase 6 inputarms.gyld.py candidate, GWZ 58301114ddbdf35f01431c7d6ead4fac22572bb5, garns f1c6bfb9f21a1b937bdb1365eb3726f2a4c0505c  
**Baseline:** GWZ d6085a18740e7eddad938cf7f42d1baf5278b7a7, garns c7acfd40d226c9f5722bb7f97e15345c03118433  
**Date:** 2026-12-24 AEDT  
**Axis:** Focused graph durability re-verdict. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — both State findings remain closed. No direct regression found.

## 0. Evidence base

Verified both immutable tuples and GWZ pin before and after. Read Inputs-RemPlan-2.md, inputarms.gyld.py and `git diff` from d5ed873, covering calls.rs 169–194 and selected_inputs.rs 175–204. Ran in-memory probes with the l wheel using `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner requested structural operation inputs and reliable selected graphs. Traversing union packs and object arguments closes a type-proof gap within native resolver analysis. The repair requires no dependency changes or additional component verification.

## 1. Prior-finding closure

| Finding | Result | Evidence |
|---|---|---|
| P2-1 | Closed | Original local record and projected-return cases round-tripped byte-for-byte. Redirecting the field type to a sibling instance failed with `E_GRAPH_FORMAT`. |
| P2-2 | Closed | Original `identity[Rows]` input still failed before publication with `E_NATIVE_REPORT_UNSUPPORTED`. |

## 2. Invariant analysis

`list[R | Text]` and `object[Text,R]` retained exact graph transport. `list[f | Text]` and `object[f,Text]` rejected operation references with `E_TYPE`. The correction leaves import ownership checks unchanged.

## 3. Risks and next action

The previously recorded same-world enum limitation remains outside this correction. Merge the focused verdict for this checkpoint only. No phase exit assessed.
