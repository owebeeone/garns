# EmptyObjects — CODE-AXIS REVIEW

**Review object:** `phase5/relationships/emptyobjects.gyld.py` DRAFT, GARNS `5ab53e0d87db620a4defa365a9f95cfb2db3587f`, GWZ `fe6f2c83cebc27430aafc807aca58c440a7dbc61`.  
**Baseline:** GARNS `41c6354`, GWZ `6391da8`, committed diffs and `git show HEAD`.  
**Date:** 2026-12-22  
**Axis:** Code, compatibility and resolver behavior. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, review-loop, DRAFT, uniondefaultsverdict, `library.rs` 670–676, `analysis/defaults.rs` 1–375 and `test_empty_objects.py` 1–65. Inspected unit and installed logs (1229 and 249 passing). Ran isolated installed Python synthetic checks.

## Problem, requirement provenance, and scope

Owner requested stored `{}` support following 458 outstanding diagnostics. The DRAFT requires rejecting independently wrong shapes. Local native admission, tests, evidence and managed locks suffice. Parser, SQL, dependencies and expectations remain untouched. No additional prerequisites.

## 1. Findings

### [P2-1] Transparent aliases conceal impossible dependent keys

`analysis/defaults.rs` 197–212, 258–260. `builtin_application` misses transparent `Declared` wrappers when classifying keys. Check `module M[type T] {type K=list[T] record R{x:object[K,Text] default {}}}`. Normal, strict and repeated normal exits were 0/3/0 with a field-default obligation. Inline `list[T]` correctly yields `E_CONSTRAINT` immediately. No binding can make this key Text. Unused invalid definitions therefore pass. Follow transparent targets cycle-safely before classifying key shape. Test single and chained aliases of list, optional and object against inline forms, preserving pending `K=T` and successful Text binding.

## 2. Invariant analysis

Cyclic formats terminated. Valid object siblings succeeded. Projected format carriers distinguished Text from objects. Reversing good/bad bindings retained one constraint error.

## 3. Risks and next action

Remediate P2-1 and replay. Application acceptance remains open separately.
