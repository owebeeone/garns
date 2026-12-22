# ShapeRules — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/shaperules.gyld.py` DRAFT and implementation  
**Baseline:** GWZ `7da97a8..2015dfefced932631ec346bf4cc7dc9556b99bad`, GARNS `63bdce4..887c76d994bf27893d8de1ceba2af2dba4e1d7e5`. Verified unchanged before and after.  
**Date:** 2026-12-22  
**Axis:** State and fail-closed checking. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on resolution of P2-1 as specified.

## 0. Evidence base

Read committed diffs, architecture index, translations verdict, `test_shape_rules.py` lines 1–70, `defaults.rs` lines 150–235 and 535–900, `carrier.rs` lines 187–230. Focused log reports six passes. Probed installed release via isolated Python stdin.

## Problem, requirement provenance, and scope

Owner requires rejecting invalid matching record defaults alongside JSON and consistent inverse checks. Rust resolver, tests and evidence suffice. No infrastructure prerequisite or scope expansion.

## 1. Findings

### [P2-1] Union member admission erases integer requirements

`analysis/defaults.rs:714–720,873–880` routes new record members through existing union admission before integer constraints. Using `ShapeRules.both` with `JSON + "intent Positive:Integer requires $>0 record S {n:Positive|Text} record R {x:J|S default {n=0}}"`, check → analyze → check all report complete success. Neither arm admits zero. Validate each candidate’s requirement before accepting its carrier, withholding failures until alternatives exhaust. Regress zero against both arm orders, accepting `1`, `"abc"` and zero with `Positive|Integer`.

## 2. Invariant analysis

Direct and optional Positive rejected zero. Bound invalid inverse roles failed consistently. No durable writes introduced.

## 3. Risks and next action

Remediate union admission locally and repeat installed probes. No architectural change indicated.
