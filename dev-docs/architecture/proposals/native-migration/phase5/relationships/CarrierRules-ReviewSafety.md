# CarrierRules — Safety-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/carrierrules.gyld.py`, GARNS addd64bec97cac894e655800807a17f275a9fbf6, GWZ b361322a3846d3132848645e6bde0ae8a83a2c5e  
**Baseline:** GARNS b5abd29, GWZ 96fb609, committed sources via `git show`  
**Date:** 2026-12-22  
**Axis:** Safety. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — one P3.

## 0. Evidence base

`rev-parse` matched twice. `diff --stat` confirmed design and managed metadata only. Read lines 6–10, carrier73, delta73, parity948 and companions, required73verdict, Rust analysis/defaults.rs 145–187 and 764–840, calls.rs 329–348 and 1250–1265, runtime.rs 583–609 and 1155–1255.

## Problem, requirement provenance, and scope

Owner authorized coordinated constrained-type repairs. Probes expose contradictory nested admission and rejected outward uses. Local Rust checks, synthetic tests and records suffice. Parser, Python, applications, SQL and dependencies remain reference-only. No infrastructure prerequisite.

## 1. Findings

### [P3-1] Format exclusion lacks targeted coverage

Lines 8–10 prohibit format projection but omit its regression test. `host_input_matches` delegates to `rule_operand`, which unwraps formats and primitives. Direct reuse could admit a formatted Text argument. Add both-mode controls rejecting format and intent-over-format arguments alongside passing Text-backed intent.

## 2. Invariant analysis

Explicit restrictions exclude sibling conversion, optional leakage, dynamic execution and arithmetic widening. Union admission remains protected. Baseline reconciles 247 plus 281 diagnostics.

## 3. Risks and next action

Implement with targeted controls and review diagnostic changes before acceptance.
