# NullableDefaults — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/nullabledefaults.gyld.py` DRAFT and code  
**Baseline:** GWZ 5d23726..1403be0e4d2f849d00d2e72950dfbdac5892091e, GARNS 38676f7..8df881455fc76dd4f391b87bf17d380b755cf694, committed diffs. Both HEADs verified twice.  
**Date:** 2026-12-22  
**Axis:** State. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace rules, architecture index, constant plan and verdict, validation verdict, comparison ruling, Rust diff, `tests/test_nullable_defaults.py` and logs. Installed suite passed 268. Unit log shows one parser timing failure. Ran isolated installed snapshot probes.

## Problem, requirement provenance, and scope

Owner authorized existing-rule Rust default corrections, tests and records. Step 6 requires present optional items to use their payload. The comparison ruling makes transparent aliases equivalent. Local normalization suffices without dependency or policy changes.

## 1. Findings

### [P2-1] Transparent wrappers stop list descent

`analysis/defaults.rs:464–472` misses transparent `Declared` targets. `world W {type O = optional[Text] record R {x:list[O] default ["s"]}} create W as w build mainBuild {world w}` fails check/analyze/check with E_CONSTANT_OPERAND_TYPE at 1:62. Inline `optional[Text]` passes. Follow transparent targets at each descent. Regress both forms and outer list aliases, retaining item-position rejection of `[1]`.

## 2. Invariant analysis

Generic union rebinding distinguished optional from required. Nested mismatches located the offending item. `[null]` remained unsupported.

## 3. Risks and next action

Graph publication remains separate. Correct carrier descent and repeat review.
