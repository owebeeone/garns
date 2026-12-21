# Conditions — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/conditions.gyld.py` DRAFT and candidate, 2026-12-22  
**Baseline:** GWZ `641f9f4..46de70a4d7e5fe81e1e6c0c5ecb528f4f6f08b9a`, GARNS `d482cf6..959d2c8a87465a5739063659656eddfad1def343`. Read committed diffs and index. Both HEADs verified before and after.  
**Date:** 2026-12-22  
**Axis:** State, fail-closed checking and reimport. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace rules, architecture index, ScalarDefaults verdict, Conditions and RecordRules scopes, `rows.rs` 60–104, `runtime.rs` 95–720, both condition and record-rule tests. Installed/unit logs report 228/1208 passing. Ran isolated installed Python probes with `snapshots`, strict check, analyze and graph reimport.

## Problem, requirement provenance, and scope

Owner requested native parity for rejected shared rules. Conditions retains native operand compatibility. Local resolver and synthetic tests suffice. Parser, SQL, dependencies and expectations remain untouched. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Record membership loses declared field identity

`runtime.rs` 591–608 compares carriers after `rule_operand` strips intent identity. In selected App, `intent A:Text intent B:Text record R {a:A b:B rule {a in {a,b}}}` passes check and analysis. Equivalent predicate rejects `E_TYPE`, and record `a==b` rejects `E_COLLECTION_TYPE`. Membership permits an incompatible field even inside `c==null or c in {b}` for `c:optional A`. Apply existing direct-field compatibility per element, including grouped and guarded payload terms. Test both modes, same-intent success and literal compatibility.

## 2. Invariant analysis

Generic optional membership retained obligations and rejected Text binding against integers. Scalar predicate and intent graphs round-tripped. No durable writes changed.

## 3. Risks and next action

Direct intent parameter reimport also fails for ordinary equality, so investigate separately. Correct P2-1 and rerun focused checks.
