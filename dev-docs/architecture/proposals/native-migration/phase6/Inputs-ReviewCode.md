# Inputs — CODE-AXIS REVIEW

**Review object:** Phase 6 candidate GWZ `746741c06cebdca2966c333e866b1c3f41882094`, garns `e8f679159e3679a89ed1916b5c4fa5ba5ba81843`  
**Baseline:** GWZ `d6085a18740e7eddad938cf7f42d1baf5278b7a7`, garns `c7acfd40d226c9f5722bb7f97e15345c03118433`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Parallel peer blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings block.

## 0. Evidence base

Verified both tuples and GWZ pin at start and end. Read workspace instructions, architecture index, selectedinputs, diagnosticsverdict, acceptance18, full `git diff`, and `git show` for runtime indexing, operation guards and import ownership. Probed candidate wheel using `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner requested structural operation inputs, selected graph repairs and permanent regressions. Label resolution and missing selected checks justify the localized native resolver changes. Tests, Gyld and GWZ metadata stay within scope. No dependency or infrastructure changes required. Python, grammar, SQL and applications remain reference-only.

## 1. Findings

Both reproductions use `world W { BODY } create W as w build mainBuild {world w}`. Library check and selected analysis pass, then `import_graph_json(checked_graph(...).to_json())` fails.

### [P2-1] Runtime operands admit operation declarations as field types

`build/library/analysis/calls.rs:221–225` accepts `operation g() {} operation f(x:{field:g}) {}`. Import reports “field type must reference a published type declaration.” The resolver must establish a legitimate field type before retention. Require a type-category proof and regress unrelated and self-operation references in both modes, retaining Text controls.

### [P2-2] Parameter ownership rejects local record field types

`import.rs:1633–1644` rejects `record R {label:Text} operation f(x:{field:R}) {returns {x.field}}` with “record field type is outside its owning component.” Resolve structural field ownership through the enclosing operation during component validation. Test round-trip with and without the return and retain foreign-owner rejection.

## 2. Invariant analysis

Shadowed declaration names, keyword labels, Boolean guards and integer parameter indices round-tripped. Missing fields, text guards, invalid indices and excessive indexing failed explicitly.

## 3. Risks and next action

Correct both paths together and rerun the probes. No phase exit assessed.
