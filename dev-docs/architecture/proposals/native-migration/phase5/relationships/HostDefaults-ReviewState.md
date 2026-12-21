# HostDefaults — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/relationships/hostdefaults.gyld.py`, DRAFT and implementation at GARNS `7ebef5798a4df9e12bdc1cf377294173079d03da`, GWZ `c77d21d8a703510f5dac80d7f6c5ab8fbc3be11d`.  
**Baseline:** GARNS `59938dc`, GWZ `a0db13d`, committed diffs and `git show HEAD:`. Both heads verified unchanged at start and finish.  
**Date:** 2026-12-22  
**Axis:** State, independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace instructions, architecture index, recordrulesverdict, draft, production diff and `test_host_defaults.py` lines 1–67. Logs show 216 installed and 1196 unit passes. Ran isolated release-wheel snapshot probes with `-I -B`.

## Problem, requirement provenance, and scope

Owner-directed shared compiler parity covers incorrect constant resolution of runtime defaults and preserving open obligations. Reusing Rust slot checking is localized and authorized alongside tests and records. Parser, SQL, dependencies and historical expectations remain untouched. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Dependent supplied arguments silently pass require-complete

`library/analysis/calls.rs` lines 729–747 and 879–881 check dependency only on expected parameter types and discard successful dependent values. Try `module M[type T,value V:T] {requires pure function f(x:Text):Text record R {id:Text default f(V)}}`. Repeated `check(True)` returns complete, pending zero, exit 0. Appending `export create M[Integer,1] as item` exposes `E_CONSTANT_OPERAND_TYPE` at 1:95. Retain an obligation for unresolved actual arguments. Test open strict exit 3, ordinary pass, incompatible binding failure and compatible `M[Text,"a"]` ordinary success.

## 2. Invariant analysis

Unknown names and incompatible literals failed in library and selected checks. Open expected types retained obligations. No durable writes changed.

## 3. Risks and next action

Remediate the local omission and replay the counterexample. Broader parity remains open.
