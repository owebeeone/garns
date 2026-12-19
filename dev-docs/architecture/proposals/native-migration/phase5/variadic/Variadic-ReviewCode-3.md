# Variadic diagnostics — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/result.gyld.py` DRAFT  
**Baseline:** GWZ `862c8d718e7091e1ec4b8fbebe29936f30ed39b4`, GARNS `b3c27ed141bccc94535ef8ae9649fd621371bda9..13fe0a3b1ebe7ec1e2d914ecf709c4c9c917b5b1`. Heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Interfaces and call paths. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2s.

## Prior-finding closure table

|ID|Disposition claimed|Verified on corrected tree|Status|
|---|---|---|---|
|P2-1|Inheritance|DE/ED 156/178, both hops|Closed|
|P2-2|Signature|Required advice, empty E_ARITY, Text succeeds|Closed|
|P2-3|Nested projection|DE/ED 247/273, three hops|Closed|

## Changed-range analysis

Since fe3bd6f, inherited child walks and formal paths match dispositions. Two local omissions remain.

## 0. Evidence base

Read committed diff, prior reports, Switch, D-23, DepthPolicy, catalogue.rs:427–456, execution.rs:256–306. Eight unittests passed. variadic.py verified 834 selections without replay.

## Problem, requirement provenance, and scope

Owner requires original M across bare forwarding. Scheduler projection replaces bracket attribution. Local Rust diagnostics suffice. Parser and dependencies remain reference-only.

## 1. Findings

Use `test_nested_receivers_keep_each_capture` prefix and Test wrapper. Both orders, live, JSON and library collapse each pair to 80.

### [P2-4] Inherited module actual skipped

`db/capture.rs:136` ignores nested-only inputs. `module Base[module Z]{public alias Q=Z} module H[...Ys] inherits Base[F[Ys...]] {}` with `H[M].Q.R`. Project Z’s children. Assert 202/226 and Ys/Xs.

### [P2-5] Forwarding loses relative path

`db/capture.rs:183–230` handles relative paths only before following segments. `module Base[...Ys]{public alias Q=F[Ys...]} module H[module Y] {public alias R=Y.Q.R}` with `H[Base[M]].R`. Preserve Ys’s relative path. Assert 210/238 and both hops.

## 2. Invariant analysis

348/219 and exclusive five at 132 with Good reuse passed.

## 3. Risks and next action

Hold acceptance pending projection correction.
