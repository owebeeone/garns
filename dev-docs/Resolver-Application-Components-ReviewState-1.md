# Native selected-component construction remediation 1 — STATE-AXIS REVIEW

**Review object:** GARNS `0d4802f107a047fc9e42b0db087908ef8739a47e..13f75aae1250852085923aceb86e5e49d3335366`; remediation of `c16591f2f816b9e7af90fced62043934dfaf69f5`; controlling `dev-docs/Resolver-Application-Components.md`, implementation in progress.

**Baseline:** Workspace `e2bd5bfda5e40e979f0bdaa3399cf879b8c68791`; GARNS `13f75aae1250852085923aceb86e5e49d3335366`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the verified working tree and committed diffs. All three HEADs matched at review start and end.

**Date:** 2026-11-03

**Axis:** State — originating-finding closure, effect provenance, incomplete construction, ownership and recovery. Independent, adversarial, read-only. No current-round peer report was consulted. Filed verbatim by the lane owner.

**Verdict: NO-GO** — State P2-1 is closed; State P2-2 remains open for transitive captured actuals. This is the existing lexical-closedness integration root, not a newly established architectural root. I pre-commit to GO on a revision closing the remaining counterexample below while preserving the focused controls.

---

## 0. Evidence base

Read applicable root/member instructions, the review-loop skill, phase-three/component scope, both original component reports, and `Resolver-Application-Components-RemPlan-1.md`.

Inspected all changed production hunks, particularly:

- `templates/retained_selection/source_task.rs`: effect-mode propagation, memo keys, creation dispatch and member environments.
- `source_signature.rs`: deferred component defaults and read-only signature dependencies.
- `source_creation.rs`: selected-target checks, lexical closedness, owner cycle checks and allocation.
- `source_uses.rs`, `source_binding_task.rs`, causal application/default formation, and the new read-only selection/call boundaries.
- `templates/model.rs`: component/environment identity and dependence classification.
- `resolve.rs::application_context`, structural admission and public-member discharge.
- The seventeen component tests, existing alias tests, B1 accessibility and B9 speculative-allocation controls, and relevant causal-contract principles.

Independently executed the authorized binaries:

```text
native/target/debug/deps/scheduler_components-c12871c69f090b8a --test-threads=1
native/target/debug/deps/scheduler_aliases-0c851b94aa40c0ba --test-threads=1
```

Results: **17 component tests and 6 alias tests passed**.

Inspected `/tmp/garns-components-remfinal.log`, which records 68 unique focused tests passing across component, library-entry, graph, alias, growth and scheduler-review targets. The nested subprocess result is not an additional unique test. Results beyond the two binaries above were inspected, not independently rerun.

The remaining counterexample is established by source tracing; custom probes/builds were not permitted. No files were modified. Final status showed only the two authorized untracked remediation prompts.

## Problem, requirement provenance, and scope

The operator authorized completing native application semantics and switching Python consumers to Rust, while retaining the Taut pin and leaving grammar/dependencies unchanged. The observed constructor gap was concrete: authored creations previously resolved as opaque nominal instance declarations.

Using the existing scheduler and instance interner is a localized remedy within the authorized GARNS resolver/model/test boundary. The new effect mode addresses a demonstrated signature-dependency bypass without introducing dependency or infrastructure prerequisites.

This checkpoint still excludes production switching, application reports, graph publication, selected-body checking and complete pending/canonical-creation support. Those unfinished outcomes are not findings here. The remaining issue instead crosses the constructor’s claimed fail-closed boundary: an incompletely captured supplied definition can still produce a completed component.

## 1. Prior-finding closure

| Finding | Verification | Disposition |
|---|---|---|
| State P2-1 — signature dependencies bypass creation permission | The executed regressions cover bare-family inspection, applied defaults, constraints, canonical aliases, unused defaults, ordinary consumed defaults, cold/warm orders and recovery. Source inspection confirms read-only mode propagates through signature dependencies and forbids creation before producer lookup; memo identities include the mode. | **Closed** |
| State P2-2 — unbound lexical captures become completed components | The original direct `Outer.child` case now fails before allocation, and the forwarded symbolic case remains pending without allocation. Concrete owner controls pass. However, supplied `Bound` actuals with unbound captured owners still pass the new shallow formal-value check, as detailed below. | **Open** |
| Prior Code P2-2 — selected components rejected by public-surface constraints | Matching, missing, private, wrong-typed and templated-provider controls independently pass. Component-aware structural context and public-only lookup are present. | **Correction corroborated; Code retains its closure duty** |

### [P2-2, retained] Closedness validation does not inspect captured environments of supplied actuals

**Location:** `native/resolver/src/templates/retained_selection/source_creation.rs:98–123`, especially the formal-value test using `contains_dependent`; supporting classification in `templates/model.rs:608–638`, and `source_task.rs` member/environment construction.

**Violated invariant:** A completed component must not retain a supplied argument whose meaning depends on missing lexical bindings. The checkpoint must preserve pending state or return explicit unsupported coverage before allocating that component.

The remediation traverses the selected declaration and its lexical owners, but tests each bound formal value only with `Store::contains_dependent`. That flag still does not inspect the captured environments of `Term::Bound` or `Term::Family`.

**Exact closure case:**

```garns
module Outer[type T] {
    public module Inner {
        public alias Item=T
    }
}

module Use[module M] {
    public alias Item=M.Item
}

create Use[Outer.Inner] as bad

module Test {
    alias A=bad
    alias Good=Text
}
```

Deterministic source sequence:

1. `Outer` resolves to an open family.
2. Looking up `Inner` creates an owned `Outer` environment without a binding for `T`.
3. Because `Inner` has no own formals, source symbol evaluation produces a `Term::Bound` carrying that environment.
4. Ordinary application binding supplies this term as `Use.M`. It is a module-category actual. The auto-application condition applies to `Term::Family`, so this bound actual is retained.
5. The dependence flag for the bound actual is false: `Store::intern` falls through to the nondependent default for `Term::Bound`.
6. The applied `Use` likewise appears nondependent.
7. The new creation loop checks `Use.M`: it exists and its dependence flag is false. `Use` is file-owned, so the lexical-owner traversal never visits the `Outer` captured inside that actual.
8. The constructor reaches `Store::instance` and returns a completed `Term::Component`, although its supplied module’s `Item` still depends on missing `Outer.T`.

**Impact:** Moving the same unbound nested definition into a supplied module argument bypasses the repaired direct-owner check. Incomplete construction is still represented as completed component identity.

**Required correction:** Establish closedness transitively through supplied semantic values and their captured environments, including missing lexical bindings. Do not rely solely on the current dependence bit for bound/family/application values. Preserve legitimate first-class family contracts and concrete captures; the requirement is not to reject every family merely because it has its own formal interface.

**Closure tests:** Add the exact program above. Require pending behavior or `E_SCHEDULER_UNSUPPORTED`, with zero allocated instances. Add an explicitly dependent captured actual, concrete `Outer[Text].Inner` and `Outer[Integer].Inner` controls, warm repeats, query-order permutations and healthy recovery. Preserve the original direct-owner and component-default/effect tests.

**Root classification:** This is incomplete closure of original State P2-2: captured environment closedness is still inferred from a term flag that omits those environments. It is not a third new architectural root or a reason, on this evidence, to stop the lane for redesign.

## 2. Invariant analysis

The effect correction holds under inspection and permitted execution. Signatures, registration, canonical aliases and probes cannot inherit ordinary creation mode. Forbidden creation is checked before canonical producer lookup, so warming an ordinary result does not authorize a read-only caller. Deferred component defaults avoid evaluating unused defaults and still support ordinary demanded defaults.

The exercised identity, specialization, ownership, visibility and recovery cases remain passing. Distinct sites and parents retain distinct components. Existing alias sharing and causal tests remain green.

The remaining state boundary is closedness, not effect permission or publication atomicity. No persistent-write or restart protocol is introduced by this change.

## 3. Risks and next action

Deep new component-tree ancestry work remains unmeasured; existing scheduler growth tests do not establish that new path’s growth. This remains a verification limitation rather than an additional demonstrated defect.

Next action: correct the transitive captured-actual case within State P2-2, add its regression and concrete controls, and return the revised settled tuple for focused verification. Full phase-three application migration remains unfinished.
