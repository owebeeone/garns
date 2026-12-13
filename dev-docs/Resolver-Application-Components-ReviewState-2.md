# Native selected-component construction remediation 2 — STATE-AXIS REVIEW

**Review object:** GARNS `0d4802f107a047fc9e42b0db087908ef8739a47e..7ca95a054e947b9a2893cb8d0a53f79376805d7f`; focused correction from `13f75aae1250852085923aceb86e5e49d3335366`; controlling `dev-docs/Resolver-Application-Components.md`, implementation in progress.

**Baseline:** Workspace `283ab667aa8ae3fcac7871ccaf4032b180a874d8`; GARNS `7ca95a054e947b9a2893cb8d0a53f79376805d7f`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the verified working tree and committed delta. All three HEADs matched at review start and end.

**Date:** 2026-11-03

**Axis:** State — retained-finding closure, captured-input completeness, ownership, effects and recovery. Independent, adversarial, read-only. No current-round peer report was consulted. Filed verbatim by the lane owner.

**Verdict: GO** — State P2-2 is closed; previous State P2-1 remains closed. Zero open State findings. This accepts the bounded native constructor checkpoint only, not phase-three application completion.

---

## 0. Evidence base

This is a focused re-verdict by the same replacement State reviewer, with prior context retained.

Read:

- The complete remediation-2 State prompt and verified repository tuple.
- `Resolver-Application-Components-RemPlan-2.md`, the updated controlling document, and both filed remediation-1 reports as prior-round evidence.
- Every production hunk in `13f75aae..7ca95a05`.
- `native/resolver/src/templates/retained_selection/source_creation.rs`, including the new transitive closedness walk.
- The component-wrapper addition to `source_task.rs::surface_member`, surrounding projection/member behavior, and selected family application handling.
- The five new constructor tests and existing effect/default, lexical capture, structural admission, identity and recovery regressions.
- `/tmp/garns-components-rem2final.log`.

The earlier review’s readings of applicable instructions, the review-loop skill, phase-three scope, causal principles and B1/B9 contracts remain part of this review’s evidence base.

Independently executed the permitted binaries:

```text
native/target/debug/deps/scheduler_components-c12871c69f090b8a --test-threads=1
native/target/debug/deps/scheduler_aliases-0c851b94aa40c0ba --test-threads=1
```

Results: **22 component tests and 6 alias tests passed**.

The supplied focused log records **73 unique tests passing**: 22 constructor, 5 library-entry, 18 graph, 6 alias, 10 existing scheduler-growth and 12 scheduler-review tests. The nested subprocess result is counted once. Results beyond the two binaries above were inspected, not independently rerun.

No builds, file writes, Git mutations or current-round peer-report access occurred. Final status contained only the two authorized untracked remediation prompts. Range-wide whitespace inspection reports trailing spaces in the previously filed prompt documents; this has no state or correctness consequence.

## Problem, requirement provenance, and scope

The operator authorized native application semantics and the eventual Python consumer switch, while retaining the Taut pin and leaving parser grammar/dependencies unchanged. The demonstrated construction gap was that authored creations previously remained opaque nominal declarations.

This correction closes two concrete integration gaps in that authorized constructor: transitive captured-input closedness and component-receiver surface projection. Both changes stay in GARNS resolver internals, synthetic tests and evidence. No dependency or infrastructure prerequisite is introduced.

The transitive walk is a localized extension of the failed shallow closure check. It reuses interned terms and immutable environments rather than flattening or copying them. Surface projection extends the existing helper instead of introducing another lookup mechanism.

Production switching, graph publication, selected-body checking, application reports and explicitly unsupported construction paths remain unfinished. Approval here does not waive those phase-three responsibilities or turn development limitations into language rules.

## 1. Prior-finding closure

| Finding | Independent verification | Disposition |
|---|---|---|
| **State P2-1 — signature dependencies bypass creation permission** | Effect-mode propagation and pre-producer denial are unchanged by this correction. Re-executed the guard/default/constraint/canonical, unused-default, ordinary-default, cold/warm and recovery controls. | **Closed; closure preserved** |
| **State P2-2 — captured unbound owners become completed components, including supplied captured actuals** | Executed `supplied_captured_definitions_are_checked_transitively_before_allocation`, which includes the original `Use[Outer.Inner]` case, concrete Text/Integer captures and a repeated pack variant. The open cases reject without allocating, while concrete cases retain correct bindings and warm identity. Executed both-order recovery and first-class-family controls. Source inspection confirms the new walk follows captured contexts and supplied semantic values. | **Closed** |
| **Original direct-owner form of State P2-2** | Re-executed the unchanged direct `Outer.child`, symbolic forwarding and concrete owner tests. Unsupported or pending results do not allocate; concrete child bindings remain correct. | **Closure preserved** |
| **Prior Code P2-3 — component-receiver Surface projection missing** | Inspected wrapper recognition and independently executed direct projection, `C.Surface` constraints, templated providers, missing/private/wrong-type controls and reuse checks. The projected term retains the component receiver. | **Correction corroborated; Code retains its closure duty** |

No new findings.

## 2. Invariant analysis

**Transitive captured-input closure now holds for the original failure.** The constructor starts with the selected declaration’s context. Bound values lead to their declaration and lexical contexts; supplied applications lead to their family, actuals and retained selected environment; packs, aliases, declared types and surfaces retain their children. Missing bindings or dependent values reject before `Store::instance`.

**First-class family interfaces remain distinct from missing captures.** A family’s own formal interface is intentionally skipped, while its lexical owners are checked. The executed controls accept a top-level generic family and a concretely captured nested family, but reject an unbound nested family without allocation.

**Traversal does not copy environments.** The worklist contains interned IDs. Term/context identity sets prevent repeated traversal of the same semantic input within one check. Each visited item contributes to the existing frame counter.

**Component surfaces preserve selected ownership.** Recognition follows the wrapper’s definition to determine module eligibility, then constructs the surface from the original component term. Existing component-aware context lookup therefore retains its selected bindings. Public-only structural admission still rejects missing and private members.

**Effect and recovery boundaries remain intact.** The correction does not modify scheduler keys, effect modes or canonical producer identity. Forbidden creation still fails before producer lookup. Repeated invalid queries do not allocate or poison the concrete controls, and the existing alias suite passes.

**Root classification:** This is bounded integration closing the previously identified captured-input and projection gaps. No new architectural root or review-loop stop condition was established.

## 3. Risks and next action

Deep new component ancestry growth remains unmeasured; the existing scheduler-growth results do not establish that separate bound. The closedness walk deduplicates work within each check, but this review does not claim aggregate growth bounds across an entire future application closure.

Next action: merge the independent verdicts and record acceptance of this native constructor checkpoint if the Code axis also reports GO. Full phase-three publication and consumer migration remain unfinished.
