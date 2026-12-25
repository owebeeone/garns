# OperatorImplementation — STATE-AXIS REVIEW

**Review object:** `garns/` and `sre/` at `dee2ed69ca4e5266a4f490e8fd31a63c8d08fc1b`, DRAFT `implementation.gyld.py`  
**Baseline:** GARNS `021de70` plus guard work. Read isolated snapshot and matching member.  
**Date:** 2026-12-25  
**Axis:** Retained graph replay. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — Two P2 findings block. I pre-commit to GO on a revision resolving P2-1 and P2-2 as specified.

## 0. Evidence base

`git rev-parse HEAD` matched at start and end. Read architecture README, `operators.gyld.py` Contract and Gates, implementation publication, `operator_use.rs` 1–125, `test_native_operators.py` 1–64, `import/arithmetic.rs` 1–140 and `import.rs` excerpts below. Ran synthetic `resolve_application_sources` and `from_graph_json` probes.

## Problem, requirement provenance, and scope

Owner authorized infix operators, calculated assignment repair, SRE reruns and review. Previously unresolved operands need scope preservation. Gates.graph requires rejecting redirected owners and removed checks. Local GARNS publication/import fixes suffice within authorized compiler, graph, Python and test scope. No dependency changes or additional prerequisites.

## 1. Findings

### [P2-1] Missing fold detection depends on surviving signatures

`import/arithmetic.rs` 86–102. With `+(Instant, Span): Instant` and `-(Span, Span): Span`, export `event.start + delay + delay`. Delete Instant’s table and sum arithmetic, null the sum result. Import accepts unchecked mixed-unit arithmetic. Infer required checks from nominal operands and context independently of remaining tables. Regression must reject this mutation while preserving legacy guards.

### [P2-2] Projection identity lacks a declared anchor

`import.rs` 864–879, 1186–1199. Two identity parameters reference distinct resources sharing Event. Both read `.start + delay`. Copy the second projection’s receiver, resource and root result type onto the first. Import accepts the wrong resource because both parameter details are empty. Publish and enforce declared identities for these v2 operands. Regression must reject coordinated redirection.

## 2. Invariant analysis

Original graphs imported. Redirecting `.start` alone to another Instant field failed correctly.

## 3. Risks and next action

Preserve v1 compatibility during remediation. Re-run both mutations.
