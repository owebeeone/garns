# CombinedRuntime — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/combinedruntime.gyld.py`, GARNS ba2fdb305fc54cf91a2728e9975fef306551cabf, GWZ 211e52cdb76f127c7c589c3abd635b9fcd91369f  
**Baseline:** GARNS dbb499d, GWZ 2de99e5, committed diffs and source inspection.  
**Date:** 2026-12-22 AEDT  
**Axis:** Runtime checking and graph compatibility. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — five local P2 defects.

## 0. Evidence base

Verified both HEADs unchanged before and after. Read workspace rules, architecture index, review-loop instructions, DRAFT, emptylistsverdict, `runtime_parity.rs` 1–290 and sources below. Logs showed 1235 unit and 255 installed passes. Used installed isolated Python with `parse_document`, `snapshots`, `check(False)`, `analyze`, `checked_graph` and `from_graph_json` in the test’s Demo wrapper. Every counterexample passed both reports.

## Problem, requirement provenance, and scope

Owner authorized combined Phase 5 runtime parity following unsupported clock and expression diagnostics. DRAFT requires explicit rejection outside supported shapes, checked identity and graph compatibility. Local Rust checker, importer, tests, records and managed pins suffice. No parser, SQL, dependency or historical expectation change required.

## 1. Findings

### [P2-1] Clock selector skips sibling expressions

`analysis/construct.rs:18–26` finds a selector anywhere directly inside the expression. Replace `Logs for id` in the clock test with `Logs for id and missing`. The unresolved operand disappears. Require exactly one direct selector. Test both `and` and `or` against the valid original.

### [P2-2] Query lookups bypass lexical bindings

`analysis/runtime.rs:595–608`, `analysis/calls.rs:54–58,748` resolve outer declarations despite local parameters. Rename `k` to `Links` in the related query including uses, or use `query measure(convert:Text){show convert("a")}` with the test host. Both live graphs fail reimport with “missing or redirected parameter reference”. Check active parameters and aliases before outer lookup. Reject both collisions and round-trip renamed controls.

### [P2-3] Host dispatch bypasses derived declaration checks

`build/library.rs:598–599`, `analysis/calls.rs:880–905` accept `requires pure function echo(raw:Text):Text derived Missing as z=echo("hello")`. The unresolved type survives round-trip. Apply `runtime.rs:49–57` before dispatch. Reject this and `z.foo` consistently with literal bodies.

### [P2-4] Row ordering depends on operand direction

`analysis/runtime.rs:994–1001` checks only the first operand. With test ROWS, `query find(k:identity[Items]){select {Items as r where k<r}}` round-trips while `r>k` fails. Reject ordering with either row operand. Test both directions and retain equality.

### [P2-5] Import compares declaration IDs for equivalent carriers

`import.rs:2009` rejects `type T=Integer record Item {a:T b:Integer derived same=a==b}` with “invalid derived expression”. Compare checked carrier equivalence recursively. Test this and `optional[T]` against `optional[Integer]`, preserving mismatch rejection.

## 2. Invariant analysis

Reordered named predicate arguments and guarded `every` round-tripped. Incorrect optional field aliases and wrong host literal arguments failed correctly.

## 3. Risks and next action

Remediate together and rerun both reviews. Handler publication remains explicitly limited.
