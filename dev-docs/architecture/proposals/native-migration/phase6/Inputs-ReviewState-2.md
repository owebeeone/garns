# Inputs — STATE-AXIS REVIEW 2

**Review object:** Phase 6 inputrepair.gyld.py candidate, GWZ e7b59a1299ec7f1906f16ca9ea231cbbe14a6f4e, garns d5ed8733c72cf3d6807132e57760af684bfe03fe  
**Baseline:** GWZ d6085a18740e7eddad938cf7f42d1baf5278b7a7, garns c7acfd40d226c9f5722bb7f97e15345c03118433  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph durability and fail-closed recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — both State blockers closed. No new blocking finding.

## 0. Evidence base

Verified immutable tuples and GWZ pin before and after. Reviewed `git diff` from e8f6791, Inputs-RemPlan-1.md, inputrepair.gyld.py, calls.rs 163–258, import.rs 1601–1649 and both regression additions. Replayed original sources and malformed graphs with the k wheel using `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner requested structural inputs, selected graph repairs and permanent regressions. The resolver previously published graphs its importer rejected. Local carrier validation and ownership checks address this within the authorized native resolver, tests, Gyld and pin. No infrastructure or dependency prerequisite emerged.

## 1. Prior-finding closure

| Finding | Result | Evidence |
|---|---|---|
| P2-1 | Closed | Original `x:{a:R}` and projected return round-tripped byte-for-byte. Redirecting `w.a.f.x.field` to `w.b.R` failed with `E_GRAPH_FORMAT`. |
| P2-2 | Closed | Original `x:{a:identity[Rows]}` failed before publication with `E_NATIVE_REPORT_UNSUPPORTED`. Alias and declared-type variants also failed closed. |

## 2. Invariant analysis

Text and local enum controls round-tripped. `list[f]` referencing its own operation failed with `E_TYPE`. Permanent controls cover both original failures and strict pending obligations.

## 3. Risks and next action

The existing enum check enforces world membership. Redirecting an unused enum field between sibling instances within one world succeeded. Explicit cross-component enum references also work. No controlling requirement established stricter provenance for this edge. Assess separately before narrowing valid references. Merge this verdict for the scoped checkpoint only. No phase exit assessed.
