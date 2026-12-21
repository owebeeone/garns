# Rules — STATE-AXIS REVIEW

**Review object:** `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/rules.gyld.py`, DRAFT, 2026-12-22.  
**Baseline:** GWZ `b36a450..bfdbb770ee851f8dd8f920dd46bfa714fedc6046`, GARNS `ec5bffa..cc7e8cd55a6158e10b4db5f3e5e70d722bebb09d`. Inspected Git diffs and unchanged working copies of reviewed paths. Both heads verified at start and finish.  
**Date:** 2026-12-22 AEDT  
**Axis:** Evidence preservation, coverage, replay integrity and status transitions. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings for this audit.

---

## 0. Evidence base

Read workspace instructions, architecture index, review-loop skill, Rules and Forwarding verdict, `assessment.py` lines 1–239, `test_assessment.py` 1–45, prior review and Switch loaders, `resolver_slice.rs` full runner, `lib.rs` 36–89 and `order.rs` and `compare.rs` comparison rules. Four tests passed. `assessment.py --log` accepted 124 rows. Supplied `newrun` SHA-256 matched the draft. Independent inspection counted 1,152 unique paths and 30 failures outside this population.

## Problem, requirement provenance, and scope

The owner requested rule-based triage because matching historical outputs left 124 cases without independent justification. A separate conformance table and checks preserve the original judgments. The diff stays within authorized evidence, tests, Gyld and managed GWZ metadata. Production and external dependencies remain reference-only. No new prerequisites or scope expansion.

## 2. Invariant analysis

Subtracting 27 superseded captures and rows 884, 886, 887 and 927 from 155 original gaps reproduces the exact population. Counts reconcile across six dispositions. The 44 alias projections include 38 moves and six unchanged positions. All nine restricted cases retain their masks, five at 11, two at 3 and two at 49. Negative controls reject omitted, duplicate, failed and altered restricted rows, identity drift, changed entry diagnostics and ambiguous anchors. No durable promotion occurs on interruption or success.

## 3. Risks and next action

The supplied log was inspected without rebuilding Rust. Subset matching cannot authenticate arbitrary logs. Preserve the audit separately and pursue the documented diagnostic corrections under separate authority. No phase signoff follows.
