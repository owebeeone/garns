# Lexical projection — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/lexical/result.gyld.py` DRAFT and committed changes  
**Baseline:** GWZ `fdb3b12d67e191412b607401b11496785d5cb5ab`, GARNS `30670ce38d348b83ce4e3c87f2e1f0a25ea7d539..e29867a27380f5cfab9e9e2d5cd284c20a0407f9`. Both heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Interfaces and call paths. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero focused findings.

## Prior-finding closure table

|ID|Disposition claimed|Verified inherited/direct|Status|
|---|---|---|---|
|Code P2-6|Merge|220/246,225/257|Closed|
|State P2-5|Merge|224/248,229/259|Closed|
|Code P2-1|Relative|215/239,220/250|Closed|
|State P2-1|Relative|217/241,222/252|Closed|
|Code P2-2|K environment|235/259,240/272|Closed|
|State P2-2|Via environment|256/285,261/296|Closed|

Replacement reviewer independently replayed both orders, live, JSON and library.

## Changed-range analysis

Since `48c8618`, lexical environment traversal and signature-failure projection, tests and records match dispositions. No architectural expansion.

## 0. Evidence base

Read committed diffs, prior reports, both remediation plans, verdict, D-23, `db/capture.rs:130–221`, `projection.rs:552–642`, `reference/members.rs:180–270`. All 31 switch-goldens and library tests passed.

## Problem, requirement provenance, and scope

Owner requires enclosing bindings across nested selection. D-23 requires distinct caller provenance. Shared Rust projection fixes collapsed diagnostics locally. Tests and records authorized. Parser and dependencies remain reference-only.

## 2. Invariant analysis

Repeated Via wrappers and deeper inheritance preserved callers and hops. Explicit `M[]` succeeded in selected graphs.

## 3. Risks and next action

Separately investigate library `E_ARGUMENT_KIND` at 207 for Code P2-2 with `K[...Vs]` and `.K[]` even without Test. No demonstrated caller loss. Record focused closure only.
