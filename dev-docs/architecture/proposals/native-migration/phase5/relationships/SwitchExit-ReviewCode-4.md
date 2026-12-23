# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `777e4272f992749cf957d44b79b6ed30f243fc86`, GWZ `44a734f343ebf7239b37cdca7c16a542c3115ff2`, DRAFT `phase5/relationships/switchexitrepair3.gyld.py`, 23 December 2026  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via `git show` and `git diff`, including repair delta from `6b97b58`. Both HEADs verified unchanged before and after review.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — four P2 findings block acceptance.

---

## 0. Evidence base

Reviewed workspace rules, architecture index, application requirements, Switch/Review, route matrix, controlling dispositions, SwitchExit ledgers, prior Code reports and remediation maps. Inspected committed README, installed help, Python routes, full repair diff and tests. Compared `routes3/isolated/bin/python -IB` with Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized native checker and publication repairs. Switch fidelity, OutputAndPending and CompleteVsPassed require preserved graph observations and unresolved-name diagnostics. Existing installations demonstrate failures. Corrections belong in GARNS native checking, publication/import and tests. No dependency, backend, grammar, infrastructure or Phase 6 prerequisite. Timing disposition stands.

## 1. Findings

Use `/virtual/a.garns` as filename, mapping key and entry for `parse_document` then `from_documents`:

```garns
world App {
 record R {id:Text X}
 resource Rows of R {identity(id) supplied unique(id) Y}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Omit unused placeholders. Every variant passes complete validated library and analysis reports, exit 0. Locations relative to `native/resolver/src/resolved_graph/`.

### [P2-1] Assignment expressions escape checking

`build/library.rs:584–595` schedules defaults but skips assignment policies. Set X to `x:Text assigned Missing on insert`. Phase 4 rejects `E_NAME`. Native publishes successfully. Same defect in `trait A {x:Text assigned Missing on insert}`. Local correction: resolve assignment expressions in their declaration frame. Require rejection on both routes and retain valid literal assignments.

### [P2-2] Resource suffix validator excludes checked syntax

`import.rs:2040–2065`, called by `build/application.rs:590–595`. Set Y to `use Text as x {default "abc"}`, `use Integer as x {assigned 0 on insert}` or `use Text as x requires evaluate(true)`. Phase 4 exposes Rows. Native raises `E_GRAPH_UNSUPPORTED`. Locally validate these structures and round-trip constraints without synthetic row fields.

### [P2-3] Symbolic admission excludes compound arguments

`build/library.rs:1491–1500,1719–1737`. Use `record R[type T] {id:T x:object[Text,T]}` and `Rows of R[Integer]`. Also fails with `list[T|Text]`. Native raises `E_INCOMPLETE`. Phase 4 exposes both fields. Extend symbolic representation beyond unary chains and verify bound arguments live/imported.

### [P2-4] Open union field cannot publish

Same generic example with `x:T|Text`. `build/publication.rs:190–201` reaches `build.rs:763`, raising `E_GRAPH_UNSUPPORTED` despite Phase 4 union access. Preserve symbolic and applied union members and test both views. P2-3/4 concern representation design.

## 2. Invariant analysis

| Prior Code | Installed closure |
|---|---|
| R1 P2-1 | Modifiers/defaults passed, invalid controls rejected |
| R1 P2-2 | Documentation retained |
| R1 P2-3 | Both generic orders and sharing passed |
| R2 P2-1 | Record headers passed |
| R2 P2-2 | Resource headers retained identity paths |
| R2 P2-3 | Bare use retained origin |
| R2 P2-4 | True/false guards correct |
| R3 P2-1 | Use suffixes passed |
| R3 P2-2 | Relationship targets preserved |
| R3 P2-3 | Open/applied unary constructors passed |

Blocked routes passed 458. All 13 application entries showed complete. Malformed identity controls rejected. Help exposed defaults and undo. README covered installation/removal.

## 3. Risks and next action

Return remaining blockers for owner disposition. No Phase 6 advancement.
