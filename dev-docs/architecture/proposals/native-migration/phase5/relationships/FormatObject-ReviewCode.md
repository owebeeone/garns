# FormatObject — CODE-AXIS REVIEW

**Review object:** `formatobject.gyld.py` DRAFT and implementation at GARNS `77cfb8041942dbaf35b330ce6f588aadd1e2ec69`, GWZ `292259cabb4d12c6d2485731c16c49eb7b7df533`, verified twice.  
**Baseline:** GARNS `78c0c66`, GWZ `c73c491`, committed `git diff` and `git show`.  
**Date:** 2026-12-23  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace rules, architecture index, all three subjects, native diff, translation and mapping changes, tests, `defaults.rs` lines 295–390 and 571–850. Logs show 379 installed and 1,359 unit passes. Ran installed synthetic probes.

## Problem, requirement provenance, and scope

Owner approved restoring formatted object context, constant Text concatenation and six translation corrections. Local checker, evaluator and public evidence changes address those failures within scope. Parser, dependencies, upstream, Python product and SQL remain untouched.

## 1. Findings

### [P2-1] Empty nested objects bypass unsupported format limits

`defaults.rs:786–809,842–843,360–370` delegates empty children to unchecked format traversal. With `format G:object[Text,Text] {max_bytes 1} format F:object[Text,G] {} record R {v:F default {k={}}}`, check/analyze/check each returned complete success. The newly admitted nonempty outer object therefore relies on unsupported proof forbidden by `formatobject.gyld.py:7`. Guard nested format traversal consistently. Regress both modes with that case and an unlimited positive control.

## 2. Invariant analysis

Nonempty limited children failed closed. Invalid scalar and collection shapes failed. Translation evidence distinguishes storage defaults and host responsibilities.

## 3. Risks and next action

Standalone empty admission predates this change. Correct the newly reachable nested path and rerun focused tests.
