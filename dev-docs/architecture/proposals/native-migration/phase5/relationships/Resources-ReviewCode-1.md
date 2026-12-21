# Resources — CODE-AXIS REVIEW

**Review object:** GARNS 0252e61af5b9956be14b13c1880cc8e9fa5fea47, `phase5/relationships/resources.gyld.py`, candidate.  
**Baseline:** GARNS d5f2468, GWZ 5f901d09f67032b97fcaaae6cc1a6db2536afb77. Both HEADs unchanged before and after review.  
**Date:** 2026-12-21  
**Axis:** Code and graph API surface. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — one P3 documentation finding.

---

## 0. Evidence base

Read graph package and API docs cold, workspace rules, architecture index, resources, verdict, lookupverdict and Providers-ReviewState-1. Inspected `git diff d5f2468..HEAD`, `construct.rs` 1–177, `rows.rs` 1–23, `library.rs` 675–701, historical `semantics.py` 286–300 and `collections.py` 97–109. All 99 tests passed across the six specified unittest modules.

## Problem, requirement provenance, and scope

Owner-directed Switch parity covers external resource aliases failing publication and `atomic-writes.garns` failing record-only validation. Scheduling selected providers and checking writable rows locally address these failures without parser, dependency, backend or inverse-order changes. No additional prerequisite.

## 1. Findings

### [P3-1] Terminal alias lookup documentation

`garns/resolved_graph/api.py:76` says ordinary `world.find` follows aliases. With `alias d.Rows as rr`, `world.find(("rr",))` returns a `name_alias`, requiring `.alias_target` to access resource fields. This pre-existing discrepancy misdirects consumers. Clarify terminal lookup in documentation and verify the example against `test_path_alias_uses_external_creation`. No behavior change required.

## 2. Invariant analysis

Direct, chained and cross-module writes retained the correct external target live and after import. Integer and Text specializations rejected exchanged literals. Named constants preserved references. Atomic writes retained authored target order.

## 3. Risks and next action

Accept this focused correction. Keep reference-report compatibility and runtime parameter expressions separate from static-write acceptance.
