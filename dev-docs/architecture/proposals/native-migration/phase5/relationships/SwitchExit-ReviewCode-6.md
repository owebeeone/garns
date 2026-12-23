# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `1bb8357bf38106a42b51d94d3352ed4527aea574`, GWZ `ed6a843b17a0813b8e8137b76493a9727bb16bf2`, DRAFT `phase5/relationships/switchexitcoverage.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources inspected via git show/diff and direct reading. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — six P2 findings block acceptance.

---

## 0. Evidence base

Read workspace rules, architecture index, Switch/Review, application requirements, Switch dispositions, prior Code reports, repair map, committed README and installed help. Inspected Python routes, native delta since `9c2d665`, tests and blocked-route harness/log (470 passes). Compared `routes5b/isolated/bin/python -IB` with Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized coordinated native checker and graph representation repairs. Switch fidelity, OutputAndPending and reportv2 Analysis require preserved graph observations and executable callback edges. Existing installations demonstrate failures. Corrections belong in GARNS Rust and tests. No dependency, Python implementation, infrastructure, backend or Phase 6 prerequisite. Performance disposition stands.

## 1. Findings

Use `/virtual/a.garns` as filename, key and entry for parse_document, snapshots check/analyze and from_documents. Omit unused placeholders.

```garns
world App {
 P
 record R {id:Text X}
 resource Rows of R {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

For findings 1–3 set P to `signature Clock {function next(id:Text):Text} requires context clock:Clock`. Phase 4 exposes both fields throughout and counts next. Locations relative to `native/resolver/src/resolved_graph/build/library/`.

### [P2-1] Callback edges discarded

`analysis/calls.rs:605–614,1531–1536` pushes into a temporary Walk. X `x:Text assigned clock.next("a") on insert` or `x:Text default true?clock.next("a"):"x"` yields complete analysis but exit 1, `E_REFERENCE_FUNCTION`, only Rows referenced. Locally retain selected edges. Assert next and exit zero like direct default.

### [P2-2] Embedded host calls misclassified

`analysis/runtime/policy.rs:121–125,155–204` recognizes standalone calls. X `x:Text assigned clock.next(id) ++ "x" on insert` yields `E_MEMBER` throughout. Locally resolve nested calls before concatenation. Test valid and missing methods.

### [P2-3] Direct default arguments bypass runtime checking

`analysis/calls.rs:1499–1507`. X `x:Text default clock.next(id)` yields `E_ARGUMENT_KIND`. Locally check sibling inputs as in assignments. Test Text and mismatched inputs.

### [P2-4] Runtime list elements unsupported

`analysis/runtime/policy.rs:136–155` decomposes sets only. X `x:list[Text] assigned [id] on insert` yields `E_NATIVE_REPORT_UNSUPPORTED` throughout. Locally check typed elements and reject missing names.

### [P2-5] Open constructors reject supplied arguments

`../library.rs:1719–1732`. Use `record R[type T]{id:T x:Box[T]}`, Rows of `R[Integer]`, P `record Box[type U=Text]{v:U}`. Selected complete, publication `E_INCOMPLETE`. Architectural correction: preserve explicit open arguments independently of unused defaults. Assert imported Integer binding.

### [P2-6] Publication rechecks symbolic assignments as concrete

`analysis.rs:498–510,220–225`, `analysis/runtime/policy.rs:191–204`. Same generic row with `x:T assigned id on insert`, omit P. Selected complete, publication `E_ARGUMENT_KIND`. Separate symbolic checking from concrete application. Verify both views and reject Missing.

## 2. Invariant analysis

| Prior Code finding | Installed closure |
|---|---|
| R1 P2-1 | Five modifiers passed |
| R1 P2-2 | Documented field passed |
| R1 P2-3 | Both orders and sharing passed |
| R2 P2-1 | Record headers passed |
| R2 P2-2 | Resource headers passed |
| R2 P2-3 | Bare use passed |
| R2 P2-4 | True accepted, false rejected |
| R3 P2-1 | Three suffixes passed |
| R3 P2-2 | Both relationship modifiers passed |
| R3 P2-3 | Unary applications and unused families passed |
| R4 P2-1 | Both assignments rejected |
| R4 P2-2 | All resource suffixes passed |
| R4 P2-3 | Object and list applications passed |
| R4 P2-4 | Union passed |
| R5 P2-1 | Three missing policies rejected |
| R5 P2-2 | Concatenation passed, Missing rejected |
| R5 P2-3 | Guarded trait passed |
| R5 P2-4 | Plain Box passed |
| R5 P2-5 | Comparison passed |
| R5 P2-6 | Both branches passed, wrong arm rejected |

Successful graphs reimported exactly. Wrong version rejected. Help exposed defaults and proposal undo. README covered installation/removal.

## 3. Risks and next action

Return blockers and outstanding gate verification to owner. No Phase 6 advancement.
