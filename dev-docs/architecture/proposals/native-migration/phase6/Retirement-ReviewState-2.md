# Retirement — STATE-AXIS REVIEW

**Review object:** GWZ `1dd1b1eab2481cc5ca87ee99a6ced3c8589fbd4a`, garns `6e11839062d021fc2db83fc27d94a6b25d1c38db`, cumulative retirement candidate  
**Baseline:** GWZ `a68890912393f41806b8e66c585b1f8a8e1e7d9f`, garns `962f6b7107088f2a5409b58935e17792b15949cb` via `git show` and `git diff`  
**Date:** 2026-12-24  
**Axis:** State and archival integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — both prior P2 findings closed. No new findings.

---

## 0. Evidence base

Verified immutable tuples and GWZ pins twice. Reviewed retirementrepair.gyld.py, Retirement-RemPlan.md, changes since `58c55ce`, filepatterns, discovery inventories, installed wheel and test logs.

## Problem, requirement provenance, and scope

Owner directs compiler withdrawal while preserving application and private test contracts. Local runner and comparison fixes address both regressions within scope. Applications, grammar and dependencies remain unchanged. No additional prerequisites.

## 1. Prior finding closure

| ID | Result | Evidence |
|---|---|---|
| P2-1 | Closed | `core_parity.py:14–18` requires explicit Rust. In-memory omitted/Python probes opened zero files through helper and CLI. Explicit Rust resolved Demo. |
| P2-2 | Closed | `run_tests.py:32–58,135–150` permits empty archive discovery only after current matches. Listing and execution succeeded for current-only, archived-only and mixed patterns. Neither returned 2. |

## 2. Invariant analysis

Archive failures propagate independently. All 354 legacy IDs matched the previous inventory byte-for-byte. Retained discovery gained exactly two regression tests without losses. Wheel integrity passed with retired modules absent. Logs passed 1,286 current, 443 installed and seven public tests. Report obligations remain unchanged.

## 3. Risks and next action

Legacy execution still requires pinned local history. Lane owner should complete cumulative verification and scaling before final acceptance.
