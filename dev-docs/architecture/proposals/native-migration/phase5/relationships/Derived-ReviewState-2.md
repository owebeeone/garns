# Derived scalar publication — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/derived.gyld.py`, committed remediation `4944b2e`, 2026-12-21  
**Baseline:** GWZ `ca80ae078f12be3a93e6b6cad64523afff9db461`, GARNS `4944b2e5eb553fba9c7b7dd4d3c89b2c0fffcf1a`. Both heads verified before and after inspection.  
**Date:** 2026-12-21  
**Axis:** Restored graph integrity. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — both prior State P2 findings closed. No new findings.

---

## 0. Evidence base

Read `Derived-RemPlan.md` and `git diff 1e149d6..4944b2e` for Rust and tests. Reviewed `import.rs` 640–679 and 1795–1874, `test_graph_publication.py` 592–672. All six authorized unittest modules passed, 104 tests. Replayed mutations in memory against the updated release extension.

## Problem, requirement provenance, and scope

Owner requested Switch parity for the derived-scalar fixture. ApiCoverage16 requires callable expression syntax and references. The draft requires instance-local sibling reads. Prior imports accepted relabeled callables reading foreign fields and arithmetic missing its operator. Local Rust importer checks and regressions address both within scope. No parser, dependency, producer, ABI or inverse-order changes were necessary.

## 2. Invariant analysis

P2-1 closed. Record parentage now constrains category independently. Relabeling as predicate, operation or function while redirecting both reads to the second instance returned `E_GRAPH_FORMAT`. Tests also reject relabeling alone.

P2-2 closed. Removing both PLUS tokens and shortening their sequences failed import. Corrupting parentheses or arithmetic token spellings failed. Intact grouping, negation, multiplication, addition, division and remainder restored successfully. No durable writes changed.

## 3. Risks and next action

Accept this focused remediation. Structural checks cannot authenticate source correspondence. Separate inverse ordering and overall Switch gates remain outstanding.
