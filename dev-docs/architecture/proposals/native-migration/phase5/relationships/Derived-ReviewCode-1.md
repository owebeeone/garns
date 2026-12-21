# Derived scalar publication — CODE-AXIS REVIEW

**Review object:** GARNS 1e149d6a1c1182a146611f5f608554c4f35e8aa9, relationships/derived.gyld.py draft  
**Baseline:** GARNS 4c1652c, GWZ 764ffef1ad8b1d002d4f9bac9cdaf3bb841c0442. Read directly and by git diff. Both heads verified before and after.  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read resolved_graph/{__init__,api}.py cold, workspace rules, architecture index, derived and both relationship verdicts, ApiCoverage16, adapter.py:260, model.py:155–156, fixture and candidate diff. All six specified unittest modules passed 103 tests. Exercised live and imported views in memory.

## Problem, requirement provenance, and scope

Owner-directed Switch parity requires the failing derived-scalar fixture to expose typed callable bodies and selected sibling references. Rust checking, publication, transport, ABI and tests fit this boundary. Existing syntax suffices. Parser, dependencies, SQL and Retirement remain outside scope.

## 1. Findings

### [P2-1] Arithmetic import discards operator structure during validation

`native/resolver/src/resolved_graph/import.rs:1787–1837` checks operand types and counts while skipping tokens. In fixture JSON remove the middle `sum` syntax sequence item, set length to `"2"` and delete its PLUS node. `from_graph_json` accepts two adjacent paths without an operator. Changing PLUS text to `and` also succeeds. Consumers cannot recover the computation promised by `Expression.syntax`. Validate alternating operands and exact permitted operator tokens per grammar.lark:204–205. Reject both mutations for sums and products and retain valid mixed operators.

## 2. Invariant analysis

Two-instance tests preserved sibling identity and rejected foreign references. Grouping, negation, arithmetic, Text and Boolean round-tripped.

## 3. Risks and next action

Correct local import validation and rerun both reviews. Broader Switch gates remain separate.
