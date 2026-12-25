# PercentageImplementation — State-AXIS REVIEW

**Review object:** GARNS/SRE 9f2aa41344f7b4c4ca522b1dde23540aa9885d4b, percentages.gyld.py draft  
**Baseline:** f339833, git show  
**Date:** 2026-12-25  
**Axis:** State, independent, adversarial, read-only.

**Verdict: NO-GO** — three P2 findings. I pre-commit to GO upon verified closure.

## 0. Evidence base
HEAD matched twice. Read architecture index, operators.gyld.py, percentage tests and code below. Ran synthetic Python resolution/import probes.

## Problem, requirement provenance, and scope
Owner requested typed scales and committed reads to avoid double counting. Local GARNS compiler/graph corrections suffice. SRE repairs authorized, dependencies reference-only.

## 1. Findings

### [P2-1] Constraint bypass
`analysis/carrier.rs:32–40` follows wrappers to Integer. `public type Rate = Integer requires $ <= 1 public const C: Rate = 100` resolves despite failed proof. Import rejects it. Reject constrained wrappers or prove all layers. Test unused declaration rejection.

### [P2-2] Grouped input
`import/arithmetic.rs:217–225` rejects compiler-produced `intent Rate: Integer requires ($) <= 100` with `C: Rate = 100`. Unwrap grouped inputs and round-trip both operand orders.

### [P2-3] Phase erasure
`import.rs:1037–1047` trusts section kind. Change after_commit syntax kind and expression syntax_kind to `grouped`. Import succeeds without AfterCommit. Require phase tokens under operation_section and regression-test rejection.

## 2. Invariant analysis
Single-sided syntax mutation failed closed.

## 3. Risks and next action
Runtime deferred. Recheck all three probes.
