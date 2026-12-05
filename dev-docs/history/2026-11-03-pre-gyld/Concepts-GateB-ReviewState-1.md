# Concepts Gate B — State-AXIS REVIEW

**Review object:** Concepts Gate B remediation round 1, member `31b22dbb0929850cdae342ad6c7bdce14add118d..fe0f9f3f6d0d9f853f04a3c946acea459edca84a`, controlled by `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md`. Gate B acceptance review; Gate C remains outstanding.
**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `e5a037b8442ca07c16b494bfd03ad6e4dfd9c4f8`; member `D:/projects/limbo/garns-wz/garns` at `fe0f9f3f6d0d9f853f04a3c946acea459edca84a`. Read source files after verifying committed source cleanliness and inspected the committed remediation diff.
**Date:** 2026-10-29
**Axis:** State: causal failure permission, pending discharge, speculative publication, identity and absence of allocation. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — prior State P2-1 is closed; no new findings.

---

## 0. Evidence base

Continued the same State reviewer context. Read the canonical round-1 prompt, own original report and merged `Concepts-GateB-RemPlan-1.md`. Retained the original review's controlling-document and process-authority analysis.

Inspected the complete remediation source/test diff:

- `garns/frontend/creation_conditions.py:62–69` and callable probing at lines 136–236.
- `garns/frontend/semantics.py:495–562`, including complete signature/actual scheduling and existing argument mapping.
- Added regressions in `tests/test_concepts_boundaries.py` and `tests/test_concepts_candidate_boundaries.py`.
- Changed-range file inventory for `9bc3341ec1451fc90b8b8bc679216dcc32cf9bbf..fe0f9f3f6d0d9f853f04a3c946acea459edca84a`.

Executed:

- `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern test_concepts*.py` — **120 tests passed**, 88.685 seconds.
- `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern test_call_binding.py` — **2 tests passed**.
- `../.venv/Scripts/python.exe -B tools/run_tests.py unit --pattern test_argument_scheduling.py` — **4 tests passed**.
- Independent in-memory probes covering 14 scenarios across standalone candidate creation, Ref/Symbol whole-file checking and selected-world `analyze_resolved`: **42 route/scenario observations passed**.

Verified the exact tuple and source cleanliness at start and end. Both HEADs remained unchanged. Workspace status was clean; member status contained only the two authorized untracked round-1 prompt documents. No writes, builds or Git mutations were performed. No current peer report was read. No complete-unit-suite result is inferred for this revision.

## Problem, requirement provenance, and scope

The authorized outcome remains shared template eligibility across declaration kinds and both representations, with independent malformed definitions kept hard even during dependent probing. The original State review demonstrated that the standalone callable adapter stopped at a dependent argument mismatch and concealed required later signature errors.

This correction directly addresses that reproduced blocker. Both callable adapters now complete required signature formation before call mapping or mismatches can discard the candidate. They reuse the existing shared formal scheduler to retain permitted dependent failures while continuing independent validation.

The changes remain confined to the affected frontend adapters and focused tests, plus review/process documents. No new evaluator, selection mechanism, dependency, backend, graph API or callable-body execution was introduced. The earlier parser correction and Gate C deferrals are unchanged. No unsupported prerequisite or unauthorized expansion was identified.

## 1. Prior-finding closure and changed-range analysis

| Prior finding | Disposition | Independent closure evidence |
|---|---|---|
| State P2-1: early callable mismatch suppresses independent remaining signature errors | **Closed** | Original positional call and reordered named call now diagnose `Unknown` in all three exercised routes. Malformed return types remain hard behind wrong actual types, wrong names and missing arguments. Dependent signature failures cannot conceal later independent signature or actual-expression errors. Valid-signature dependent mismatches still select fallback. |

The standalone adapter forms the complete formal/return-type list, checks type category, and runs it through shared `bind_formals` recovery before mapping arguments or comparing types. Its retained actual-expression failures do not bypass independent signature validation.

The Ref/Symbol adapter schedules required formal types, return type and supplied operand validation through the same existing scheduler. It then uses the existing shared call mapper and cached expected formal types. This covers selected-world analysis without depending on incidental whole-file declaration checking.

The optional dependence argument added to `dependent_environment` carries receiver evidence into captured signature bindings while preserving recursive enclosing environments. It does not make fixed lexical names dependent.

These are local corrections within the existing failure model and shared-owner arrangement. No new architectural root cause was identified.

## 2. Invariant analysis

The original counterexamples now fail to refute the implementation:

- `check(x:Integer,y:Unknown)` with positional `"x",1` and reordered named `y=1,x="x"` reports the independent unknown type in candidate creation, whole-file checking and selected-world analysis.
- `check(x:Integer):Unknown` with a wrong actual type, wrong argument name or missing argument reports the malformed return type.
- A dependent first formal such as `Q.Missing` does not hide a later `Unknown` formal or return type.
- A dependent signature lookup does not hide an independent invalid actual expression such as `1+"x"`.
- Valid signatures with dependent wrong actual types still reject only the specialization and permit fallback.
- A dependent-only signature lookup failure still permits fallback.
- Fixed-target `P.check()` and `P.check(wrong=1)` remain hard; the corresponding dependent-receiver calls through `M` reject the candidate. Unrelated bound arguments do not lend rejection permission to fixed-target mapping errors.

The passing concepts suite also reruns the original integration invariants: pending-to-concrete discharge, hard nested ambiguity and selected-body barriers, transparent aliases, recursion/budget diagnostics, rejected-event and cache isolation, ordinary resolution after rejected probing, no probe component allocation, receiver identity and per-use provenance.

The remediation leaves parser normalization, duplicate-pattern formation and publication-journal owners unchanged. Their original review evidence remains applicable; no changed call path was found that invalidates those conclusions.

## 3. Risks and next action

This GO accepts the reviewed Gate B State boundaries at the exact tuple. It does not accept Gate C graph exposure, final language documentation or final full-regression obligations.

The next action is for the lane owner to merge the two independent verdicts and record Gate B acceptance if both are GO at this same tuple.
