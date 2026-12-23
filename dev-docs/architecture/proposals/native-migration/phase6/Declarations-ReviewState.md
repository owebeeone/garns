# Declarations — STATE-AXIS REVIEW

**Review object:** GWZ `1a080a478022befa516994f0374d598c835fef2e`, garns `518600e53c27fe03e132453263b51f999685e52a`, Phase 6 declarations checkpoint, pending review.
**Baseline:** GWZ `a58f049269009baf53df505a0efa46effbc190a4`, garns `47e28905a32fa6a26b362f8ca561df518073489b`, via `git show` and `git diff`.
**Date:** 2026-12-23
**Axis:** Fail-closed selection and deferred obligations. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on resolving P2-1 as specified.

---

## 0. Evidence base

Verified immutable tuples and pin at both ends. Read workspace instructions, architecture index, DeclarationCoverage, declarations.gyld.py, six-file diff and baseline control flow. Ran candidate wheel in-memory probes with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner authorized 61 declaration differences, tests and review. Native checking, synthetic controls, evidence and pin suffice. Dependencies remain reference-only. No authority to discard existing deferred guards.

## 1. Findings

### [P2-1] Selected analysis suppresses unresolved trait guards

`native/resolver/src/resolved_graph/build/library.rs:1626–1644` exempts open trait guards from obligations. Baseline `library.rs:484–495,1577–1595` retains them, preventing publication through `library/analysis.rs:192–199,224–225`.

```garns
module Host {public trait F[value N:Integer] requires evaluate(N>0) {}}
world App {public create Host as a}
create App as app build mainBuild {world app}
```

Candidate `check(True,128)` retains pending guards. `analyze("main")` returns complete, exit 0, no obligations. `checked_graph("main")` succeeds without evidence for N. Restore pending selected trait guards. Correct `simple_templates.rs:40–60` and assert exit 3, guard obligation and `E_INCOMPLETE` above.

## 2. Invariant analysis

False concrete guards, missing specialized field types and selected unsupported recipe/profile bodies failed closed. No durable writes changed.

## 3. Risks and next action

Rerun the open-guard counterexample and selection controls after correction.
