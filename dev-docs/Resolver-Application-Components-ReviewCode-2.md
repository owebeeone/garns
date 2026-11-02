# Native selected-component remediation 2 — CODE-AXIS REVIEW

**Review object:** GARNS `7ca95a054e947b9a2893cb8d0a53f79376805d7f`, focused correction from `13f75aae1250852085923aceb86e5e49d3335366`; controlling `dev-docs/Resolver-Application-Components.md`, constructor checkpoint in progress.

**Baseline:** Workspace `283ab667aa8ae3fcac7871ccaf4032b180a874d8`; GARNS `7ca95a054e947b9a2893cb8d0a53f79376805d7f`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the verified working tree and committed delta. All three HEADs matched at review start and end.

**Date:** 2026-11-03

**Axis:** Code — originating-finding closure, selected-component projection and preservation of prior semantic boundaries. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: GO** — Code P2-3 is closed, previous Code closures remain intact, and no new findings were established. This accepts the bounded native constructor checkpoint only.

---

## 0. Evidence base

This is a focused re-verdict by the same replacement Code reviewer, with context retained.

Read:

- The exact remediation-2 prompt, RemPlan-2 and updated controlling component document.
- My prior report and the prior-round State report.
- Every production hunk in `13f75aae..7ca95a05`.
- The revised `source_creation.rs::closed_inputs`, including term/context identity sets, lexical-formal lookup, captured applications, packs and first-class families.
- `source_task.rs::surface_member`, its existing public-only member path and component-aware context.
- Added constructor regressions and `/tmp/garns-components-rem2final.log`.

Independently executed the authorized existing binaries:

```text
native/target/debug/deps/scheduler_components-c12871c69f090b8a --test-threads=1
native/target/debug/deps/scheduler_aliases-0c851b94aa40c0ba --test-threads=1
```

Results: **22 component tests and 6 alias tests passed**.

The supplied focused log records 73 unique tests passing across constructor, library-entry, graph, alias, existing scheduler-growth and scheduler-review targets. Results beyond the two independently executed binaries were inspected, not rerun. The nested subprocess is not an additional unique test.

Source/test whitespace checks passed. No builds, writes, Git mutations or current-round peer-report access occurred. Final status contained only the two authorized untracked remediation prompts.

## Problem, requirement provenance, and scope

The operator authorized native application semantics and migration of Python consumers to Rust, retaining Taut, grammar and dependencies. The original observed construction gap was opaque nominal creation declarations without selected component identity.

The current remedy is localized to the authorized GARNS constructor and existing projection helper. It neither introduces another evaluator nor makes dependency or infrastructure work a prerequisite.

My outstanding finding concerned a bound component formal’s implicit surface, not the deferred direct creation references inside canonical/probe evaluation. Recognizing the existing component wrapper in the surface helper restores that admitted path without expanding repository, schema or language scope.

The transitive closure correction likewise completes the existing fail-closed construction check. Full application publication, selected-body checking, reports, production switching and explicitly unsupported construction paths remain unfinished responsibilities; this verdict does not accept their omission from phase three.

## Prior-finding closure table

| Finding | Verification on this revision | Disposition |
|---|---|---|
| **Code P2-3 — Component receivers lack implicit Surface projection** | The helper now follows `Term::Component.definition` for module recognition while constructing `Term::Surface` from the original component receiver. Independently executed the exact `Need[component C,component D:C.Surface]` counterexample, direct projection, templated binding comparisons, private/missing member controls, warm repeats and recovery. | **Closed** |
| **Original Code P2-1 — Signature-default effect bypass** | The effect-key correction is unchanged. Re-executed guard/default/constraint/canonical inspection, cold/warm, unused-default and ordinary-default controls in the constructor suite. They pass without unauthorized allocation. | **Closure preserved** |
| **Original Code P2-2 — Component actual rejected by module-surface admission** | Component-category admission and selected-definition contexts remain unchanged. Matching, missing, private, wrong-typed and templated-provider regressions pass. Unselected definitions still fail component-kind admission. | **Closure preserved** |
| **Retained State P2-2 — Transitive captured actual remains open** | Inspected the new visited-identity walk and independently executed the original supplied `Outer.Inner` counterexample, pack/dependent variants, concrete captures, first-class-family controls and query-order recovery cases. Incomplete inputs do not allocate a completed component. | **Correction corroborated; State retains its closure duty** |

No new findings.

## 1. Changed-range and root classification

The production delta changes only `source_creation.rs` and the component case in `surface_member`.

Surface projection retains component identity and bindings rather than replacing the receiver with its definition. Existing public-only lookup still rejects private or missing required members.

Closedness now follows supplied semantic values into captured contexts, rather than trusting the shallow dependence bit. Its iterative worklist and identity sets avoid recursively copying environments or repeatedly traversing the same term/context within a check. First-class families skip their own open formal interface while checking lexical captures.

These are bounded corrections to the previously identified projection/closedness integration gaps. They change no scheduler key, producer identity, shared interface or component representation. **No new architectural root or architectural-stop condition was established.**

## 2. Invariant analysis

The original surface counterexample now succeeds, including its repeated access assertions. Different resolved provider bindings still produce constraint rejection, and private/missing members do not satisfy a public contract.

Selected creation identity, distinct authored sites and parents, specialization, concrete defaults, lexical member bindings, direct private-access errors, dependent accessibility and healthy recovery remain passing.

The source effect-mode boundary and canonical alias producer mechanisms are unchanged by this correction. Their regression suites continue to pass.

## 3. Risks and next action

Deep new component ancestry growth remains unmeasured. The existing scheduler-growth results do not establish that separate bound. No new performance blocker is asserted.

Next action: merge the independent verdicts and record acceptance of this bounded constructor checkpoint if State also reports GO. Full phase-three application migration remains unfinished.
