# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `662de58c86a3eb20412f0c3d14044106cdc0f2c8`, GWZ `af32d0c8816844adae1459c337684139cac8e8c6`, DRAFT `phase5/relationships/switchexitrepair2.gyld.py`, 23 December 2026  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via `git show` and `git diff`, including repair delta from `08626c6`. Both HEADs verified unchanged before and after review.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings block acceptance.

---

## 0. Evidence base

Reviewed workspace instructions, architecture index, application requirements, plan Mandate/Review/Switch, route matrix, controlling dispositions, SwitchExit verdict, prior Code reports, remediation maps and drafts. Inspected committed README, installed help, Python entry points, full native/test repair diff, `build/application.rs:532–995`, `build/library/analysis.rs:74–230,480–532`. Compared `routes2/isolated/bin/python -IB` with Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner-authorized Rust-only migration must preserve public graph observations and distinguish symbolic dependencies from pending selected work under Switch fidelity, OutputAndPending and CompleteVsPassed. Existing installations establish regressions. Remedies belong in native publication, retained bindings and tests. No external dependency, infrastructure, backend, grammar or Phase 6 prerequisite. Timing deferral stands.

## 1. Findings

Shared reproduction with `/virtual/a.garns` as filename, mapping key and entry for `parse_document` then `from_documents`:

```garns
world App {
 record R {id:Text X}
 resource Rows of R {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Each variant passes validated complete v2 library and analysis reports, exit 0. Phase 4 exposes both fields via `world("App").resources()[0].fields()`. Current publication fails.

### [P2-1] Checked use-field suffixes rejected

`build/application.rs:917–932` admits only bare `use` and `as` syntax. Substitute `use Text as x {optional}` or `use Text as x requires true`. Both raise `E_GRAPH_UNSUPPORTED`, even an empty block fails. Local fix: consume checked suffixes. Assert ordered Text fields and origins live/imported.

### [P2-2] Relationship modifier filter rejects checked properties

`application.rs:902–907,926–932` excludes `immutable` and `key`. Substitute `identity parent:identity[Rows] {immutable}` or `{key}`. Both raise `E_GRAPH_UNSUPPORTED`. Local fix: publish checked modifiers and verify parent type and target through import against the passing `{optional}` control.

### [P2-3] Publishing generic families introduces spurious pending work

`build/library/analysis.rs:85,497–509,192–225` queues open records specifically during publication. Use `record R[type T] {id:T x:optional[T]}` and `Rows of R[Text]`. `E_INCOMPLETE` despite empty selected obligations. `list[T]` also fails, even without any resource or query. Local scheduling correction: separate symbolic family observations from selected obligations. Assert live/imported Text arguments and retain genuine pending rejection.

## 2. Invariant analysis

| Prior Code | Installed closure |
|---|---|
| Round 1 P2-1 | Defaults, modifiers and assignment passed. Invalid controls rejected. |
| Round 1 P2-2 | Documented field retained. |
| Round 1 P2-3 | Both generic orders preserved identity and sharing. |
| Round 2 P2-1 | All three record headers passed. |
| Round 2 P2-2 | Resource headers preserved identity paths. |
| Round 2 P2-3 | Bare use retained type and origin. |
| Round 2 P2-4 | True guard retained, false rejected. |

Applied identities, malformed bracket rejection, Float64 arms, source bindings and inverse/cascade passed. Blocked routes passed 454, `appsout` showed 13 complete. Help exposed defaults and proposal undo. README covered installation/removal.

## 3. Risks and next action

Hold Switch for owner disposition after the second remediation. Verify remaining regression gates separately.
