# Lexical projection — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/lexical/result.gyld.py` DRAFT  
**Baseline:** GWZ `623160ef54c1f2a8ce3ccf5f578c4608bf7e71a4`, GARNS `30670ce38d348b83ce4e3c87f2e1f0a25ea7d539..48c86182c81ac538bdaeb785824da3e3aa48e9a9`. Heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Interfaces and call paths. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Disposition claimed|Verified inherited/direct|Status|
|---|---|---|---|
|Code P2-6|Merge|220/246,225/257|Closed|
|State P2-5|Merge|224/248,229/259|Closed|
|Code P2-1|Relative|215/239,220/250|Closed|
|State P2-1|Relative|217/241,222/252|Closed|

Replacement reviewer replayed both orders, live, JSON and library.

## Changed-range analysis

Since `38fed17`, relative fallback, controls and records match dispositions. Bound receivers remain uncovered.

## 0. Evidence base

Read committed diffs, prior reports, remediation, verdict, D-23 and `reference/members.rs:180–270`. All 30 switch-goldens and library tests passed.

## Problem, requirement provenance, and scope

Owner requires preserving enclosing bindings across nested selection. D-23 requires caller attribution. Local Rust projection, tests and records suffice. Dependencies and parser remain reference-only.

## 1. Findings

### [P2-2] Nested actual loses enclosing pack

`db/capture.rs:139` relies on `projection.rs:553–570` deriving only application formals. In the DE `I inherits Z` regression wrap F’s R in `public module K {public alias R=Take[Xs...]}` and inherit `Base[F[Ys...].K]`. DE/ED live and JSON report 97 twice, losing Ys. Library collapses both. Preserve relative enclosing bindings through bound actuals. Assert 235/259 with Ys/Xs and direct `Base[F[M].K].I.R` 240/272 across views.

## 2. Invariant analysis

`I inherits Z.K` retained callers. `H[M[]].I.R` succeeded on the original regression.

## 3. Risks and next action

Correct bound projection before acceptance.
