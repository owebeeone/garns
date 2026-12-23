# Diagnostics — STATE-AXIS REVIEW

**Review object:** GWZ `58e5592bfd2b6c2e62482c845d6546c688e6be24`, garns `d12efe2732d1118d3223bc37974b42c4839bc12d`, candidate  
**Baseline:** GWZ `a1a927b5856be27967c8eb67c0b46acc6a63cea1`, garns `d85af31b1851434db41bf2cd7097d27d739813ff`, immutable `git show/diff`  
**Date:** 2026-12-24 AEDT  
**Axis:** Recovery, retained state and diagnostic integrity. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings. I pre-commit to GO on a revision resolving P2-1 through P2-3 as specified.

---

## 0. Evidence base

Verified both tuples and lock pin at start and end. Read workspace instructions, architecture index, review-loop, Phase 6 diagnostics, seven, triadtriage, acceptance18 and complete diff. `g/clean/bin/python -IB` reproduced candidate vectors for 1,456 historical inputs including all 141 ledger cases. Row 1457 lacks source text.

## Problem, requirement provenance, and scope

The owner’s diagnostics mandate covers corrected acceptance and independent fault accuracy. Native declaration, engine, resolver, synthetic tests, Gyld evidence and GWZ pin stayed within scope. Local remedies suffice. Python, grammar, SQL, formatter, applications and dependencies remain reference-only.

## 1. Findings

### [P2-1] Guard reporting loses grouped failures

`library.rs:998–1000`, `facade.rs:178–184`, `db/arguments.rs:164–166`. Check

```text
module Provider {} module F[module M] {}
specialize[module M] module F[M] requires supports(object[Unknown,Missing]) {}
```

Only generic E_NAME at Unknown survives. Append `create F[Provider] as selected` and Unknown appears twice alongside Missing. Expand guard groups before rendering. Assert each name once with and without creation, preserving related owners.

### [P2-2] Read-only recovery drops invalid sibling targets

`analysis/calls.rs:811–848,1209–1211`. Check

```text
module M {record R {id:Text} source S of R {key(id)}
operation w(p:Text) {effects {remove S,p where true}}}
```

Either order reports only E_COLLECTION_READ_ONLY. Removing S reveals independent E_TYPE for filtered parameter mutation. Preserve per-target parameter checks during recovery. Test both orders and isolated targets.

### [P2-3] Shared override lookup misses inherited providers

`library.rs:1465–1472`. Check

```text
module Base {public replaceable type Item=Text}
module Mid inherits Base {} create Mid as mid
module Child {public shared inherit mid public override type Item=Integer}
```

E_OVERRIDE_MISSING contradicts successful `public type X=Item` lookup. Sharing Base directly gives E_SHARED_OVERRIDE. Traverse visible inherited providers with cycle protection. Test both paths and genuinely absent members.

## 2. Invariant analysis

All 18 outcomes held, including both strict pending exits. Distinct renamers blocked proposals, re-exported aliases produced one, duplicate mappings stayed unwritable and wrong backends produced none. Static siblings and selected target identity survived. No new durable writes.

## 3. Risks and next action

Row 1457 remains independently unverified. Remediate the three localized failures and rerun focused controls.
