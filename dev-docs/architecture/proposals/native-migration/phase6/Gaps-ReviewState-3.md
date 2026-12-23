# Selected gaps — STATE-AXIS REVIEW 3

**Review object:** GWZ `5c4e5d33ea0e6982799c44abbf46948ec37b21ef`, garns `7fea13f3f6b1faaeaee5dcbc6f0359eb96a19b56`, gaps-q2  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — Three P2 findings. All concern existing qualified-selection provenance, with no third architectural cause identified.

---

## 0. Evidence base

Verified tuples and pin twice. Read `git diff`, `gapbindings.gyld.py`, `Gaps-RemPlan-2.md`, `publication.rs:431–501,675–695`, `import.rs:1347–1368,2716–2825,2870–2920,3095–3107`. Candidate `clean/bin/python -IB` probes below passed both live checks. Installed log passed 539 tests.

## Problem, requirement provenance, and scope

Owner requested qualified selection integrity. `gaps.gyld.py` explicitly preserves aliases and valid round trips. Resolver publication and import own these guarantees. Tests, Gyld and pin remain authorized. No external changes required.

## 1. Findings

Use this module and append `create W as w build mainBuild {world w}`.

```text
module M {public record R {id:Text} public source S of R {key(id)} public source T of R {key(id)}}
```

### [P2-7] Bound source and view excluded

`import.rs:3098` requires absent bindings despite publication adding module markers. This rejects valid reimport.

```text
world W {create M as app alias app as foo query q(){select {foo.S}} query r(){select {app.T}}}
```

Allow verified module-bound source/view selections. Regress this and `selected_gaps`’s `app.V` through `alias app as foo`.

### [P2-8] Detached fallback trusts module alone

`import.rs:1356–1365` accepts this graph after redirecting `foo.S`’s declaration reference to `app.T`.

```text
create M as app alias app as foo world W {query q(){select {foo.S}} query r(){select {app.T}}}
```

Require terminal declaration evidence. Reject this swap while preserving valid aliases.

### [P2-9] Imported suffixes collide

`import.rs:2733–2737,2807–2825` drops file qualification. Put the module in `f.garns` and `g.garns`, renaming M to N in the latter. Export each creation as `d`. Import as F and G and query `F.d.S` and `G.d.S`. Distinct source origins collapse into ambiguous `d.S`, rejecting reimport. Retain provider identity and test round-trip plus swaps.

## 2. Invariant analysis

| Prior | Replay |
|---|---|
| P2-4 | Closed. Existential visibility preserved, swaps rejected. |
| P2-5 | Closed for original imported source and sibling swap. |
| P2-6 | Closed. Erased arguments rejected. |

Original row/view redirects still rejected.

## 3. Risks and next action

Keep acceptance on hold for the remaining selection cases.
