# Native migration plan — Safety-axis review

**Review object:** `garns/dev-docs/architecture/proposals/native-migration/plan.gyld.py`, draft dated 19 December 2026  
**Baseline:** GWZ `b9bb6cff4921a97ebb9d630d06edf3f2a487add1`, GARNS `c6e9ec20e5f79b9603b59e606af0aad3268be0d1`  
**Date:** 19 December 2026  
**Axis:** Degraded operation, privacy, scope and irreversible transitions. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings. Applies to planning only.

## 0. Evidence base

Verified both HEADs before and after inspection and matched the GWZ lock. Read committed plan lines 1–75 via `git show`, workspace and member instructions, architecture index, current application requirements and purpose outcomes, compact resolver measurements, `reviews.tsv` rows 884–887, `analysis.py` lines 93–150, `adapter.py` lines 275–287 and `resolved_graph.rs` lines 550–616. No builds or tests.

## Problem, requirement provenance, and scope

The owner requires Rust-only language processing for performance. Python analysis still constructs `Resolver` and rejects packs. The graph adapter calls that path. Existing native library and application functions accept source strings, leaving loaded-CST acceptance unproven. The plan probes these functions first and rejects reopening input. No dependency or infrastructure change is presumed necessary. Only architecture records, evidence and managed locks are authorized. Drivers, migration execution and external dependencies remain reference-only.

## 2. Invariant analysis

1. Historical Python output cannot settle variadics. Three disputed cases require independent closure before switching.
2. Invalid input cannot publish configuration. Loaded-CST failure tests trap reparsing.
3. Both caller orders test privacy leaks and cache poisoning. Strict completion rejects pending work.
4. Selected analysis distinguishes unused errors from failed dependencies and incomplete worlds.
5. Incompatible builds cannot fall back. Graph version rejection precedes linking. Missing fixture evidence blocks deletion.
6. Retirement follows reviewed parity and repeats installation, performance and output checks with deliberate boundary violations.

## 3. Risks and next action

Scaling evidence alone cannot establish end-to-end improvement. Seek separate authorization for inventory and measurement before implementation.
