# Lexical projection — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/lexical/result.gyld.py` DRAFT  
**Baseline:** GWZ `eb8be9240b5ff688edbba0b1d1120ec9b7d358a4`, GARNS `30670ce38d348b83ce4e3c87f2e1f0a25ea7d539..38fed17119db374a073b1049cb697ae5fa791803`. Both heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Interfaces and call paths. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Disposition claimed|Verified on corrected tree|Status|
|---|---|---|---|
|Code P2-6|Merge enclosing views|220/246|Closed|
|State P2-5|Same|224/248|Closed|

Replacement reviewer replayed both orders, live, JSON and library.

## Changed-range analysis

Shared merge preserves enclosing children. An adjacent inheritance path bypasses projection.

## 0. Evidence base

Read committed diff, prior verdict and reports, D-23, `reference/members.rs:182–270`, `db/capture.rs:131–210`, `projection.rs:552–619`. All 30 switch-goldens and library unittests passed.

## Problem, requirement provenance, and scope

Owner requires preserving enclosing module bindings across nested selection. D-23 requires original attribution. Local Rust projection, tests and records suffice. Dependencies and parser remain reference-only.

## 1. Findings

### [P2-1] Inheriting an enclosing formal loses provenance

`db/capture.rs:132–135` returns immediately without binding children, skipping relative projection. In the new DE regression substitute `module Base[module Z]{public module I inherits Z {}}` and `H[M].I.R`. Both orders and JSON report 80 twice, losing Ys. Library collapses both. Direct `Base[F[M]].I.R` also fails. Project through relative formal bindings when children are absent. Assert 215/239 inherited and 220/250 direct with corresponding owners and hops.

## 2. Invariant analysis

Deeper lexical and generic selections retained both callers. `H[M[]].I.R` succeeded.

## 3. Risks and next action

Correct relative inheritance projection and rerun the gate.
