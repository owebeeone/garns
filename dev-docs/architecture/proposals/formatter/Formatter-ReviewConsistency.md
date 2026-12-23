# Formatter — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/formatter/{plan,text-addition}.gyld.py`, draft at member SHA below, 2026-12-23  
**Baseline:** Root `aa5605a4227c1cc85ab4b1dbf4ad485537f16a72`, garns `c2bb112f8133ed49d7872bd9185f6522ef7ce1ab`. Immutable `git show` and `git grep`.  
**Date:** 2026-12-23  
**Axis:** Internal and controlling-contract consistency. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — Two P2 findings block. I pre-commit to GO on a revision resolving P2-1 and P2-2 as specified.

---

## 0. Evidence base

Both commits verified with `rev-parse` at start and end. Read workspace/member instructions, architecture index, README 97–124, pyproject 1–14, both drafts, Phase 5 `relationships/textconcat.gyld.py` 6–9 and sources below. Conceptual walkthrough only.

## Problem, requirement provenance, and scope

The owner requires canonical `+`, meaning preservation and continued `++` acceptance through Phases 5–6. Only planning and review evidence are authorized. Four spaces and 100 columns are proposals. No dependency changes needed. Resolver work requires separate authorization.

## 1. Findings

### [P2-1] Runtime incompatibility contradicts unchanged semantics

Architectural root. Plan 15–19, 63–72 and transition 20–25. In `tests/test_expression_rules.py` 54–63, replace `x++"a"` with `x+"a"`. Resolver `analysis/runtime.rs` 1497–1506, 1705–1730 accepts record text concatenation but rejects text sums with `E_TYPE`. Record this confirmed blocker and defer output activation pending separately authorized runtime parity. Require both spellings to pass check/analyze there and reject mixed operands.

### [P2-2] Syntax alone cannot guarantee meaning preservation

Plan 58–72, 89–94. `native/engine/tests/scalar.rs` 162–172 rejects `1 ++ 2`. Formatting yields valid `1 + 2` under `native/values/src/evaluate.rs` 607–618. Require the formatter to refuse unproven substitutions or obtain an explicit owner decision limiting preservation. Test integer literals and integer aliases through preview and write.

## 2. Invariant analysis

Grammar 204–205 supports the proposed grouping. README uses `python -m garns`. Walkthrough of `fmt` defaults, check, diff and explicit write is coherent as a proposed subcommand.

## 3. Risks and next action

Revise the plan before implementation approval. No phase gate changes.
