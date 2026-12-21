# RecordRules — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/recordrules.gyld.py`, GARNS 85f12b2e49a4c6f74a2adbd138cc0606892d2d48, GWZ 6d74481e3d340f2c23f23eba71427eed32db854a  
**Baseline:** GARNS db71221, GWZ 41629f9, committed diffs and `git show`.  
**Date:** 2026-12-22  
**Axis:** Fail-closed checking and binding state. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — three local P2 findings.

## 0. Evidence base

Verified both HEADs before and after. Read workspace instructions, architecture index, review-loop, DRAFT, parityverdict, `rows.rs` 1–93, `runtime.rs` 94–132 and 250–616, grammar 195–212 and new tests. Installed and unit logs report 206 and 1186 passes. Ran installed synthetic snapshot probes.

## Problem, requirement provenance, and scope

Owner requested shared compiler parity. Existing predicates rejected scalar bounds. Local Rust validation and tests fit scope. No dependency or infrastructure prerequisite. Parser, SQL, graph publication and expectations remain untouched.

## 1. Findings

### [P2-1] Comparison tails escape validation

`runtime.rs` 537–558, 578–585. With `a:Integer b:Text`, `rule:a == a == missing` and `a == a == b` pass strict check, analysis and repeat check. `a >= 1 in 2` also passes. Reject unsupported chains or validate every operator and operand. Regress all three against valid binary controls.

### [P2-2] Equality bypasses narrowed state

`runtime.rs` 544–548. With `x:optional Integer a:Integer`, `absent(x) or x == a` fails both modes while comparison with `1` passes. Use guarded payload identity for direct equality. Test grouped and bare fields, distinct intents and sibling isolation.

### [P2-3] Open optional guard loses obligation

`runtime.rs` 280–325. `module M[type T] {record R {x:optional[T] rule:absent(x) or x > 1}}` fails ordinary check even with Integer creation. Preserve dependent payloads. Test open ordinary/strict exits 0/3, Integer success and Text failure.

## 2. Invariant analysis

Repeated checks were stable. No durable writes introduced.

## 3. Risks and next action

Remediate together and replay. Phase readiness remains separate.
