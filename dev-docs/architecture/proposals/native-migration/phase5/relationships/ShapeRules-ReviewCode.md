# ShapeRules — CODE-AXIS REVIEW

**Review object:** DRAFT `relationships/shaperules.gyld.py`, GARNS 887c76d994bf27893d8de1ceba2af2dba4e1d7e5, GWZ 2015dfefced932631ec346bf4cc7dc9556b99bad.  
**Baseline:** GARNS 63bdce4, GWZ 7da97a8, committed diffs.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, translations verdict, shape draft, carrier rules, resolver diff, grammar lines 97–109, `tests/test_shape_rules.py` and six-test passing receipt. Probed installed release using isolated Python snapshots.

## Problem, requirement provenance, and scope

Owner requires consistent concrete inverse checks and rejection of malformed matching record defaults despite JSON. Native resolver, tests and evidence suffice. Parser, host, application, dependencies and SQL remain untouched. No additional prerequisites.

## 1. Findings

### [P2-1] Library prefilter misses block modifiers

`build/library.rs:755–759` scans only immediate modifiers. `library/analysis.rs:983–996` reads `field_block` too. In the test world wrapper, `record R {use Integer as x {inverse items}}` returns clean `check()` but `analyze("a")` reports `E_INVERSE_ROLE`. This leaves the original consistency defect open for `use_field`. Share modifier extraction or remove the prefilter. Test repeated checks and analysis with this case and valid `use identity[Rows] as x {inverse items}`.

## 2. Invariant analysis

Direct inverse rejection, applied generic rejection and nested positive integer constraints including optional and list forms held. Existing noninteger runtime predicate limitations remain separate.

## 3. Risks and next action

Repair the local prefilter and rerun both modes. Full suites remain unverified here.
