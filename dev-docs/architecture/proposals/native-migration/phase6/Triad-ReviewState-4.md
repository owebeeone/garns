# Triad round 4 — STATE-AXIS REVIEW

**Review object:** Phase 6 `triadqualified.gyld.py`, candidate GWZ `fda4d44a25847c4bc81b8a756991fc4f6d46539e`, garns `c63ff1a24f17dbdb59d76ba93517b9133664f575`  
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`  
**Date:** 2026-12-24 AEDT  
**Axis:** Ownership and graph recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — Code P2-5 remains open. Same local provider-equivalence defect, no new architectural cause.

## 0. Evidence base

Verified both tuples and pins twice. Read `Triad-RemPlan-3.md`, `git diff 17d65a2f..c63ff1a2` and `contracts.rs:811–862`. Ran `d/clean/bin/python -IB` in-memory controls.

## Problem, requirement provenance, and scope

Historical parity requires equivalent inherited provider references. A local declaration-frame correction remains necessary. Grammar, graph contracts, Python and dependencies remain reference-only.

## 1. Findings

### [P2-5] Inherited qualifier still loses provider equivalence

Using `collection_contracts.rs::named_provider_identity_keys` Base and app, substitute

```garns
module Mid inherits Base as bb {}
module Child inherits Mid as mid {
 public override source S of bb.K {key(id)}
}
```

Both library modes reject with `E_OVERRIDE_CONTRACT`, even without app. Selected analysis completes and graph reimports. `K`, `mid.K` and `mid.bb.K` pass. The fallback at lines 823–846 follows fully qualified edges but misses a lexical prefix followed by an inherited label. Compare that same bound origin and regress `bb.K` and `identity[bb.Rows]` alongside fresh-provider rejection.

## 2. Invariant analysis

State P2-1 through P2-3 remain closed. Fresh creations still block publication. Fully qualified direct, transitive and diamond keys round-trip.

## 3. Risks and next action

Correct the remaining local comparison and replay these controls. No architecture change indicated.
