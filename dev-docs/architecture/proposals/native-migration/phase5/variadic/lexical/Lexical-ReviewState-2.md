# Lexical projection — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/lexical/result.gyld.py` DRAFT  
**Baseline:** GWZ `623160ef54c1f2a8ce3ccf5f578c4608bf7e71a4`, GARNS `30670ce38d348b83ce4e3c87f2e1f0a25ea7d539..48c86182c81ac538bdaeb785824da3e3aa48e9a9`. Heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Caller state and caching. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Disposition claimed|Verified inherited / direct|Status|
|---|---|---|---|
|Code P2-6|Merge|220/246, 225/257|Closed|
|State P2-5|Merge|224/248, 229/259|Closed|
|Code P2-1|Relative|215/239, 220/250|Closed|
|State P2-1|Relative|217/241, 222/252|Closed|

All replayed both orders, live, JSON and library.

## Changed-range analysis

Since `38fed17`, relative inheritance lookup, regressions and records match dispositions. Indirect nested receivers still lose enclosing bindings.

## 0. Evidence base

Read committed diffs, prior reports, remediation, D-23, `reference/members.rs:182–270`. All 30 authorized unittests passed.

## Problem, requirement provenance, and scope

Owner and D-23 require original provenance across nested selection. Local Rust projection, tests and records suffice. Parser and dependencies remain reference-only.

## 1. Findings

### [P2-2] Relative receiver projects only immediate formals

`projection.rs:554–570` reconstructs only declared formals for `db/capture.rs:132–142`, omitting I’s enclosing Y. In State P2-1 insert `module Via[module W] inherits W {} ` before Test. Replace both uses with `Via[H[M].I].R`. AB/BA live and JSON report 80 twice without Ys. Library collapses both. Preserve relative enclosing paths. Assert 256/285 with Ys/Xs and `Via[Base[F[M]].I].R` 261/296 with Xs across views.

## 2. Invariant analysis

Unwrapped 252/276 retained ownership. Wrapped explicit `M[]` succeeded.

## 3. Risks and next action

Correct relative enclosing projection and repeat the gate.
