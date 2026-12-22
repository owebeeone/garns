# NullableDefaults — CODE-AXIS REVIEW

**Review object:** DRAFT `nullabledefaults.gyld.py`, GARNS 8df881455fc76dd4f391b87bf17d380b755cf694, GWZ 1403be0e4d2f849d00d2e72950dfbdac5892091e.  
**Baseline:** GARNS 38676f7, GWZ 5d23726, committed diffs.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on closure of P2-1.

## 0. Evidence base

Verified both HEADs twice. Read committed README, workspace rules, architecture index, constant plan and verdict, validation verdict, candidate diff and tests. Probed installed snapshots with isolated Python. Installed suite passed 268. Unit log records one parser timing failure.

## Problem, requirement provenance, and scope

Owner authorized existing-rule Rust corrections for rejected nullable defaults and present lists. Constant plan Defaults and Routing require checking independent operands before binding. Local resolver changes and tests suffice. Parser, SQL, applications and dependencies remain reference-only.

## 1. Findings

### [P2-1] Dependent item hides concrete mismatch

`analysis/defaults.rs:526–560` checks individual items only after aggregate failure. `module M[value a:Text] {record R {x:list[optional[Text]] default [a,1]}}` passes check, returns 3 requiring completeness. `[1,a]` likewise. Integer cannot satisfy Text regardless of binding. Check concrete siblings when aggregate evaluation defers. Require both orders to fail at `1` before creation, retaining `[a,"x"]` pending.

## 2. Invariant analysis

Generic union null admission differentiated Text and optional bindings. Nested mixed lists located incompatible leaves. Missing names survived dependency.

## 3. Risks and next action

Correct P2-1 and replay. Graph publication and numeric policy remain separate.
