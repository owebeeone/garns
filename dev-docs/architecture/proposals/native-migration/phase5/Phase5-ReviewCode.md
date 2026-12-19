# GARNS Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/result.gyld.py`, DRAFT, 20 December 2026  
**Baseline:** GWZ `873427c5a42852d1fd29efe9995891aaadb399e8`, GARNS `fc73ccb6b3962bafe1400138cd132e6daae86570..6801e94b0faa21653c98e014ff203717f8ec9377`. Both heads verified unchanged before and after.  
**Date:** 20 December 2026  
**Axis:** Code, interfaces and compatibility. Independent, peer-blind, read-only.

**Verdict: NO-GO** — five P2 blockers.

## 0. Evidence base

Read workspace instructions, architecture README, application requirements, outcomes, Switch, Phase 4 verdict, candidate, `git diff --stat`, production adapters and Rust paths below. Ran Python 3.13 `-B` synthetic snapshot probes and unittest discovery for `test_switch_goldens`, `test_concepts_graph`, `test_target_naming`.

## Problem, requirement provenance, and scope

Owner authorized GARNS native routing and parser API removal while retaining semantic and consumer parity. Current Rust subsets cannot replace all production behavior. Remedies stay within GARNS. No dependency, driver or infrastructure changes demonstrated necessary.

## 1. Findings

Rust locations relative to `native/resolver/src/resolved_graph/build/`.

### [P2-1] Constructor skips source (local)

`library/analysis/construct.rs:8–22` selects any object literal. In an operation with record `R {x:Integer}`, `new R from Missing selecting missing with {x=1}` passes check and analysis complete, exit 0. Resolve source and selector before bindings. Test both unknown and valid sources on both routes.

### [P2-2] Library skips body validation (architectural)

`library.rs:431–471`, `library/analysis.rs:386–508`. Check returns complete for `record R {id:Text rule:missing==id}` inside App and separately `authority missing for app` in mainDeployment. Analysis rejects both. Check also rejects valid explicit-alias views wholesale. Share body checks with library traversal and regress all three including unused declarations.

### [P2-3] Implicit row omitted (local)

`library/analysis/calls.rs:226,250,341` rejects `from S show id=row.id` while explicit alias succeeds. Bind default `row` consistently through key checks. Run `test_collections.py:28–29` through selected analysis.

### [P2-4] Integer report type (local)

`library.rs:1186` emits `alias A=12345678901234567890` as a tagged string object. ExactValues requires numeric report JSON. Preserve graph strings and test numeric report round trips beyond Python’s decimal conversion limit.

### [P2-5] Missing structural publication (architectural)

`application.rs:135,242,540`, `library/analysis.rs:187–198`, `native/parser/src/resolved_graph.rs:142–183`. Concept consumers encounter unsupported members and requirements. Three of nine naming tests error. Publish checked requirements, attachments, constraints and dependencies through live and imported views. Require both suites passing.

## 2. Invariant analysis

All 22 pinned outcomes passed byte and root checks. These fixtures miss the failing consumer paths.

## 3. Risks and next action

Hold Switch. Correct native validation and publication, then repeat parity, outstanding variadic and performance gates before review.
