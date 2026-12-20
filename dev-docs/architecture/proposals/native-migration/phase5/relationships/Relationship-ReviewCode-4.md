# Relationship publication — CODE-AXIS REVIEW

**Review object:** GARNS 5362ab8d8bb4e36330917b25da40e9fc056697d7, phase5/relationships/result.gyld.py DRAFT  
**Baseline:** GARNS b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a, GWZ 9ad71ee2118dc3378c5e80febbedc82549ec63a9. Root sources and Git diffs. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Code and API surface. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero open findings for focused relationship publication.

## Prior-finding closure table

|ID|Claim|Verified on corrected tree|Status|
|---|---|---|---|
|1 Code P2-1|Fixed|Both resource alias spellings round-trip|Closed|
|1 State P2-1|Fixed|Stripped alias rejected|Closed|
|1 Both P2-2|Fixed|Keyword names preserve absent properties|Closed|
|2 Code P2-1|Fixed|Foreign-world swap rejected|Closed|
|2 Code P2-2|Fixed|Cloned other type rejected|Closed|
|2 State P2-1|Fixed|Cloned parent type rejected|Closed|
|3 Code P2-1|Fixed|Original left12.garns returns `[0,1]` twice|Closed|

## Changed-range analysis

Since 9611ac3 only inverse indexing, its two callers, regression and review evidence changed. The local correction uses existing root and declaration positions. No wire or public interface change.

## 0. Evidence base

Read API documentation cold, rules, architecture index, Switch, checkpoint, draft, prior reports, remediation through RemPlan-3 and Rust changes. All 82 prescribed tests passed. Independently replayed the original ordering failure and 29 filename variants.

## Problem, requirement provenance, and scope

Owner requires live/imported relationship parity. Checkpoint failures justify retaining checked edges and extending transport and readers. Switch ordering fidelity warrants the local correction. Parser, backend and dependencies remain reference-only.

## 2. Invariant analysis

Checkpoint plain, modified, Text and component controls agreed across snapshot, source and restored routes. Equal-path inverse ordering survived every replay. Documented accessors were discoverable.

## 3. Risks and next action

Record focused acceptance. Carry unrelated unused alias publication into Switch reconciliation. Overall Phase 5 remains unassessed.
