# UnionDefaults — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/uniondefaults.gyld.py`, GARNS d4acd932c9301989090d190be243523620c0aaf8, GWZ 4ec8e06403084ed20a3b9d013964999aa61df80f  
**Baseline:** GARNS 4e54cdd, GWZ 084854b, committed diffs and `git show HEAD:`  
**Date:** 2026-12-22  
**Axis:** Code and compatibility. Independent, adversarial, read-only. The parallel review supplied no evidence. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both HEADs unchanged at entry and exit. Read workspace instructions, architecture index, committed README, collectiontypesverdict, DRAFT, `library.rs` 637–720, `analysis/defaults.rs` 1–330 and tests. All six installed-candidate tests passed via runpy. Added in-memory check and analyze probes.

## Problem, requirement provenance, and scope

Owner requested stored union defaults following 42 new qualified-enum diagnostics. Native checks, tests and records fit that scope. DRAFT explicitly includes exact required inputs and empty collections. Local resolver fixes suffice. No parser, SQL, dependency, schema or expectation changes needed.

## 1. Findings

### [P2-1] Flattening loses exact required arms

`defaults.rs` 68–74, 147–179. Inside `world M`, `requires value s:null record R {x:null|Text default s}` fails E_TYPE in both modes. Likewise `type A=Text|Integer requires value s:A record R {x:A|Boolean default s}`. Preserve declared arms for exact comparison before flattening. Test both with `create M as m build mainBuild {world m}` and incompatible controls.

### [P2-2] Empty-object checking bypasses transparent key equivalence

`defaults.rs` 270–276. Same wrapper, `type A=Text record R {x:object[A,Integer]|Integer default {}}` fails E_CONSTRAINT twice. Direct Text passes and required `object[Text,Integer]` matches the aliased arm. Use semantic Text equivalence. Test both spellings and reject Integer keys.

## 2. Invariant analysis

Provider mismatches, reversed enum order, missing members and dependent collection shape checks held.

## 3. Risks and next action

Repair both locally and replay. Publication and Phase 5 remain separate.
