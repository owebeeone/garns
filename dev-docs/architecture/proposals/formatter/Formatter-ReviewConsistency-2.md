# Formatter — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/formatter/{plan,text-addition}.gyld.py`, draft, 2026-12-23  
**Baseline:** Root `4894ea20f004b9453e003bc2b25863bf4a6b0cb2`, garns `f9ded0a5583a46fb18fc6ac0fa9301ef9853c216`. Immutable `git show` and `git grep`.  
**Date:** 2026-12-23  
**Axis:** Internal and controlling-contract consistency. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — Both prior findings closed for planning. No new findings.

---

## 0. Evidence base

Verified both commits before and after inspection. Read workspace/member rules, architecture index, README 97–144, `__main__.py`, both drafts, prior consistency review, remediation evidence, Phase 5 textconcat ledger and sources below. Compared changed hunks against matching `c2bb112` blobs. Conceptual walkthrough only.

## Problem, requirement provenance, and scope

Owner requires canonical `+`, preserved meaning and `++` acceptance through Phases 5–6. Four spaces and 100 columns remain proposals. Only planning and review evidence authorized. Local refusal handles missing proof without dependency changes. Runtime work requires separate approval.

## 2. Invariant analysis

| Prior finding | Closure |
|---|---|
| P2-1 architectural | `test_calls` 54–63 and `runtime.rs` 1497–1506, 1727–1730 confirm `x+"a"` fails. Text-addition 26–35 gates both emitters on parity and mixed rejection. |
| P2-2 | `scalar.rs` 162–172 rejects `1 ++ 2` while `evaluate.rs` 607–618 adds integers. Plan 74–85, 101–115 requires proof and batch refusal for integers and aliases, including preview/write. |

Grammar 204–205 supports `a + (b + c)`. Revised corpus checks distinguish justified refusals. Proposed `python -m garns fmt` defaults to stdout with explicit check, diff and write modes.

## 3. Risks and next action

Runtime incompatibility remains. Seek separate implementation approval before enabling canonical emission.
