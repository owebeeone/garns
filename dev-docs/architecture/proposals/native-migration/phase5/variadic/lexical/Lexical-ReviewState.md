# Lexical selection — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/lexical/result.gyld.py` DRAFT  
**Baseline:** GWZ `eb8be9240b5ff688edbba0b1d1120ec9b7d358a4`, GARNS `30670ce38d348b83ce4e3c87f2e1f0a25ea7d539..38fed17119db374a073b1049cb697ae5fa791803`. Heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Caller state and caching. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Disposition claimed|Verified on corrected tree|Status|
|---|---|---|---|
|Code P2-6|Retain Z|220/246|Closed|
|State P2-5|Retain Y|224/248|Closed|

Both originals replayed in both orders, live, JSON and library.

## Changed-range analysis

Shared enclosing-binding merge matches dispositions. A relative inherited receiver still bypasses projection.

## 0. Evidence base

Read committed diff, prior verdict and reproductions, D-23, `projection.rs:553–619`, `reference/members.rs:184–267`. All 30 authorized unittests passed.

## Problem, requirement provenance, and scope

Owner requires enclosing module provenance across nested selection. Local Rust projection, tests and evidence suffice. Parser and dependencies remain reference-only.

## 1. Findings

### [P2-1] Inherited formal loses relative bindings

`db/capture.rs:132–136` returns unchanged without explicit children. Unlike `through`, it never derives relative bindings. In State P2-5 replace `public module I {public alias R=Y.R}` with `public module I inherits Y {}`. AB/BA live and JSON report 80 twice, losing Ys. Library collapses both. Project through Y’s relative bindings. Assert 217/241 with Ys/Xs and direct `Base[F[M]].I.R` 222/252 with Xs across views.

## 2. Invariant analysis

Extra lexical nesting, generic I and another forwarding subclass preserved distinct callers.

## 3. Risks and next action

Correct the inherited receiver path and repeat the focused gate.
