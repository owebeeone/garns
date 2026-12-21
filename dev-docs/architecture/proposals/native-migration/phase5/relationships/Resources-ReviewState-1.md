# Resources — STATE-AXIS REVIEW

**Review object:** GARNS 0252e61af5b9956be14b13c1880cc8e9fa5fea47, `phase5/relationships/resources.gyld.py`, committed candidate.  
**Baseline:** GARNS d5f2468, GWZ 5f901d09f67032b97fcaaae6cc1a6db2536afb77. Both HEADs verified unchanged before and after review.  
**Date:** 2026-12-21  
**Axis:** Checked effects, provider identity and publication. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings within scope.

---

## 0. Evidence base

Read workspace instructions, architecture index, resources, verdict, lookupverdict and Providers-ReviewState-1. Inspected `git diff d5f2468..HEAD`, `analysis.rs` 808–824, `calls.rs` 407–505, `construct.rs` throughout, `publication.rs` 68–140, historical `semantics.py` 286–299 and `collections.py` 97–110. All 99 tests across six assigned modules passed using the supplied release extension, including `atomic-writes.garns`.

## Problem, requirement provenance, and scope

The owner authorized closing Switch resource gaps. The previous reviewer demonstrated failed external alias publication. The fixture and historical writable checks establish object writes to concrete resource rows. Local Rust scheduling, checking and graph linking address both failures without dependency, parser, execution or inverse ordering changes. No new prerequisites.

## 2. Invariant analysis

In-memory probes preserved distinct `d.Rows` and `e.Rows` instances, repeated writes in authored order and chained aliases declared in either order, live and after JSON import. Specialized nested fields rejected incompatible literals. A source alias rejected writes with `E_COLLECTION_READ_ONLY`. Combining a valid write with a mistyped second write published no access edges. No durable writes or restart transitions changed.

## 3. Risks and next action

Accept this focused correction. Keep report grouping and metadata compatibility open for Switch as documented in `resources.gyld.py`.
