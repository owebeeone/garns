# Declarations — STATE-AXIS REVIEW

**Review object:** GWZ `563d786908f2008e6b5aadb5a4c31f371b6540c6`, garns `6ad51889c66146b22792a6385b3d0c162789fcd7`, Phase 6 remediation checkpoint.
**Baseline:** GWZ `a58f049269009baf53df505a0efa46effbc190a4`, garns `47e28905a32fa6a26b362f8ca561df518073489b`. Revision compared against GWZ `1a080a478022befa516994f0374d598c835fef2e`, garns `518600e53c27fe03e132453263b51f999685e52a` via `git diff`.
**Date:** 2026-12-23
**Axis:** Fail-closed selection and deferred obligations. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by the lane owner.

**Verdict: GO** — both defects closed. No new findings.

---

## 0. Evidence base

Verified tuples and revised pin twice. Reviewed Declarations-RemPlan.md, `library.rs:447–455,1625–1637`, `simple_templates.rs:54–135` and grammar modifiers. Ran in-memory probes using `b/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized 61 declaration differences, tests and review. Local admission and obligation corrections preserve that boundary. Dependencies remain reference-only. No new prerequisites.

## 1. Prior-finding closure

| Finding | Result |
|---|---|
| State P2-1 / Code P2-2 | Closed. Both modes retain guard N and exit 3 with one or two owners, including when another alias binds F[1]. Checked publication returns E_INCOMPLETE. |
| Code P2-1 | Closed. Both modes reject all 15 nonempty permutations of optional, key and immutable. Bare fields select the specialization. |

## 2. Invariant analysis

False family guards failed across all four kinds. Valid defaults selected correctly. Open trait obligations survived concrete applications. No durable writes changed.

## 3. Risks and next action

Reconcile broader rerun results before recording checkpoint acceptance.
