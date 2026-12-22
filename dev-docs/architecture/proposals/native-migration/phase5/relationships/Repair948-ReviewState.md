# Repair948 — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/repair948.gyld.py`, GARNS `657d7c18b5fc26fbc6b2ac294af38d1601079706`, GWZ `9d9bcb82d3e90f3fd7101aa3ea8870d9aa9573be`  
**Baseline:** GARNS `62b5df2`, GWZ `c3e105d`, committed diffs. Both heads verified unchanged at start and end.  
**Date:** 2026-12-22  
**Axis:** State. Independent, adversarial, read-only. Parallel axis unseen. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace rules, committed architecture index, parity948 plan, companions and verdict, all changed hunks, `tests/test_parity_repairs.py:1–81` and seven-test passing receipt. Ran isolated installed-candidate probes in memory.

## Problem, requirement provenance, and scope

Owner authorized the first coordinated repair of application diagnostic mismatches. Rust engine, resolver, tests, records and managed lock changes fit that authority. Existing import validation supports a localized correction without parser or dependency changes.

## 1. Findings

### [P2-1] Constraint importer admits malformed literal tokens

`native/resolver/src/resolved_graph/import.rs:1547–1561` accepts digit strings and whitespace-padded JSON beyond `garns/grammar.lark:391–392`. In `test_key` change only NUMBER text `1` to `01`, or STRING `"a"` to ` "a" `. `from_graph_json` accepts and republishes both impossible token spellings. Enforce single-token grammar in `literal`. Require `E_GRAPH_FORMAT` for both mutations and preserve `0`, multi-digit integers and empty strings.

## 2. Invariant analysis

Cross-instance enum defaults, mismatched event payloads, mixed guards, sibling leakage, invalid validator suffixes and nested resource shorthand failed closed in both modes. Two-instance component and optional relationship graphs round-tripped. No new filesystem writes.

## 3. Risks and next action

Rerun importer controls after correction. Full phase acceptance remains separate.
