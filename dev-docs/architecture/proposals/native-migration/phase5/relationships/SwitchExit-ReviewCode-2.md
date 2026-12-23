# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `08626c6f1432369cc47b3a97daf9bd48969e89b2`, GWZ `e7aa2756d7e5ccdd134d8a401b4f57f979f3949f`, DRAFT `phase5/relationships/switchexitrepair.gyld.py`, 23 December 2026  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via `git show` and `git diff`, including repair delta from `d81e445`. Both HEADs verified unchanged before and after review.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — four new P2 findings block acceptance.

---

## 0. Evidence base

Read workspace instructions, architecture index, application requirements, plan Mandate/Review/Switch, routes.tsv, result Authority, checkpoint, report/read/performance dispositions, SwitchExit brief, verdict, prior Code report, remediation map and repair draft. Inspected committed README, installed help at all levels, `parser.py:51–154`, `_commands.py:1–98`, `_snapshot.py:1–75`, graph entry points, `build/application.rs:532–946`, `import/record_rows.rs:1–96`, GoldenProduct and repair tests. Compared installed `rerun/isolated/bin/python -IB` with Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner-authorized Rust-only migration and graph repair must retain public graph observations under Switch fidelity and OutputAndPending. Existing installations demonstrate regressions after successful checking. All four corrections are local to GARNS native publication and regression tests. No dependency, backend, grammar, infrastructure or Phase 6 prerequisite. Timing deferral stands.

## 1. Findings

Shared reproduction with `/virtual/a.garns` as filename, mapping key and entry for `parse_document` then `from_documents`:

```garns
world App {
 record R {id:Text}
 resource Rows of R {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Each edit independently yields validated complete library and analysis v2 reports, exit 0. Phase 4 exposes `world("App").resources()[0].fields()`. Native publication raises `GraphError E_GRAPH_UNSUPPORTED`. Locations below are in `native/resolver/src/resolved_graph/build/application.rs`.

### [P2-1] Record header rejects checked modifiers

Lines 800–807 reject every modifier. Prefix `record` with `final`, `replaceable` or `extern`. Admit checked headers and assert `id:Text` live and imported.

### [P2-2] Resource header rejects checked modifiers

Lines 541–546 allow only `extern`. Prefix `resource` with `final` or `replaceable`. Publish checked resources and verify row fields and identity paths through import.

### [P2-3] Record member filter excludes use fields

Lines 820–841 reject `use Text as x` after `id:Text`. Preserve checked member type and origin through field construction. Assert ordered `id,x`, both Text, live and imported.

### [P2-4] Record shape filter excludes satisfied guards

Lines 815–817 reject `record R[type T] requires evaluate(true) {id:T}` with `Rows of R[Text]`. Preserve checked guard and applied environment. Assert Text through import and retain `E_TEMPLATE_REQUIREMENT` for false.

## 2. Invariant analysis

| Prior Code | Installed closure |
|---|---|
| P2-1 | Both defaults, optional, immutable, key and assignment passed live/import. Invalid defaults rejected. |
| P2-2 | Documented Text field matched plain field. |
| P2-3 | Text/Integer applications retained distinct rows and fields, repeated application shared identity in both orders through import. |

Child relationship retained Rows, children and cascade. Blocked-import `rerun/routes` passed 448 including GoldenProduct and SQL. Earlier `realtraps` recorded six actionable status-2 failures. Help covered defaults and proposal undo. README supplied installation and removal.

## 3. Risks and next action

Hold Switch for owner disposition and replay of these cases. Verify current application and regression gates separately.
