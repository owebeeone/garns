# Repair948 — CODE-AXIS REVIEW

**Review object:** DRAFT repair948.gyld.py, GARNS 657d7c18b5fc26fbc6b2ac294af38d1601079706, GWZ 9d9bcb82d3e90f3fd7101aa3ea8870d9aa9573be  
**Baseline:** GARNS 62b5df2, GWZ c3e105d, committed diffs  
**Date:** 2026-12-22  
**Axis:** Interfaces, implementation and compatibility. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on resolution of P2-1 as specified.

## 0. Evidence base

Verified both SHAs before and after review. Read workspace instructions, architecture index, parity948 plan, verdict, values and runtime subjects, all changed hunks, tests/test_parity_repairs.py and focused log (seven passed). Ran installed release probes with isolated Python.

## Problem, requirement provenance, and scope

Owner authorized coordinated native parity repairs. Rust engine, resolver, tests, evidence and managed lock stayed within scope. Parser, dependencies, host, applications and SQL remain reference-only. F5 requires structurally valid imported predicates. Local validation suffices.

## 1. Findings

### [P2-1] Imported predicates admit malformed literal tokens

`native/resolver/src/resolved_graph/import.rs:1553–1558` accepts any digits and whitespace-padded JSON strings. In `test_key`, use `row.x==11`, change NUMBER text to `01` without changing width. `from_graph_json` succeeds although source parsing rejects it (`grammar.lark:391`). Changing STRING `"ab"` to ` "a"` also succeeds. Both violate checked token shape. Enforce canonical integer spelling and exact string boundaries. Require E_GRAPH_FORMAT for both mutations and retain zero and empty-string round trips.

## 2. Invariant analysis

Both modes rejected mixed enum providers, wrong applied module arguments, ordinary optional resources, invalid validator arguments, sibling guard leakage and wrong removal targets. Matching controls passed.

## 3. Risks and next action

Correct importer locally and rerun focused tests. Phase exit remains separate.
