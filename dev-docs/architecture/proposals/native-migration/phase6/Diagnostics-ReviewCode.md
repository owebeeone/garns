# Diagnostics — CODE-AXIS REVIEW

**Review object:** Phase 6 candidate GWZ `58e5592bfd2b6c2e62482c845d6546c688e6be24`, garns `d12efe2732d1118d3223bc37974b42c4839bc12d`.  
**Baseline:** GWZ `a1a927b5856be27967c8eb67c0b46acc6a63cea1`, garns `d85af31b1851434db41bf2cd7097d27d739813ff`, via `git show/diff`.  
**Date:** 2026-12-24 AEDT  
**Axis:** Code, call paths and compatibility. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — Three P2 findings block.

---

## 0. Evidence base

Verified immutable tuples and pin twice. Read complete diffs, workspace instructions, architecture index, review-loop, phase6 diagnostics, seven, triadtriage and acceptance18. Ran installed `clean/bin/python -IB` in-memory probes and replay. All 1,456 available inputs preserved acceptance. Line 1457 contains null sources.

## Problem, requirement provenance, and scope

Owner-directed compiler repairs and diagnostic accuracy require independent sibling errors and concrete argument locations under `diagnostics.gyld.py` Mandate and Controls. Native resolver, engine, declaration helpers, tests, evidence and pin stayed authorized. Local remedies suffice. Python, syntax, SQL, formatter, applications and dependencies remain reference-only.

## 1. Findings

### [P2-1] Guard reporting discards grouped errors

`library.rs:997–1000`, `facade.rs:178–184` route guards through single-error reporting. Check

```garns
module F[module M] requires supports(object[Missing,Absent]) {}
```

Only column 45 survives, unnamed. Appending `module Provider {} create F[Provider] as selected` duplicates column 45. Expand groups before guard reporting. Assert both names exactly once with and without creation.

### [P2-2] Nested groups lose outer siblings

`engine/src/db/arguments.rs:18–37` skips grouped failures.

```garns
alias Test=object[object[Missing,Absent],Third];
```

Only Missing and Absent appear. Compose independent presentation groups while preserving causal classification. Assert all three names and locations.

### [P2-3] Forwarder alias collapses concrete locations

`engine/src/db/arguments.rs:109–122` requires direct owner lookup.

```garns
module Shape {public type Key=Text}
module Source {}
module Check[module Data:Shape.Surface] {}
module Bridge[module Payload] {create Check[Payload] as inner}
alias Bridge as F
create F[Source] as one
create F[Source] as two
```

One error blames Payload. Resolve transparent aliases when tracing arguments. Assert two Source primaries with forwarding notes, matching direct Bridge.

## 2. Invariant analysis

All 18 prior outcomes held, including both strict pending exits. Forwarded predicate, specialized target identity and invalid default controls passed. No command surface changed.

## 3. Risks and next action

Remediate together and rerun counterexamples. Separately, replay 826 still diagnoses structural label `field` even after replacing `Missing` with `Text`. Investigate label lookup independently. This predates the candidate and does not block these repairs.
