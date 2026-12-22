# Runtime948 — CODE-AXIS REVIEW

**Review object:** GARNS `ebc85eed1d331a12386232a0d527a623287b4461`, DRAFT `phase5/relationships/runtime948.gyld.py`  
**Baseline:** GARNS `5ca8c15`, GWZ `fd66b11` to `aeca86492eda59720628284e0496f69929fd3251`. Both HEADs verified before and after.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read committed diffs, README, architecture index, parity948/runtime and repair948verdict records, `tests/test_runtime_repairs.py:1–77`, five passing focused results. Probed installed isolated release with synthetic inputs.

## Problem, requirement provenance, and scope

Owner-approved parity948 addresses missing validator checks, empty markers and required relationship navigation. Resolver, tests, records and managed lock stayed within authorization. Existing graph format suffices. No external prerequisites.

## 1. Findings

### [P2-1] Intermediate relationship accepts contradictory result type

`native/resolver/src/resolved_graph/import.rs:2323–2334` validates the hop declaration but ignores its expression type. In `RuntimeRepairs.query`, copy the projection’s Text `result_type` onto the intermediate `.parent` postfix expression, whose field declares `identity[Rows]`. `from_graph_json` accepts and reserializes this contradictory checked fact. Enforce the producer’s absent intermediate type or validate any supplied type against the field. Add this mutation expecting `E_GRAPH_FORMAT` alongside intact round-trip coverage.

## 2. Invariant analysis

Two-hop required navigation and explicit identity declarations round-tripped. Wrong intermediate declaration, list traversal and alias collision were rejected. Context predicate checked successfully. Empty marker dispatch excludes guards and members.

## 3. Risks and next action

Repair the local importer gap and rerun focused review. Broader parity remains outside this verdict.
