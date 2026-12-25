# OperatorImplementation — CODE-AXIS REVIEW

**Review object:** `garns/` and `sre/` at `dee2ed69ca4e5266a4f490e8fd31a63c8d08fc1b`, DRAFT `implementation.gyld.py`  
**Baseline:** GARNS `021de70` plus guard work. Both components inspected in the isolated snapshot.  
**Date:** 2026-12-25  
**Axis:** Interfaces, call graphs and compatibility. Independent, adversarial, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — three P2 findings block.

## 0. Evidence base

`git rev-parse HEAD` matched before and after. Read architecture index, operator contract and gates, implementation lines 7–10, grammar 42–43, declaration linker, runtime dispatch, graph importer, Python records, focused tests and SRE verifier. Probed synthetic sources through `resolve_application_sources` and `from_graph_json` using the supplied release.

## Problem, requirement provenance, and scope

Owner authorized scoped assignment repair, ordered overloads, graph transport, tests and SRE reruns. Existing name loss and mixed-unit rejection justify compiler changes. Local graph corrections suffice. Dependencies remain reference-only.

## 1. Findings

### [P2-1] Import loses guard narrowing

`import/arithmetic.rs:58–63` reads the original parameter type. With `+(A,B):A`, `a:A,b:optional[B]`, `require { b != null and a >= a + b }` exports successfully but reimport rejects selection. Replay proven narrowing and regression-test roundtrip plus unguarded rejection.

### [P2-2] Transparent aliases break v2

`import.rs:873–878` requires direct intent nodes. `public type T = A`, parameter `a:T`, assignment `x = a` roundtrips until adding even unused `+(A,B):A`. Import then rejects parameter ownership. Normalize transparent types consistently and test both `type` and `value` aliases.

### [P2-3] Removing a table disables fold validation

`import/arithmetic.rs:86–102` accepts `x = a + b` after deleting A’s signature table, deleting arithmetic and nulling result type while retaining `-(B,B):B`. Require checked evidence for nominal writes independently of surviving signatures. Reject this mutation under the graph gate.

## 2. Invariant analysis

Grouped chains roundtripped. Wrong destinations, missing names and unguarded optionals failed appropriately.

## 3. Risks and next action

Correct and retest importer parity before acceptance. Runtime remains deferred.
