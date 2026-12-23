# Inputs — STATE-AXIS REVIEW

**Review object:** Phase 6 selectedinputs.gyld.py candidate, GWZ 746741c06cebdca2966c333e866b1c3f41882094, garns e8f679159e3679a89ed1916b5c4fa5ba5ba81843  
**Baseline:** GWZ d6085a18740e7eddad938cf7f42d1baf5278b7a7, garns c7acfd40d226c9f5722bb7f97e15345c03118433 via `git show` and `git diff`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph durability and fail-closed recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision resolving P2-1 and P2-2 as specified.

---

## 0. Evidence base

Verified both tuples and GWZ pin before and after. Read workspace instructions, architecture index, selectedinputs, diagnosticsverdict, acceptance18, scoped resolver and test diffs, import.rs 850–1100 and 1550–1655. Probed candidate wheel using `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner requested structural argument resolution, selected graph repair and permanent regressions. Case 826 exposed label misresolution. Native analysis, publication, import, tests, Gyld and pin suffice. No dependency changes or external verification prerequisites. Both failures below arise on the supported native route.

## 1. Findings

Each body goes inside `world W {…} create W as w build mainBuild {world w}`. `resolve_application_sources({"main.garns":source},"main.garns")` reports complete without diagnostics, then `from_graph_json(graph.to_json())` fails.

### [P2-1] Parameter ownership rejects local records

`build/publication.rs:281–304`, `import.rs:1634–1644`. `record R {id:Integer} operation f(x:{a:R}) {}` fails with “record field type is outside its owning component”. Resolve component ownership through the owning operation. Require exact round-trip and reject foreign records.

### [P2-2] Identity fields lack relationship evidence

`build/publication.rs:281–304`, `import.rs:1579–1594`. `record R {id:Integer} resource Rows of R {identity(id) supplied} operation f(x:{a:identity[Rows]}) {}` fails with “identity field requires a relationship”. Reject unsupported identity shapes before completion or preserve valid identity evidence without granting parameter resource identity. Regress this exact source through analysis and transport.

## 2. Invariant analysis

Sibling redirection failed closed. Text, list, indexed predicate and keyless assignment graphs round-tripped exactly. No new filesystem transitions.

## 3. Risks and next action

Repair both producer/import mismatches and rerun the probes. Historical tests remain required. No phase exit.
