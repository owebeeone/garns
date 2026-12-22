# Parity948 — CONSISTENCY-AXIS REVIEW

**Review object:** GARNS cb6fa9ab176c8d4917861d61d4ca039bba202a33, GWZ e9bc0e77527533f0989c3c508588bd5155923548, draft phase5/relationships/parity948*.gyld.py  
**Baseline:** GARNS 06d9194, GWZ 9cfb94d, committed sources via `git show`  
**Date:** 2026-12-22  
**Axis:** Consistency. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — one P3 documentation finding.

---

## 0. Evidence base

Verified both HEADs before and after. Read workspace instructions, architecture index, all four subjects, parity, constantbalance, nullabledefaults, numericdefaultsverdict and optionalassignmentverdict. Inspected defaults.rs 521–633, rows.rs 31–59, calls.rs 772–813, probe outputs and vary.log. Ran `python3 -B map.py`.

## Problem, requirement provenance, and scope

Owner requested one coordinated plan for 948 diagnostics. Only four Gyld files changed. Localized resolver and engine investigations fit the evidence. No scheduler replacement, dependency change, implementation or phase advancement required or authorized.

## 1. Findings

### [P3-1] Perturbation summary overstates zero additions

parity948inventory.gyld.py:10 says “Each experiment added zero diagnostics” before describing KoBo. vary.log shows six new E_CONSTRAINT per mode replacing six E_ARGUMENT_KIND. Unchanged totals can conceal regressions. Restrict zero additions explicitly to B2B and Documenso. Verify KoBo’s twelve additions and removals separately.

## 2. Invariant analysis

All subgroup counts and digest reproduced, with 948 unique tuples, 551 checks, 397 analyses and 666 positions. C5–C7 preserve owner corrections and historical distinctions.

## 3. Risks and next action

Clarify perturbation accounting before implementation approval.
