# Variadic diagnostics — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/result.gyld.py` DRAFT  
**Baseline:** GWZ `d0b598b0ab1cec86d00343f8a69a54eb6a108d14`, GARNS `b3c27ed141bccc94535ef8ae9649fd621371bda9..18c0045a9eba3028a93146e5d2091034f39e904a`. Heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Interfaces and call paths. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Disposition claimed|Verified on corrected tree|Status|
|---|---|---|---|
|P2-1|Inheritance|156/178|Closed|
|P2-2|Signature|Required advice, empty E_ARITY, Text succeeds|Closed|
|P2-3|Nested projection|247/273|Closed|
|P2-4|Inherited formal|202/226|Closed|
|P2-5|Relative path|210/238|Closed|

Replacement reviewer replayed both orders, live, JSON and library.

## Changed-range analysis

Since `13fe0a3`, inherited formal projection and relative path resolution match dispositions. One adjacent omission remains.

## 0. Evidence base

Read committed diff, prior reviews, Switch, D-23, DepthPolicy, catalogue.rs:427–456, execution.rs:260–306. Eight unittests passed. variadic.py verified 834 selections without replay.

## Problem, requirement provenance, and scope

Owner requires original M through bare forwarding. Rust projection replaces bracket attribution. Local correction suffices. Parser and dependencies remain reference-only.

## 1. Findings

### [P2-6] Inherited lexical module loses enclosing binding

`native/engine/src/db/capture.rs:184–187` retains only direct captures. Use `test_nested_receivers_keep_each_capture` prefix and wrapper with `module Base[module Z]{public module I {public alias Q=Z}} module H[...Ys] inherits Base[F[Ys...]] {}` and `H[M].I.Q.R`. DE/ED live, JSON and library collapse both callers to 80. Direct `Base[F[M]].I.Q.R` works. Preserve Z’s nested bindings across I. Assert 220/246 and Ys/Xs across views.

## 2. Invariant analysis

348/219, exclusive five at 132 and Good reuse passed.

## 3. Risks and next action

Stop at the remediation cap and return P2-6 to the owner.
