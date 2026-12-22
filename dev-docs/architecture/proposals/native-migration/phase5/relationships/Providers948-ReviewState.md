# Providers948 — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/providers948.gyld.py` DRAFT and implementation  
**Baseline:** GWZ 411f765..045fee03bd8bb71856c473b9c07954ee2843b881, GARNS fd2a1e3..3446a3b07ced3c8f761a4f8924d6331ddafc5411. Both heads verified before and after.  
**Date:** 2026-12-22  
**Axis:** State. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read committed architecture index, parity948runtime E/J, runtime948verdict, providers948, `git diff`, `library.rs:848–875`, `application.rs:356–379`, `semantics.py:1132–1137`, and `test_provider_repairs.py:1–50`. Focused log passed two tests. Probed installed release via isolated Python stdin.

## Problem, requirement provenance, and scope

Owner-authorized E5/J3 addresses rejected data arguments and wildcard component references. Local resolver fixes, tests, records and managed lock fit authorization. Existing selection machinery suffices. No external, parser, SQL or host changes required.

## 1. Findings

### [P2-1] Wrapped signatures bypass data admission

`analysis/calls.rs:1156–1165` checks only the outer row for signature ownership. In `test_context`’s negative signature case replace both `:V` annotations with `:optional V`, `:optional[V]` or `:V | Text`. Analyze/check/analyze each returned no diagnostics. Bare V correctly failed. The resolver admits nondata alternatives contrary to the draft’s signature exclusion. Check optional payloads and union alternatives recursively. Assert rejection across both modes and repeated calls while preserving optional Text.

## 2. Invariant analysis

A shadowing Integer formal rejected. Sibling wildcard selections m,n,m preserved order, distinct instances and stable repeated IDs. No durable writes introduced.

## 3. Risks and next action

Repair and reverify P2-1 before acceptance. No phase-exit assessment.
