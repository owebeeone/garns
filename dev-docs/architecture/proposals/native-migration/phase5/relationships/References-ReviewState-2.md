# References — STATE-AXIS REVIEW, ROUND 2

**Review object:** GARNS c2f91705d89ff1502282384ae0cf3a3bd07e92e9, GWZ fab8e7aaf37246854e6d1b621b4d2dfee4b1d835, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/references.gyld.py`  
**Baseline:** GARNS 6f955dc21f60b71a1616d214932821a2f5912101, GWZ 1c2dbbbc8e04694c3ca2e5626cf2c82195c89b97 via `git diff`  
**Date:** 2026-12-22  
**Axis:** Grouping, identity, provenance, reuse and coverage. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed. No open findings.

---

## 0. Evidence base

Verified both HEADs at start and finish. Inspected `References-RemPlan.md`, the corrective diff in `analysis/{calls,coverage,navigation,references}.rs` and `tests/test_reference_report.py` 117–151. Ran all seven in-memory reference tests against the revised installed release wheel with `-I -B`. All passed. Excluded the CLI test under the read-only mandate.

## Problem, requirement provenance, and scope

The owner requested restoring reference metadata and grouping. DRAFT Scope.aim requires the first authored use. The previous candidate retained the last handler’s location. Correcting Rust report aggregation locally preserves resolution and consumer coverage. Projection and removal provenance corrections also stay within reference metadata. No new dependency, parser, SQL or Python production work required.

## 1. Prior-finding closure

| Finding | Evidence | Disposition |
|---|---|---|
| State P2-1 | `coverage.rs` 15–31 retains the minimum line and column per endpoint pair. Original two-handler reproduction now returns exactly one R→notify edge at 2:13, including with deployment added. | Closed |

## 2. Invariant analysis

Twelve handler variants passed across three event names, same-line and multiline uses, and one or two consumers. Mutating returned locations left subsequent analysis equivalent to fresh analysis with an unrelated input. Shared inheritance retained deployment-only access and the build miss. Projection and identity-argument tests preserved distinct source sites. The append-only edge vector keeps stored indices valid throughout aggregation. No durable writes introduced.

## 3. Risks and next action

Accept this focused correction on the State axis. Complete reference census and broader Switch parity remain open.
