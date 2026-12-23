# Inputs — CODE-AXIS RE-REVIEW 2

**Review object:** GWZ `58301114ddbdf35f01431c7d6ead4fac22572bb5`, garns `f1c6bfb9f21a1b937bdb1365eb3726f2a4c0505c`  
**Baseline:** GWZ `d6085a18740e7eddad938cf7f42d1baf5278b7a7`, garns `c7acfd40d226c9f5722bb7f97e15345c03118433`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Parallel peer blind. Filed verbatim by lane owner.

**Verdict: GO** — no open Code findings.

## 0. Evidence base

Verified immutable tuples and GWZ pin at start and end. Reviewed `Inputs-RemPlan-2.md`, `inputarms.gyld.py`, native diff `d5ed873..f1c6bfb`, `calls.rs:165–195`, `defaults.rs:262–285` and added `selected_inputs.rs` regressions. Ran in-memory probes against candidate l with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner's structural operation input repair requires proving each field type before graph publication. Union packs previously concealed operation declarations. The localized native traversal and permanent tests address that failure within authorized scope. No external implementation or infrastructure changes required.

## 1. Prior-finding closure

| ID | Disposition | Evidence |
|---|---|---|
| P2-1 | Closed | Direct self and sibling references, both union orders, nested lists, object keys and values, and nested object unions reject with `E_TYPE` in library and selected modes. |
| P2-2 | Previously closed | Local record return still round-trips. |

## 2. Invariant analysis

Valid two- and three-arm unions, optional unions, object values, nested lists and records preserved byte-identical graph reimport. Bare identity retained its explicit unsupported diagnostic. List and optional identity controls retained their prior behavior.

## 3. Risks and next action

No direct traversal regression found. Merge this verdict with the independent State verdict for this checkpoint only. No phase exit assessed.
