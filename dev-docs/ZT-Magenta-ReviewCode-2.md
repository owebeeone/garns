# ZT-Magenta — focused final-finding closure

**Uncommitted checkpoint verdict: GO, subject to completion of the corrected-tree regression checks.**  
**Full operator-outcome verdict remains NO-GO: implementation and evaluator retirement are incomplete.**

Validated `ZT-Magenta-ReviewObject-2.json` at start and end: **23 files, zero hash mismatches**. Heads remain workspace `c7d5eabed00d56ec742dadc9158df97ed16e1a36`, GARNS `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`. No reviewer edits or Git mutations.

| Finding | Disposition and verified evidence |
|---|---|
| **P2-F1 — written module families lose auto-application** | **Closed.** Written/default formation retains the slot and requests `Source::ApplyFormed` with an explicit empty pack when the existing premise holds. Captured expansion elements bypass that helper. Regression verifies implicit versus explicit application, defaulted type family, module default, alias-produced family and captured-family rejection, with both orders, warm repeats and empty legacy audits. |
| **P2-F2 — mixed SCC enters application-only cycle projection** | **Closed.** Source-containing SCCs receive source-aware origin preparation before application-only projection. Preparation is cached once per SCC, retaining its member `Rc`; typed failures preserve `Output::Signature`. Dependent applications remain symbolic during registration. The exact originating mixed-cycle program returns `E_ALIAS_CYCLE` without panic and permits a valid later query in both orders and warm repeats. |

Reviewer reran these originating checks successfully:

```text
written_module_families_auto_apply_but_captured_families_do_not
mixed_source_selection_cycles_are_typed_and_leave_the_session_reusable
mixed_cycles_share_one_linear_source_aware_retirement_pass
```

The mixed-ring growth check passed for **64 → 256** across every collected counter. Relevant examples:

- Stall-graph work: **6,315 → 25,131**
- Source dependency keys: **1,870 → 7,438**
- Value/semantic storage and hashing: **386 → 1,538**
- Stall passes: **1 → 1**

No new blocker was found in the focused correction review. The corrected broad suite and release-growth run were not yet complete when inspected; record their outcomes before the checkpoint handoff.

This GO applies only to preserving the reviewed **incomplete, uncommitted vertical checkpoint**. It does not close the six pending fixture groups, X-14/X-15/X-17, remaining causal/replay/reporting work, or the requirement to replace and retire the older evaluators.
