# Predicates — STATE-AXIS REVIEW

**Review object:** GARNS 5aa153a3237b19cee6850d673b5592c57ecf2cda, GWZ 4226f3723bc2d29cc0c8a79346d704fcac6ce824. DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`.  
**Baseline:** GARNS f8118ae, committed `git show` and `git diff`.  
**Date:** 2026-12-22  
**Axis:** Binding lifetime, obligations and publication. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 defect remains.

---

## 0. Evidence base

Verified both HEADs before and after. Read `Predicates-RemPlan-2.md`, changed Rust and test hunks, `library.rs` 706–729, 906–936 and 1180–1234, engine `publication.rs` application accessors. Reran installed candidate using `clean/bin/python -I -B`.

## Problem, requirement provenance, and scope

Owner authorized whole-library predicate checking following IsLong failure. DRAFT `bindings` requires concrete rechecks in their own environments. The library already has a bound-owner queue and `row()` can consult primary application environments. No demonstrated need for scheduler, format or dependency changes.

## Prior finding closure and changed range

| ID | Corrected wheel result |
|---|---|
| P2-1 | Closed. Direct intent parameter E_TYPE 1:39. |
| P2-2 | Closed. Declared field E_TYPE 1:37 including both mixed orders. |
| P2-3 | Closed for original intent Q forwarding to R. Q and R scheduled, E_TYPE 1:39. |
| P2-4 | Closed. Declared list mismatch E_ARGUMENT_KIND 1:94, equal carriers pass strict. |

Both modes rejected each invalid original. Text controls for P2-1 through P2-3 exited 0/3. The revision broadens value-formal detection, unwraps declared carriers and visits intermediate intent/type applications without local requirements.

## 1. Findings

### [P2-5] Concrete record applications bypass member validator rechecks

`library.rs` 1185–1215 relies on published selection and explicitly filters parameter owners to intent/type. `module M {intent R[type T]:T requires $=="abc" record Q[type U] {v:R[U]} predicate P(x:Q[Integer])=true}` exits 0/3, empty applications and two open obligations. Replacing P with `record S {x:Q[Integer]}` also skips validation despite reporting Q’s Integer argument. The checker loses the concrete frame required to diagnose `$=="abc"` at 1:39. Local continuation of the queue omission. Visit bound record members using available application facts or fail closed. Regress both forms and Text controls.

## 2. Invariant analysis

Nested list and alias forwarding worked. IsLong strict check, analyze and repeated check exited zero. Graph JSON reimport preserved state. No durable writes introduced.

## 3. Risks and next action

Address the residual local queue omission within the review cap. Switch remains separately gated.
