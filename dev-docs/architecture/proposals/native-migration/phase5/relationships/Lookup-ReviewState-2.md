# Lookup — STATE-AXIS REVIEW 2

**Review object:** GARNS 7b0d2e60e840050deaf35c7fd5b6a3c7c9a198f1, `phase5/relationships/lookup.gyld.py` draft.
**Baseline:** GARNS 449cd061eb16c7c4798d1624e6aaeb6593153f71, GWZ 0e6c19cd01727ce2fac5e76e0b53cbafa217e1cb. Verified both HEADs and parent twice.
**Date:** 2026-12-21
**Axis:** Restoration. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one new architectural P2.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| State P2-1 | Detect stripped suffixes | Original Rows.id and Rows.kids mutations rejected | Original examples closed |
| Code P2-1 | Continue without row | Both spellings read Children | Closed |

## Changed-range analysis

Reviewed `git diff 449cd06 HEAD`, both prior reports and remediation plan. Only navigation, import, tests and evidence changed. The new heuristic relies on alias information publication can omit.

## 0. Evidence base

All 89 assigned tests passed. Independent in-memory replays above and below used the rebuilt extension.

## Problem, requirement provenance, and scope

Owner-authorized use-site lookup and the graph restoration contract require preserving valid qualified reads. Rust lookup, projection transport, validation and tests remain relevant. No external prerequisite demonstrated.

## 1. Findings

### [P2-2] Missing alias evidence makes suffix inference unreliable

`import.rs:817–819,1722–1770`. Using `test_inverse_lookup` constants, set `f.garns` to `"module D {"+ROWS+"} export create D as d"`, `bridge.garns` to `import "f.garns" as F export alias F.d.Rows as id`, main to `'import "bridge.garns" as Rows '+EXTERNAL.replace("d.Rows.kids","Rows.id")`. Check, analyze and resolve succeed. Untouched JSON fails `E_GRAPH_FORMAT: missing query projection links`. Renaming qualifier to F passes. Conversely, `D+P+"create P as p alias d.Rows as xyz "+EXTERNAL.replace("d.Rows","xyz")` accepts stripped inverse facts. Retain unambiguous checked read evidence and regress both directions.

## 2. Invariant analysis

Names alone cannot establish receiver identity across unpublished aliases.

## 3. Risks and next action

Reassess projection discrimination before acceptance. Ordering remains separately blocked.
