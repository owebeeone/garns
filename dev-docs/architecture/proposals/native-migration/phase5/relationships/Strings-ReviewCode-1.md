# Runtime predicate strings — CODE-AXIS REVIEW

**Review object:** GARNS 1a2744e9baa5d0d9f9337f4c792cb617c8905d5a, DRAFT phase5/relationships/strings.gyld.py, 2026-12-21  
**Baseline:** GARNS 11f0d05, GWZ 0d8ce5fe796993086d24897560f2e80a7d2eeb7c. Read working sources and `git diff 11f0d05 HEAD`. Both heads verified before and after.  
**Date:** 2026-12-21  
**Axis:** Code and graph API surface. Independent, adversarial, read-only. No reliance on the parallel axis. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Read resolved_graph/{__init__,api}.py cold, workspace instructions, architecture index, Strings, relationship and lookup dispositions, and literal FollowUp. Inspected build.rs 14–28, runtime.rs 1–end, publication.rs 300–434, calls.rs 410–479, values/evaluate.rs 245–249 and test_graph_publication.py 322–380. All six assigned unittest modules passed, 101 tests. Exercised public source resolution, literal traversal, JSON import and SQL lowering in memory.

## Problem, requirement provenance, and scope

The owner requested closing the Switch raw-tab defect. Literal FollowUp documented successful publication without a value, violating `LiteralExpression.value`. Matching native JSON decoding and `Constant::text` locally addresses the producer failure. Importer validation alone cannot protect live consumers. Changes remained within Rust runtime checking, publication, tests and decision records. No new prerequisites, parser, backend, dependency or inverse-order changes.

## 2. Invariant analysis

Raw tabs failed at the quoted token, including after a valid escape and inside `length`. Host-call arguments also rejected raw tabs. Paired surrogates and escaped tabs produced identical values and SQL across live and restored graphs. The producer retains values by declaration, environment and syntax identity and fails closed when unannotated decoding fails. No public interface change.

## 3. Risks and next action

PostgreSQL still rejects decoded NUL as expected. Accept this focused correction only and continue separate Switch checks.
