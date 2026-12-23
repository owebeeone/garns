# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `39e0e8c3e35d7e2e9c3e86958163809c9b03e2c9`, GWZ `7c3f6ae15f92e5779bad41ece46fa96796aac7f9`, DRAFT `phase5/relationships/switchexitabsence.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via git show/diff. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one additional P2 blocks acceptance.

---

## 0. Evidence base

Carried forward unchanged Switch/Review authority, checkpoint, performance disposition, Python routing and committed README. Read both replay maps, round 10 report, delta since `b76749a`, symbolic admission, nullable tests, installed help and blocked-import harness. Compared `routes10/isolated/bin/python -IB` against Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized four repair areas. Switch fidelity requires preserving checked graph access, symbolic arguments and binding observations. The additional failure below involves pre-existing native representation restrictions. No evidence the current delta introduced it. A bounded native resolver/publication correction and tests need owner disposition. No dependency, Python, backend or Phase 6 prerequisite. Accepted timing disposition stands.

## 1. Findings

### [P2-1] Symbolic constructor admission excludes parameterized aliases

`native/resolver/src/resolved_graph/build/library.rs:1726–1739,1786–1805` and `library/proofs.rs:194–213` admit builtins and qualifying records. Even a transparent, fully supplied alias cannot retain its open argument.

```garns
world App {
 alias ListOf[type U]=list[U]
 record R[type T] {id:T x:ListOf[T]}
 resource Rows of R[Integer] {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Use `/virtual/a.garns` for `parse_document`, snapshot check/analyze and `from_documents`. Library check reports pending bindings. Selected analysis completes with exit 0. Publication raises `E_INCOMPLETE`. Adding `default []` yields `E_CONSTANT_INVALID_VALUE`. Replacing the alias with `alias Opt[type U]=optional[U]` and field with `x:Opt[T] default null` yields `E_CONSTRAINT`. Phase 4 exposes `id:Integer` and the named alias throughout.

Architectural representation gap. Preserve alias identity and supplied arguments while checking the substituted target. Verify open and applied fields through both routes and import, retaining invalid argument and payload rejection.

## 2. Invariant analysis

| Prior P2 IDs | Installed replay |
|---|---|
| R1 1–3 | Modifiers, documentation, generic row passed |
| R2 1–4 | Headers, use, guards passed |
| R3 1–3 | Suffixes, relationships, unary families passed |
| R4 1–4 | Missing assignments rejected, suffixes, compound types, union passed |
| R5 1–6 | Missing policies rejected, concatenation, trait, Box, comparison, conditional passed |
| R6 1–6 | Callback edges, embedded/direct calls, list, Box, assignment passed |
| R7 1–2 | Dynamic object and promotion passed |
| R8 1 | Three collection defaults passed |
| A–C R9 | Nested collections, conditional arms and external syntax passed |
| R10 Code 1 | Successive promotion passed, reverse rejected |
| R10 Code 2 | Both absence arms passed, nonnullable rejected |
| R10 Code 3 / State 1 | Empty assignments, defaults and branches passed |
| R10 State 2 | Twelve supports combinations passed, corrupted keywords rejected |

Module obligations retained exit 3. D recorded 485 blocked-route passes and 13 complete graphs. Help retained defaults and undo.

## 3. Risks and next action

E remains blocked. Return P2-1 and outstanding gate verification to owner. No Phase 6 advancement.

### Round 11 Code addendum

Verified unchanged GWZ `0355beca1ef9d925e26596547ee866833683587a` and GARNS `998406891583387e607096ad66d78b76a4067a45` before and after inspection. The delta from `39e0e8c` changes only `native/resolver/tests/trait_use_and_open_fields.rs`.

The revised expectation is justified under criteria A–E and `switchexitabsence.gyld.py`. A known optional destination admits absence without converting a payload. The new test requires complete reports, exact serialization and retained `optional[T]` in live and imported graphs. Independent installed replay confirmed both views. The replacement `default 1` and unresolved `M.Extra` controls both returned `E_INCOMPLETE`, preserving strict rejection where proof is missing.

**Original NO-GO stands.** The test correction resolves no production defect. Round 11 Code P2-1 concerning parameterized aliases remains open.
