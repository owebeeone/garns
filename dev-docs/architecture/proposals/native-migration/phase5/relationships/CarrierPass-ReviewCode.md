# CarrierPass — Code-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/carrierpass.gyld.py`, GARNS a5013e6e7676bdf645838617d16c08e6d6b2311c, GWZ 154ecb6622e45506aa4f94fa50aa21e1ab36fa00  
**Baseline:** 79d33de / bbcda7c via `git diff`  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — three local P2s. I pre-commit to GO upon verified correction of all three.

## 0. Evidence base

Tuple matched twice. Read CarrierRules, verdict, CarrierPass, Rust diff, defaults.rs 58–90 and 145–210, focused tests and seven passing results. Installed synthetic probes reproduced each finding in check and analyze.

## Problem, requirement provenance, and scope

Owner-approved constrained parity requires preserving layers and bound environments. Local resolver and test corrections suffice. Parser, applications, Python, SQL and dependencies remain reference-only. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Constrained alias bypass

carrier.rs:173 and library.rs:705 fall back to defaults.rs:169 erasing constraints. `intent I:Integer requires $>0 type C=I requires $<5 record R{x:C default -1}` passes complete, violating C1. Preserve inner rejection through constrained wrappers. Test direct and optional C.

### [P2-2] False generic cycle

carrier.rs:61 keys solely by owner. `intent I[type T]:T record R{x:I[I[Integer]] default 1}` fails E_CONSTRAINT. Pure Integer input and query equality also fail. Distinguish bound frames while retaining recursion protection. Test all three.

### [P2-3] Transparent optional alias

carrier.rs:170–173 unwraps optional before alias only. `intent I:Integer requires $>0 type O=optional[I] record R{x:O default 2}` fails E_CONSTRAINT unlike direct optional. Alternate transparent and optional peeling. Test ±2.

## 2. Invariant analysis

Direct transparent aliases reject negative defaults. Optional alias accepts null. No CLI change.

## 3. Risks and next action

Recheck all counterexamples after bounded remediation.
