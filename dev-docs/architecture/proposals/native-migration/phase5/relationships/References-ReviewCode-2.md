# References — CODE-AXIS REVIEW, ROUND 2

**Review object:** GARNS c2f91705d89ff1502282384ae0cf3a3bd07e92e9, GWZ fab8e7aaf37246854e6d1b621b4d2dfee4b1d835, DRAFT `phase5/relationships/references.gyld.py`, 2026-12-22  
**Baseline:** GARNS 6f955dc, GWZ 1c2dbbb via `git diff`  
**Date:** 2026-12-22  
**Axis:** Code, interfaces and source fidelity. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero open Code findings.

---

## 0. Evidence base

Verified both HEADs at entry and exit. Read `References-RemPlan.md` and the corrective diff covering `analysis/navigation.rs:416–427`, `coverage.rs:9–30`, `calls.rs:494–522`, `references.rs:27–31,349–358` and `test_reference_report.py:117–151`. Ran all seven in-memory tests using the revised installed release under `-I -B`. All passed. Installed and unit logs record 185 and 1,164 passes respectively. No completed Rust result was visible in the supplied log at review time.

## Problem, requirement provenance, and scope

Owner-directed compatibility work requires accurate metadata on emitted access edges. Direct projection previously pointed at the field, obscuring the selected relation’s source. Rust already has the resolved path. Using its prefix, retaining earliest duplicate locations and recording direct identity argument sites are local corrections within selected analysis. Tests and evidence fit authorization. No parser, backend, dependency or infrastructure changes are required.

## 1. Prior-finding closure

| Finding | Reproduction on revised installed release | Result |
|---|---|---|
| Code P2-1 | Original `Rows\n.id` now returns 1:121. `d.Rows.id` returns 1:157. `d\n.Rows\n.id` returns 2:1. All complete with one Rows edge. | Closed |

## 2. Invariant analysis

Direct navigation now uses the receiver prefix while inverse navigation retains its suffix. Duplicate handler accesses select 2:13 across consumers. Removal provenance remains on argument line 2 while the access points to 3:8. Identity reconstruction and distinct-instance tests passed.

## 3. Risks and next action

Merge focused verdicts after confirming remaining suite results. Full reference census and Switch acceptance remain separate.
