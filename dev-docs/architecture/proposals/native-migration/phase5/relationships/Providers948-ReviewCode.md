# Providers948 — CODE-AXIS REVIEW

**Review object:** `relationships/providers948.gyld.py` DRAFT and implementation, GARNS 3446a3b07ced3c8f761a4f8924d6331ddafc5411, GWZ 045fee03bd8bb71856c473b9c07954ee2843b881  
**Baseline:** GARNS fd2a1e3, GWZ 411f765, committed diffs and `git show HEAD:`  
**Date:** 2026-12-22  
**Axis:** Code and interface compatibility. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — One local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after inspection. Read workspace rules, architecture index, parity948, parity948runtime, runtime948verdict, candidate diff, calls.rs 1000–1240, deployment.rs 1–106 and library.rs 848–871. Focused receipt `repair948v/t` passed two tests. Ran installed isolated synthetic snapshot probes.

## Problem, requirement provenance, and scope

Owner-approved E5/J3 repairs cover typed validator inputs and component authority references. `parity948runtime.E` requires symbolic inputs and `parity948.exit` requires pending obligations. Local Rust checks, tests, evidence and managed locks suffice. Parser, dependencies, host, applications and SQL remain reference-only.

## 1. Findings

### [P2-1] Context category check prematurely rejects symbolic inputs

`analysis/calls.rs:1156–1164` rejects unresolved `T` before host argument deferral at 1210. In `Providers.policy`, change `world W` to `world W[type T]`, `policy:Text` to `policy:T`, and `create W` to `create W[Text]`. Repeated `check()` reports `E_ARGUMENT_KIND` at 1:123 without obligations while `analyze("a")` succeeds. Defer unresolved data-kind checks until binding. Regression-test both orders, retaining rejection for selected Integer and signatures.

## 2. Invariant analysis

Record inputs passed. Signature aliases failed correctly. Repeated `w.n.*,w.m.*,w.n.*` preserved distinct generic bindings and ordered identities.

## 3. Risks and next action

Remediate P2-1 and rerun focused gates. Phase exit remains separate.
