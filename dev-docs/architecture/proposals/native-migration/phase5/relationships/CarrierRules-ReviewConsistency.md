# CarrierRules — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/carrierrules.gyld.py` at addd64bec97cac894e655800807a17f275a9fbf6, GWZ b361322a3846d3132848645e6bde0ae8a83a2c5e  
**Baseline:** GARNS b5abd29, GWZ 96fb609, committed `git show` sources  
**Date:** 2026-12-22  
**Axis:** Consistency. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — one local P3.

## 0. Evidence base

Tuple unchanged at both checks. Read workspace instructions, architecture index, review-loop, carrier73, delta73, required73verdict, parity and parity948 specifications, inventory and runtime records. `git diff --stat` showed only the draft in GARNS.

## Problem, requirement provenance, and scope

Owner authorized these four checker changes. Probes isolate nested rejection, unchecked negative defaults, directional argument and comparison mismatches, and guarded numeric failures. Local Rust checks, synthetic tests, records and managed lock suffice. Parser, Python, applications, dependencies and SQL remain reference-only. No broader prerequisite.

## 1. Findings

### [P3-1] Corpus denominator

Line 10 requests 26 applications. `parity.gyld.py` identifies thirteen. Counting distinct applications makes verification impossible. Specify thirteen applications × two modes and verify 26 pairs against 247 check plus 281 analyze diagnostics.

## 2. Invariant analysis

`library.rs` 690–706 and `defaults.rs` 817 share literal admission, requiring union isolation. `calls.rs` 329–348 and `runtime.rs` 583–610 traverse formats too. Direction alone cannot enforce the draft’s narrower rule. Record ordering also needs explicit handling at 1240–1248.

## 3. Risks and next action

Proceed with focused implementation and negative controls for these shared paths.
