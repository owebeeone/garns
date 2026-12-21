# ScalarDefaults — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/scalardefaults.gyld.py` and GARNS 7c6268244ca95d38f930bdee6a5e41f8b3f0f4c2, GWZ c25b64337e233d24f8a19a2abdd4ca44b701597f.  
**Baseline:** GARNS e1506fd, GWZ 183b9a0. Inspected committed diffs and `git show HEAD:`. Both heads verified before and after.  
**Date:** 2026-12-22 AEDT  
**Axis:** State integrity and fail-closed behavior. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: GO** — zero blocking findings for this local increment.

## 0. Evidence base

Read workspace instructions, architecture index, HostDefaults verdict, draft, `library.rs` 303–334, 642–720, 810–832, `analysis/defaults.rs` 1–113, `calls.rs` 281–320 and regressions. Installed isolated candidate passed all five tests via `runpy`. Logs show 223 installed and 1,203 unit passes, successful Rust suites and 26 outstanding reader failures.

## Problem, requirement provenance, and scope

Owner-directed parity work covers incorrect `E_CONSTRAINT` failures for ordinary scalar intent defaults and typed required inputs. Local resolver dispatch reuses existing constant and host checks. Changes stay within resolver, tests, records and managed pins. Parser, dependencies, SQL and historical expectations remain untouched. No additional prerequisite identified.

## 2. Invariant analysis

Repeated check, require-complete, analysis and check probes preserved results. Reversing valid and invalid generic instantiation order retained `E_CONSTANT_OPERAND_TYPE`. Mismatched required inputs retained `E_TYPE`. Unbound dependent carriers remained pending. Field and formal shadowing prevented accidental capture of outer requirements. No new durable writes or restart transitions.

## 3. Risks and next action

A string on `optional[optional[I]]` for `intent I:Text` still yields `E_CONSTRAINT`. The existing scalar path lacked intent conversion, and this increment handles one optional wrapper. Track nested wrappers separately. Accept this local increment only, keeping overall parity gates open.
