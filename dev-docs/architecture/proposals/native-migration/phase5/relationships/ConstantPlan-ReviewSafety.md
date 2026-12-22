# ConstantPlan — SAFETY-AXIS REVIEW

**Review object:** GARNS `b4d19404ad252e454b111013e1f83e75b0f13390`, `dev-docs/architecture/proposals/native-migration/phase5/relationships/constantplan.gyld.py`, draft dated 22 December 2026. GWZ `1b0090b69faa54e40f8f628629b180d25f2acb1f`.  
**Baseline:** GWZ `6cd4a9c`, GARNS `f929542`. Committed sources via `git show`.  
**Date:** 22 December 2026  
**Axis:** Safety, including degraded paths, authority and verification. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — one P3 follow-up. No blocking findings.

---

## 0. Evidence base

Both `git rev-parse HEAD` pairs matched at start and finish. Member `git diff --stat f929542 HEAD` showed only the 55-line draft. Read workspace instructions, architecture index, migration Review and Switch, parity, scalardefaults, constantinventory, application requirements and H6. Inspected public corpus tests, `library.rs` 303–333, 491–510 and 656–720, `analysis.rs` 667–671, `runtime.rs` 220–315, `defaults.rs` 185–273 and contextual admission, engine `reference.rs` 220–250, `scalar/types.rs` 141–210, values number admission, grammar and historical Python `554569b`. No builds or corpus executions.

## Problem, requirement provenance, and scope

The owner requested Python parity first across nine observed patterns. The inventory and source confirm misrouting and overly restrictive admission, alongside historical overacceptance. Local Rust dispatch and contextual checks are justified. This review authorizes no implementation. Separate existing-rule work excludes new semantics, parser, dependencies, applications and SQL. No unsupported infrastructure prerequisite found.

## 1. Findings

### [P3-1] Object label path coverage

Draft lines 36–37 omit compound label probes. Grammar lines 233–235 and 384 permit postfix paths. Historical `semantics.py` 42–54 validates static paths and walks every member. Treating `{a.b = 1}` as label `a` alone could miss an inaccessible `b`. Add nested visible and inaccessible labels plus a computed `a[i]` control. Require full static traversal and explicit rejection or documented hold for unsupported shapes.

## 2. Invariant analysis

Nine groups sum to 509 rows and 306 sites. Multiset replay preserves duplicate failures. Selected runtime success currently bypasses `call_sites`, but lines 18–22 explicitly preserve usage and dependency checks. Numeric, transport and union uncertainty cannot authorize silent acceptance. No fallback or irreversible retirement follows.

## 3. Risks and next action

Record P3-1 for the object checkpoint. Implementation reviews must verify actual dependency retention and paired scans.
