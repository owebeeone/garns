# Predicates — STATE-AXIS REVIEW

**Review object:** GARNS b5c69468c5313408fbf7d3a8c239d30fb30b64b8, GWZ d55a80456660f2505a57b041bdd3f23dcc04e15a. DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`.  
**Baseline:** GARNS 16d47a0, GWZ 4df98e6. Committed `git show` and `git diff`.  
**Date:** 2026-12-22  
**Axis:** Binding lifetimes, obligations and publication. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — zero open focused findings.

---

## 0. Evidence base

Verified both HEADs before and after. Read workspace instructions, architecture index, review-loop guidance, DRAFT, switch and strings records, three prior State reports, `Predicates-RemPlan-3.md`, engine `reference.rs` 534–620, `library.rs` 1150–1260, `analysis/runtime.rs` 96–247 and tests 1–173. Ran installed candidate `clean/bin/python -I -B` probes.

## Problem, requirement provenance, and scope

Owner authorized whole-library predicate checking following the documented IsLong failure. The missing selected record environment prevented concrete rechecks required by DRAFT `bindings`. Reusing existing selection locally in Rust addresses that failure without scheduler redesign, infrastructure changes or dependency edits. Tests and decision evidence are authorized. Dependencies remain reference-only.

## Prior finding closure and changed range

Fresh replacement reviewer reran original counterexamples in both completeness modes.

| ID | Result |
|---|---|
| P2-1 | Closed. Intent parameter E_TYPE 1:39. |
| P2-2 | Closed. Declared field E_TYPE 1:37 including mixed orders. |
| P2-3 | Closed. Intermediate intent schedules Q and R, E_TYPE 1:39. |
| P2-4 | Closed. Declared list mismatch E_ARGUMENT_KIND 1:94. Matching strict passes. |
| P2-5 | Closed. Record parameter, field and nested list schedule Q and R, E_TYPE 1:39. Text exits 0/3. |

`5aa153a..b5c6946` selects concrete records outside registration in library sessions, queues their bound owners and adds regressions. Dependent applications still return before selection.

## 2. Invariant analysis

Specialization avoided the primary’s invalid comparison. Recursive identity terminated. Both mixed record orders failed correctly. IsLong and unused-invalid-module selected analysis passed, JSON reimport preserved state and repeated checks retained their respective outcomes. No durable writes introduced.

## 3. Risks and next action

Separate Switch follow-up suggested. A world containing generic Q and `predicate P(x:Q[Text])=true` analyzed successfully but graph publication rejected the generic record header. Investigate publication support separately. File focused closure without inferring Switch readiness.
