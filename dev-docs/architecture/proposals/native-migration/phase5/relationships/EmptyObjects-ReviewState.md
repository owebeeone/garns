# EmptyObjects — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/emptyobjects.gyld.py`, GWZ `fe6f2c83cebc27430aafc807aca58c440a7dbc61`, GARNS `5ab53e0d87db620a4defa365a9f95cfb2db3587f`  
**Baseline:** GWZ `6391da8`, GARNS `41c6354`, committed diffs  
**Date:** 2026-12-22  
**Axis:** State, failure direction and binding isolation. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Verified both HEADs before and after. Read workspace instructions, architecture index, review-loop, DRAFT, `uniondefaultsverdict.gyld.py`, `library.rs` 670–678, `analysis/defaults.rs` 140–370 and `test_empty_objects.py` 1–65. Installed isolated Python replay passed five tests. Receipts show 1,229 unit and 249 installed passes, 26 corpus failures.

## Problem, requirement provenance, and scope

Owner requested stored `{}` support following 458 candidate diagnostics. DRAFT Scope requires independent shape rejection and genuine dependency deferral. Local native admission, tests, evidence and managed locks fit. Parser, SQL, expectations and dependencies remain untouched. No broader prerequisites.

## 1. Findings

### [P2-1] Transparent key declarations hide fixed invalid constructors

`defaults.rs` 197–212, 257–260. Installed `snapshots` check on `module M[type T] {type K=list[T] record R {x:object[K,Text] default {}}}` returns 0 with a field-default obligation. Strict returns 3. Substituting `list[T]` directly returns 1 with `E_CONSTRAINT`. No binding can make that key Text. The resolver mistakes an unexpanded transparent declaration for an unknown shape. Follow transparent targets cycle-safely before classifying key dependency. Test both modes with single and chained aliases, including `optional[T]`, retaining pending `K=T` and accepted `K=Text`.

## 2. Invariant analysis

Mixed valid/invalid provider orders consistently failed check/analyze/recheck through two formats. Good-only passed. Recursive formats terminated. No durable writes introduced.

## 3. Risks and next action

Remediate locally and replay. Corpus acceptance remains open.
