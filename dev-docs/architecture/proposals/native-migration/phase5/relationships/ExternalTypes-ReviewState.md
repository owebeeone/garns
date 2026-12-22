# ExternalTypes — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/externaltypes.gyld.py`, GARNS 8d1c7c61874de85d3505a3c1b171fb47f66b124f, GWZ 91d77c85b39b33218d1b77ab6b398d1a10079ded.  
**Baseline:** GARNS ebfd8e0, GWZ 1fa25aa via `git diff`.  
**Date:** 2026-12-22  
**Axis:** State, failure isolation and persistence. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero findings for this local correction.

## 0. Evidence base

Verified both hashes before and after. Read workspace instructions, architecture index, review-loop, constant inventory, plan and verdict, all changed hunks, `compatible.rs` lines 190–300, historical `templates.py` lines 395–475 and `test_external_types.py` lines 1–62. Reviewed installed, unit, Rust progress, sfinal, reader and delta logs. Installed and unit suites passed 259 and 1,239 tests respectively.

## Problem, requirement provenance, and scope

Owner authorized existing-rule corrections. Scalar dispatch misclassified 281 external-type occurrences. The internal intrinsic preserves the historical extern restriction through binding. Bare resource would lose that restriction. Changes stay within declaration, engine, library, tests, evidence and managed pins. No infrastructure prerequisite.

## 2. Invariant analysis

Installed synthetic selected-world probes across repeated analysis and checks accepted forwarded Blob, rejected Rows and missing providers consistently, and retained generic completeness obligations. Direct and twice-nested optional fields round-tripped byte-identically. Runtime Text failed at column 67 in both modes, literal passed and unknown name failed. No durable mutation introduced.

## 3. Risks and next action

All 26 application reads still fail. Structural signature admission reported scheduler unsupported even with a control type. Generic selected publication reported unsupported contextual declaration. Track those separately and confirm final Rust completion before landing.
