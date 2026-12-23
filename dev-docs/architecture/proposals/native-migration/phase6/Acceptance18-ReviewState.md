# Acceptance18 — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase6/triadtriage.gyld.py:6–7`, proposed acceptance dispositions, 2026-12-24  
**Baseline:** GWZ `492a55530415e2319978f8b6ac5fd428f04aa4fe`, garns `7909403c8287f25b94329e1d813ad731b67079a4`. Local files, clean object diff.  
**Date:** 2026-12-24 AEDT  
**Axis:** Replay integrity, acceptance, pending obligations and graph transport. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — All 18 recommendations supported. One P3. **Python test removal remains on hold.**

---

## 0. Evidence base

Both revisions, GWZ lock, evidence TSV `62f67e1d…`, replay `f98755cd…` and wheel `65715cc4…` matched at both boundaries. Read `trace.py`, `traceout` (1,429 passed), triad, generic, bodiesverdict, formatobject, Quality R3:19–61, R4:10–19 and TSV-cited Rust tests. Isolated `clean/bin/python -IB` probes reproduced all 18 presence differences among 1,457 calls, both diagnostic vectors against the inventory, strict exits and pending counts. Historical Python results came from replay.

## Problem, requirement provenance, and scope

Owner requested assessment of conflicting historical outcomes only. R3, R4 and approved constant restrictions support localized expectation changes. All components reference-only. No infrastructure prerequisites, implementation, retirement, rejection-inventory or phase-exit authority.

## 1. Findings

### [P3-1] 15.4 misidentifies rule ownership

`triadtriage.gyld.py:7`, TSV row 15.4 call this a field rule. `grammar.lark:96–113` makes `rule_decl` a record member. `collection_contracts.rs:159–185` searches serialized text, which cannot establish attachment. Correct the description and assert the reimported `S.row_type → R.details.rules → rule_decl` contains the changed Boolean. Both variants passed that traversal independently.

## 2. Invariant analysis

- 3.2–3 reject empty families. Integer-only implementations permit Text fallback.
- 3.16 selects Specific in both orders. 3.20 preserves public Item and rejects private access.
- 15.4 round-trips exactly. 15.1–3 still reject.
- 55.1–2, 57.4, 59.1–3, 61.2, 62.1 reject independent operand errors. Numeric/scalar repairs pass except heterogeneous 59.3. Value-dependent 61.1 passes.
- 82.1, 84.1, 85.1 reject runtime arguments. Removing creation passes.
- 92.5, 100.1 at 8→128→65536→8 reproduce limit→pending→pending→limit. Open `C[N-1].T` yields ordinary 0, strict 3. Same-argument recursion yields cycle throughout.

## 3. Risks and next action

Retain historical oracles pending permanent 59.1–2, 61.2, 82.1 and low-budget 92.5 controls. Pin strict pending and graph ownership alongside replacements.
