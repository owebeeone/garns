# Selected gaps — STATE-AXIS REVIEW 2

**Review object:** GWZ `a5fdff4351632aa17c6cbe3174a12117c6363754`, garns `4f66fc41aff72b4242d8e65feb9cba9858a774bf`, candidate p  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — Three P2 findings block.

---

## 0. Evidence base

Verified immutable tuples and pin twice. Read `git diff`, `gaprepair.gyld.py`, `Gaps-RemPlan-1.md`, `import.rs:652–685,1250–1399`, `selected_gaps.rs`, `source_bindings.rs:1–169`. Replayed through candidate `clean/bin/python -IB`. Installed and unit logs each report three errors.

## Problem, requirement provenance, and scope

Owner requested applied identity and sibling-safe qualified selection. `gaps.gyld.py` requires valid round trips. Native resolver, tests, Gyld and pin remain authorized. Local corrections suffice. Other components and dependencies remain reference-only.

## 1. Findings

### [P2-4] Existential provider evidence discarded

`import.rs:1344–1347` rechecks existential heads without bindings after binding-aware validation at 1388–1394. Replayed `source_bindings.rs:145–155` with public `m`, hidden `other`. Both checks pass, then import rejects `a.Links`. Keep existential heads on their checked path. Require all six previously failing source-binding tests and sibling negatives.

### [P2-5] Imported qualifier unresolved

Same lookup cannot resolve file namespace `F`. Both checks pass, import rejects the following. Preserve imported selection evidence and test sibling swaps alongside `test_inverse_lookup.py:155–210`.

```text
f.garns: module M {public record R {id:Text} public source S of R {key(id)}} export create M as d
a: import "f.garns" as F world W {query q(){select {F.d.S}}} create W as w build mainBuild {world w}
```

Resolve detached paths against exact creation inventory. Require this and `test_graph_publication.py:239–252` to round-trip while rejecting sibling redirects.

### [P2-6] Empty arguments disguise application

`import.rs:670` skips applied wrappers whose arguments were erased. In `concrete_wrapper_uses_the_selected_resource`, replace `w.a.R.id`’s applied intent `arguments` with Text’s empty vector reference. Import reproduces inconsistent binding and arguments unchanged. Require bound identity formals to retain their argument. Reject this mutation while preserving open definitions.

## 2. Invariant analysis

| Prior finding | Replay |
|---|---|
| P2-1 | Closed. `Rows.kids` round-trips. |
| P2-2 | Closed. Detached `d.S` round-trips. |
| P2-3 | Closed. Null, scalar and sibling bases rejected. |

Row, view and context substitutions rejected. Fixed bases round-trip.

## 3. Risks and next action

Fixed-base sibling substitution remains accepted outside formal-dependent validation. Assess provenance separately. Repair the three blockers and replay both suites.
