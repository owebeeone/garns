# ExpressionPass — CODE-AXIS REVIEW

**Review object:** `expressionpass.gyld.py` DRAFT, 2026-12-23  
**Baseline:** GWZ 82068d9→96029d0c6bd98b37c18f828e056aba8b71a0b90f, GARNS d1abc80→8a35115fcf7f5a6de483393154968616b5564c5d  
**Axis:** Independent, peer-blind, read-only Code review.

**Verdict: NO-GO** — three local P2 findings.

## 0. Evidence base

Verified both HEADs before and after. Inspected committed diffs, expression78, expressionrulings, seven passing focused tests, au/hist/scan/final excerpts. Ran installed synthetic probes using `ExpressionRules.both`’s world wrapper.

## Problem, requirement provenance, and scope

Owner authorized native typed-expression and translation repairs for 78 diagnostic occurrences. The three numeric rulings and DRAFT require typed operands and retained uses. Local checker fixes suffice. Parser, dependencies, Python production and SQL remain untouched.

## 1. Findings

### [P2-1] Projection erases nominal identity

`runtime/expressions.rs:42`, `runtime.rs:1297–1310`. With `intent X:Integer intent Y:Integer record P {id:X} resource Ps of P {identity(id) supplied} record R {p:identity[Ps] y:Y rule:p.id==y} query q(){from Ps as p show p}`, both modes accept incompatible intents. Retain projected declaration types for equality/membership. Reject Y and accept X.

### [P2-2] Calls erase field assignment types

`runtime.rs:968,1167–1171`. Both modes reject `intent X:Text requires pure function f(x:X):Boolean record R {x:X rule:f(x)}`. Preserve declared assignment identity including guarded payloads. Test matching and foreign intents.

### [P2-3] Decimal comparison loses exact context

`runtime.rs:1332–1334,1429–1438`. Both modes reject `record R {x:ExactNumber rule:x%0.01==0.00}` yet accept `==0`. Contextualize decimal literals as exact. Test both spellings.

## 2. Invariant analysis

Float bounds, singleton narrowing, binder checks and translated guards showed no additional defect.

## 3. Risks and next action

Retain documented publication limitations. Remediate and replay both modes.
