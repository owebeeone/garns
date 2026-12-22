# ValidationInputs — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/validationinputs.gyld.py` at GARNS 63fe271a66febdcd6247111307308a85455427b6, GWZ 56ba6dde4fcadc42266e41367e0f36ece1ba6c02. Both verified before and after inspection.  
**Baseline:** GARNS 7cfba65, GWZ 1744002, committed diffs.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only. Filed verbatim by lane owner.

**Verdict: GO** — zero findings.

## 0. Evidence base

Read workspace rules, architecture index, constant plan and verdict, external types verdict, entire candidate diff including `test_validation_inputs.py` lines 1–59. Inspected installed, unit, Rust, sfinal, reader and delta receipts. Installed 262 and unit 1242 passed. Ran isolated installed synthetic snapshot probes.

## Problem, requirement provenance, and scope

Owner-authorized constant plan step 2 addresses runtime validation routed to constant evaluation. Local Rust traversal, projection and callable checks suffice. No parser, dependency, SQL, application or numeric policy changes or additional prerequisites.

## 2. Invariant analysis

Combined projection and host membership succeeded. Argument-bearing calls failed in both modes. Nested Text projection rejected integer comparison. Generic list providers accepted Text and rejected Integer substitutions. Unbound `R[T]` missing-field projection remained incomplete under require-complete, then produced E_MEMBER on concrete creation. Selected traversal passes runtime handling into `visit` to suppress duplicate evaluation.

## 3. Risks and next action

Existing 26 reader failures, contextual graph transport and numeric cases remain outside this local verdict. Record the checkpoint separately from Switch acceptance.
