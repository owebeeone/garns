# Backend Host API requirements — CONSISTENCY-AXIS REVIEW

**Review object:** `garns/dev-docs/architecture/proposals/backend-host/requirements.gyld.py`, DRAFT, 23 December 2026  
**Baseline:** GWZ `40da6474a200bf4760eca6f6c58307fa6673f4ef`, garns `e8b9b2938e3efeba7f19f85336c47928e75d9fa5`, via `git show`  
**Date:** 23 December 2026  
**Axis:** Internal coherence, provenance and acceptance scenarios. Independent, adversarial, read-only and peer-blind.

**Verdict: GO** — one P3 finding. No blockers.

---

## 0. Evidence base

Verified both revisions and the GWZ lock entry, then reconfirmed both revisions at completion. Inspected draft lines 1–138, workspace and member instructions, architecture index, `consumers.gyld.py`, `default-length.gyld.py`, backend README, PostgreSQL probe `ddl.py` lines 124–135 and `expressions.py` line 54, and SDAX README cleanup guarantees. Excluded working-tree changes. No tests run.

## Problem, requirement provenance, and scope

The owner requested database-independent Python runtime requirements covering evaluation, functions, database access, asynchronous sequencing, pooling and failure cleanup. Existing admission checks cannot establish runtime enforcement. A requirements draft and review evidence address that gap within authorization. Compiler, adapters, SDAX and infrastructure remain reference-only. No blocking prerequisite or scope expansion identified. Phase 6 implementation hold remains intact.

## 1. Findings

### [P3-1] Missing reproduction reference for graph observation

Draft lines 16–22 attribute a missing executable default to graph inspection. The draft author should distinguish reproducible evidence from reported observations. Following the cited records establishes checker acceptance and SQL lowering capability, but neither identifies the inspected graph invocation or result. Readers cannot independently reproduce that specific historical observation from these references alone. Add the synthetic input, inspection route and revision, or qualify the observation as unverified here. Close by tracing the claim to those details or confirming explicit qualification.

## 2. Invariant analysis

BH01 and scenario B reject missing defaults before acquisition. BH03–05 distinguish omission, null and untaken branches. BH06–08 prevent capability assumptions, inferred single-row updates and blind ambiguous-commit replay. BH09–12 and scenarios D–E cover borrowed ownership, partial acquisition, sibling failure and secondary cleanup errors. SDAX remains a candidate.

## 3. Risks and next action

Accept the requirements draft for design discussion only. Execution representation, driver behavior and lifecycle feasibility remain open. No API freeze or implementation approval follows.
