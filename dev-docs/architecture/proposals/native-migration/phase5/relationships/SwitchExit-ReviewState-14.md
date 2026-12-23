# Phase 5 SwitchExit — STATE-AXIS RE-REVIEW

**Review object:** DRAFT `switchexitaliasclosure.gyld.py`, 2026-12-23  
**Baseline:** GWZ `2d00c2b8757f164268b77bf51a2778f3ed1737ed`, GARNS `b4fc0870ca455a987ea510a7d71455871ac71a58`. Both HEADs verified before and after.  
**Axis:** Independent, adversarial, read-only State review.

**Verdict: GO** — all three originating findings closed. No additional demonstrated blocker.

## Evidence and scope

Inspected committed delta from c38af12, closure mandate and RemPlan-13 under Switch/Review. Owner-authorized native graph retention, publication, import and tests address the observed failures locally. Dependencies remain reference-only.

| State finding | Installed `-IB` replay |
|---|---|
| P2-1 | Unused Box[T], concrete Box[Integer], nested list and union arguments publish and reimport correctly. |
| P2-2 | Plain and grouped aliases retain declaration identity and ordered union positions. |
| P2-3 | Field, resource and world substitutions in union arms fail `E_GRAPH_FORMAT` before access. |

## Invariants and disposition

All 51 field tests passed using in-memory snapshots for filesystem acquisition. C1–C5, ordered bindings, historical nested sharing, provider separation, both argument-cycle controls and A–C passed. Guarded `list[R[T]]` round-tripped. Missing applied bindings and field substitutions for formals failed closed. Empty arguments alone cannot establish application status because owned members can inherit bindings.

The blocked suite recorded 499 passes. Owner retains full D verification and independent E disposition. No Phase 6 authorization.
