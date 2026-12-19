# Phase 3 — CODE-AXIS REVIEW

**Review object:** GARNS 0457fdd2a4eaf42442116672c5729eaf3d9dca53..3ff2fd36209032c36036ec5efe1baeeb610b11e9, phase3/result.gyld.py candidate  
**Baseline:** GWZ a28b8b9148b6454271e464fd7e0c4ade1c934845 and GARNS candidate verified before and after.  
**Date:** 2026-12-19  
**Axis:** Code, independent, peer-blind, read-only.

**Verdict: NO-GO** — three P2 findings. I pre-commit to GO on resolution of P2-1 through P2-3 as specified.

## 0. Evidence base

Inspected 14-file diff, workspace instructions, architecture README, application/outcomes, Library, inventory and Phase 2 verdict. Prebuilt Python 3.13 unittest discovery passed all ten library tests. Reopen failed twice. Additional synthetic snapshot.check(True) probes below.

## Problem, requirement provenance, and scope

Owner requires Rust whole-library validation including unused definitions and native reopen detection. Existing graph root selection cannot guarantee coverage. Native checker, thin CLI, tests and records fit scope. Local fixes suffice. Dependencies and drivers remain reference-only.

## 1. Findings

### [P2-1] Protected inheritance loses authorization

`native/engine/src/reference/members.rs:119–151` checks only immediate ownership. `module A {protected type T=Text} module B inherits A {} module C inherits B {public type X=T}` fails E_VISIBILITY contrary to `frontend/resolver.py:601–635`. Carry transitive requester authorization. Test success alongside rejected outside access in both orders.

### [P2-2] Invalid keys pass strict checking

`library.rs:491–499` checks only first names. `module M {record R {id:Integer} source S of R {key(id.bad)}}` and `key(id,id)` exit 0 contrary to `frontend/collection_types.py:277–301`. Validate paths, scalar eligibility and uniqueness. Require both failures and `key(id)` success.

### [P2-3] Reopen control double-counts readers

`tests/test_native_reopen.py:58–76` counted nine connections twice, duplicating different paths. Polling can reconnect before reader close, skipping normal verification. Synchronize each control read and rerun repeatedly requiring eight controls and zero normal connections.

## 2. Invariant analysis

Direct private access, unused errors, variadic origins and strict pending exits held.

## 3. Risks and next action

Remediate together. FIFO monitoring remains POSIX-specific.
