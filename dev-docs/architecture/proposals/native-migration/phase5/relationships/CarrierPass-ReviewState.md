# CarrierPass — State-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/carrierpass.gyld.py`, GARNS a5013e6e7676bdf645838617d16c08e6d6b2311c, GWZ 154ecb6622e45506aa4f94fa50aa21e1ab36fa00  
**Baseline:** GARNS 79d33de, GWZ bbcda7c via committed diffs  
**Date:** 2026-12-22  
**Axis:** Fail-closed resolution and repeated state. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Verified tuple twice. Read architecture index, parity948, carrierrules and verdict, full diff, defaults.rs 58–187, library.rs 852–875. Focused log passed seven tests. Probed installed wheel through check and repeated analyze.

## Problem, requirement provenance, and scope

Owner authorized constrained-type parity. Carrier73 identifies rejected nested defaults and outward uses. Local Rust checker, tests and records suffice. Parser, Python implementation, applications, SQL and dependencies remain reference-only.

## 1. Findings

### [P2-1] Cycle detection loses bound identity

`analysis/carrier.rs:61` keys by owner alone. With `intent A[type T]:T intent B[type T]:T`, `A[A[Integer]]` fails default `1`, pure Integer validation and query equality (`E_CONSTRAINT`, `E_ARGUMENT_KIND`, `E_TYPE`). `A[B[Integer]]` passes all three. Track distinct bound frames while guarding genuine recursion. Regress all three and reject Text.

### [P2-2] Fallback skips proven violations

`carrier.rs:173` declines constrained declarations, then `defaults.rs:167–187` strips them via `row`. `intent A:Integer requires $>2 type B=A requires $>3 record R{x:B default 1}` reports complete despite violating A. Preserve underlying intent checks before fallback. Regress direct and optional B in both modes.

## 2. Invariant analysis

Wrong-branch guards failed closed. Valid query JSON round-tripped identically. No durable writes introduced.

## 3. Risks and next action

Patch both together and rerun probes.
