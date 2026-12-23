# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitnested.gyld.py`  
**Baseline:** GWZ f75e1f3..3050584b195086d28264c6ffe419a6c143c1b817, GARNS c1e0141..04ac16e1b50b2d763df6a3f53677213b9d21b5cf. Both HEADs verified unchanged at start and end. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two additional local P2 findings block.

---

## 0. Evidence base

Carried forward workspace instructions, architecture index, review-loop, Mandate/Switch/Review, result Authority, checkpoint, report/read/performance rulings and routes G/B/J. Read SwitchExit records, ninth reports and acceptance map. Inspected 77ed476 delta, `test_switch_fields.py` 445–530, `test_empty_lists.py`, `defaults.rs` 310–415, `runtime/policy.rs` 201–245, `proofs.rs` 30–188 and `import.rs` 1945–2152. Compared installed `-IB` and Phase 4 `-B` probes.

## Problem, requirement provenance, and scope

Owner authorized three repairs and surrounding combinations. Switch ownership and fidelity require publishing checked constraints and preserving supported observations. Phase 4 comparisons establish actual losses. Local corrections suffice. Parser, Python product, application models, SQL, dependencies and Phase 6 remain outside scope.

## 1. Findings

Additional cases, both involving pre-existing exclusions. Use `/virtual/a.garns`, `parse_document`, `from_documents` and `world App {BODY} create App as app build mainBuild {world app}`.

### [P2-1] Empty list arms lose generic declaration proof

```text
record R[type T] {id:T x:list[T] default true?[id]:[]}
resource Rows of R[Integer] {identity(id) supplied unique(id)}
query q(){select {Rows}}
```

`build/library/analysis/runtime/policy.rs:225` rejects empty constructors, defeating `defaults.rs:347–356` and `proofs.rs:36,87`. Both arm orders and standalone `[]` expose x in Phase 4. Native selected analysis exits zero without obligations. Publication raises `E_INCOMPLETE`. Prove the known list constructor and element type without requiring an element conversion. Test all three round trips and retain rejection of unproved payload conversions.

### [P2-2] Supports bypasses external resource atom validation

```text
record R {id:Text}
resource Rows of R {identity(id) supplied use external resource as x requires supports(external resource)}
query q(){select {Rows}}
```

Also use `use Boolean as x {default supports(external resource)}`. Both native reports exit zero without diagnostics or obligations. `import.rs:1945–1947,2065,2151` bypasses 2000–2004, causing `build/application.rs:594` to reject publication. Wrapping the operand in `list[...]` succeeds. Phase 4 rejected this expression, so this is a native consistency gap. Validate both tokens in supports operands. Require exact round trips and malformed-token rejection.

## 2. Invariant analysis

| Prior State P2 IDs | Installed replay |
|---|---|
| R1 1–4 | Modifiers, generic, provider and typed identity pass |
| R2 1–3 | Applications, Float64 arms and source owners pass |
| R3 1–6 | Identity variants, fallback, suffixes, relationship, use and trait pass |
| R4 1–6 | Defaults, grouping/sign, conformance and traits pass. Bad separator rejected |
| R5 1–5 | Arithmetic, calls, traits and conditional/set pass. Invalid NAME rejected |
| R6 1–3 | Boolean/list, prefix optional and object pass including corruptions |
| R7 1–3 | Comparisons, supports equality and precedence pass including malformed controls |
| R8 1 | Applied operands pass. Damaged brackets rejected |
| R9 1 / Code 1–2 | A/B original cases pass |
| R9 2 | C original cases and keyword corruptions pass |

D recorded 153/153 combinations versus 82 previously, 482 blocked-route tests and thirteen application confirmations. Earlier goldens, traps, growth and order evidence carried forward.

## 3. Risks and next action

Return both additional findings for owner disposition. Remaining D gates require owner verification.
