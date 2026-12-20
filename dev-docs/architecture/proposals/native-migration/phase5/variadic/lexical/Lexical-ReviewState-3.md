# Lexical projection — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/lexical/result.gyld.py` DRAFT and committed changes  
**Baseline:** GWZ `fdb3b12d67e191412b607401b11496785d5cb5ab`, GARNS `30670ce38d348b83ce4e3c87f2e1f0a25ea7d539..e29867a27380f5cfab9e9e2d5cd284c20a0407f9`. Heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Caller state and caching. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero blocking findings.

## Prior-finding closure table

|ID|Disposition claimed|Verified inherited/direct|Status|
|---|---|---|---|
|Code P2-6|Merge|220/246,225/257|Closed|
|State P2-5|Merge|224/248,229/259|Closed|
|Code P2-1|Relative|215/239,220/250|Closed|
|State P2-1|Relative|217/241,222/252|Closed|
|Code P2-2|Environment|235/259,240/272|Closed|
|State P2-2|Environment|256/285,261/296|Closed|

Replacement reviewer independently replayed both orders, live, JSON and library.

## Changed-range analysis

Since `48c8618`, lexical environment traversal, signature fallback, tests and records match dispositions.

## 0. Evidence base

Read committed diffs, prior reports, remediation plans, verdict, D-23, `projection.rs:554–647`, `db/capture.rs:131–277`. All 31 switch-goldens and library unittests passed.

## Problem, requirement provenance, and scope

Owner requires preserving enclosing bindings through nested selection. D-23 requires original caller attribution. Local Rust projection, tests and records suffice. Parser and dependencies remain reference-only.

## 2. Invariant analysis

Double Via and deeper K.J preserved distinct callers and ordered hops. Explicit M[] succeeded. No durable writes introduced.

## 3. Risks and next action

Separately investigate whole-library E_ARGUMENT_KIND at 208 for `Base[F[Ys...].K[]]` with variadic K. Selected roots retain correct attribution. No demonstrated focused blocker. Record focused closure.
