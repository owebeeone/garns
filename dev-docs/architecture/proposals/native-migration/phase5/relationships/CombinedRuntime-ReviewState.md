# CombinedRuntime — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/combinedruntime.gyld.py` at GARNS `ba2fdb305fc54cf91a2728e9975fef306551cabf`, GWZ `211e52cdb76f127c7c589c3abd635b9fcd91369f`.
**Baseline:** GARNS `dbb499d`, GWZ `2de99e5`, committed diffs and source inspection. Both heads verified before and after.
**Date:** 2026-12-22 AEDT
**Axis:** Checked state, identity and recovery through graph import. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three local P2 findings block. I pre-commit to GO on a revision that resolves P2-1 through P2-3 as specified.

---

## 0. Evidence base

Read workspace instructions, architecture index, review-loop, draft and empty-list verdict, `runtime_parity.rs` 1–290, runtime/query, calls, publication and import changes. Ran installed isolated `-I -B` synthetic document snapshots, check, analyze, checked_graph and JSON reimport. Logs show 255 installed and 1,235 unit passes, Rust still progressing, paired application failures and 26 reader failures.

## Problem, requirement provenance, and scope

Owner requested coordinated runtime parity after clock and expression failures plus equivalent checked live/imported graphs. Rust checker, graph handling, tests, records and managed pins fit that scope. Parser, applications, SQL, dependencies and historical expectations remain untouched. Local validation suffices. No infrastructure prerequisite or phase waiver.

## 1. Findings

### [P2-1] Query heads bypass parameter shadowing

`build/library/analysis/runtime.rs:595–610`, `calls.rs:44–57`, `import.rs:830–843`. Using test `ROWS`, add `query find(Links:Text){select { Items as i where exists Links e where e.id==Links }}`. Separately use `requires pure function convert(raw:Text):Integer query measure(convert:Text){show convert(convert)}`. Both reports pass and live graphs serialize. Unchanged imports fail “missing or redirected parameter reference”. Apply the outer clause shadowing rule to nested sources and direct host heads. Test both reports reject collisions and renamed controls round-trip.

### [P2-2] Existential source edge can silently change resources

`import.rs:951–1009`. With `ROWS` and `query find(k:Text){select { Items as i where exists Links e where true }}`, redirect only the Links path’s referenced declaration to Items. Reimport and export retain syntax Links but both paths target Items. Validate direct source identity independently of alias use. Reject this mutation and retain intact correlated reads.

### [P2-3] Host argument validation checks count alone

`import.rs:915–928,1942–1980`. For `requires pure function f(x:Integer,y:Text):Text derived a=f(y="hi",x=1)` change label y and matching syntax token to x. Import accepts duplicate x and missing y. Same for `query q(k:Text){show f(y=k,x=1)}`. Validate unique formal assignment as `calls.rs:967–985` does. Test both mutations and valid reordered calls.

## 2. Invariant analysis

Redirecting a resource used by `e.id` correctly failed. Same-resource correlated reads round-tripped. No filesystem transition changed.

## 3. Risks and next action

Remediate together and replay all counterexamples. Broader application parity remains open.
