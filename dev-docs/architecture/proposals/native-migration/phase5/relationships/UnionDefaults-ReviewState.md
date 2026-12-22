# UnionDefaults — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/uniondefaults.gyld.py` and implementation at GARNS `d4acd932c9301989090d190be243523620c0aaf8`, GWZ `4ec8e06403084ed20a3b9d013964999aa61df80f`.  
**Baseline:** GARNS `4e54cdd`, GWZ `084854b`, committed diffs and architecture index. Both heads verified unchanged at start and finish.  
**Date:** 2026-12-22  
**Axis:** State admission, recovery and order. Independent, adversarial, read-only. Peer-blind parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Read workspace instructions, review-loop, collectiontypesverdict, DRAFT, `library.rs` 638–719, `analysis/defaults.rs` 1–327 and `test_union_defaults.py` 1–68. Installed `python -I -B` passed all six tests via runpy. Additional synthetic probes below.

## Problem, requirement provenance, and scope

Owner requested stored union defaults after 42 qualified enum failures. Rust admission, tests and records fit that scope. DRAFT Scope explicitly covers exact required inputs. Local correction suffices. No parser, SQL, dependency, expectation or infrastructure changes required.

## 1. Findings

### [P2-1] Flattening erases exact required input alternatives

`defaults.rs` 68–73, 145–179 checks required input equivalence only against flattened leaves. `module M {type A=null requires value s:A record R {x:A|Boolean default s}}` returns `E_TYPE` from `check(True)` despite the exact declared arm. Reversing arms fails identically. Substituting `optional[Text]` or `Text|Integer` for `null` also fails. `x:A` passes throughout. Preserve declared alternatives for required-input comparison before flattening. Regress all three shapes in both orders and retain incompatible-input rejection.

## 2. Invariant analysis

Analyze/check/analyze preserved provider distinctions, `E_MEMBER`, scalar and list outcomes across arm order. Generic probes deferred unresolved matches and rejected scalar defaults against `list[T]|Text`. No durable writes introduced.

## 3. Risks and next action

Graph publication remains separate. Remediate and replay P2-1 before focused acceptance.
