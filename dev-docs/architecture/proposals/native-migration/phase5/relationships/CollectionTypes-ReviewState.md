# CollectionTypes — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/collectiontypes.gyld.py` DRAFT and implementation, 2026-12-22  
**Baseline:** GWZ `011da8a..d7a9307ae11ba5f1ae676523accd5b720c30c4bd`, GARNS `724ea75..bb919db55b1557aabfd39fdde901191606349d4a`. Committed diffs, tuple verified twice.  
**Date:** 2026-12-22  
**Axis:** Fail-closed publication, session state and import integrity. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Read workspace rules, committed architecture index, recursiveunions, recursiveunionsverdict, optionalcycle, DRAFT, all implementation hunks and `test_recursive_union.py` lines 1–73. Installed release probes used isolated Python, snapshots and `from_graph_json`. Logs show 1,215 unit and 235 installed passes, 26 application failures.

## Problem, requirement provenance, and scope

Owner authorized collection recursion and null alternatives after 176 cycle diagnostics. Finite guarded links address expansion locally. Native declaration, engine, publication, importer, tests and evidence changes fit scope. Parser, SQL and dependencies remain untouched. No infrastructure prerequisite. The DRAFT explicitly requires residual graph validation.

## 1. Findings

### [P2-1] Malformed constructor arguments hide unguarded edges

`native/resolver/src/resolved_graph/import.rs:1952–1973` ignores packs outside the exact union shape. In the test wrapper publish `type J = null | list[J]`. Replace the null branch with J. Import correctly rejects. Duplicate the applied union’s sole pack reference in its arguments sequence and set sequence length to `"2"`. Import and serialization now succeed despite the same unguarded cycle. Reject malformed applied union shapes and unexpected packs in scalar constructor slots. Regress both mutations, preserving valid unapplied families.

## 2. Invariant analysis

Analyze/check/analyze retained missing-name and inner-cycle errors. Mutual lists and nested optional/list combinations round-tripped. Two generic bindings checked successfully. No new filesystem transitions.

## 3. Risks and next action

Generic publication remains unsupported. Repair and rerun importer probes before acceptance.
