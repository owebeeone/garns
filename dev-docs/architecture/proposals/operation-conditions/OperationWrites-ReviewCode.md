# Operation writes — Code-axis review

**Review object:** `08702b3811ae332dceacd0982ccf052fdfccbde5`, `operation-conditions/writes.gyld.py` (draft)  
**Baseline:** GARNS `cfa8170`, SRE `aba4fdf`, member diffs and snapshot sources  
**Date:** 2026-12-25  
**Axis:** Interfaces, call paths and compatibility. Independent, adversarial, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — Two P2 findings block. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Snapshot HEAD matched before and after. Read architecture index, operator gates, writes, Rust and Python write tests, resolver diffs and `verify.py:130–169`. Ran synthetic Python resolution and JSON import probes.

## Problem, requirement provenance, and scope

Owner requested closing three write diagnostics, rerunning both examples and review. Compiler, graph, tests and SRE verification fit that scope. Draft binding and corrupted-edge expectations require localized importer corrections. Dependencies remain reference-only.

## 1. Findings

### [P2-1] Consumer constructor trusts redirected resource

`import/insertions.rs:109–120` accepts the consumer’s link without resolving its spelling. Add `More` sharing `Entries`’ record to the Python fixture. Redirect only `new Entries`’ path declaration to `More`. Import succeeds with the wrong destination. Resolve the consumer path as at line 54 and regression-test rejection.

### [P2-2] Import loses nested destinations

`construct.rs:336–380` accepts `detail.account = fresh` through a nested record. `insertions.rs:112–120` requires one field. Removing the patch and nesting `account` produced valid export followed by `E_GRAPH_FORMAT: wrong inserted identity`. Pass all segments to `field_path` and test round-trip equality.

## 2. Invariant analysis

Qualified constructors round-tripped. Cross-phase references failed with `E_NAME`.

## 3. Risks and next action

Correct both importer cases and rerun focused tests. Full examples were not independently executed.
