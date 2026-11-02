# Native selected-component construction — CODE-AXIS REVIEW

**Review object:** GARNS `0d4802f107a047fc9e42b0db087908ef8739a47e..c16591f2f816b9e7af90fced62043934dfaf69f5`; controlling `dev-docs/Resolver-Application-Components.md`, implementation in progress.

**Baseline:** Workspace `9e930f8382b4a60bc6b86c31494495fa36ba6119`; GARNS `c16591f2f816b9e7af90fced62043934dfaf69f5`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Read working-tree sources against the committed delta. All three HEADs matched at review start and end.

**Date:** 2026-11-03

**Axis:** Code — semantic interfaces, call graphs, effect permissions and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision resolving P2-1 and P2-2 as specified without material expansion of this constructor checkpoint.

---

## 0. Evidence base

Read the public `Term::Component`, `Store::component_environment` and `environment_instance` interfaces before the controlling construction document. Read applicable root/member instructions, the review-loop skill, phase-three scope and causal-contract principles.

Inspected every production hunk and the new tests, plus surrounding:

- `templates/retained_selection/source_signature.rs:10–165`.
- `source_task.rs`, including registration, signature requests, symbol evaluation, creation dispatch and member identity.
- `source_uses.rs`, including causal symbol/member requests.
- `source_binding_task.rs` and causal application/binder paths.
- `templates/admission.rs:17–140`, `resolve.rs::application_context`, environment interning and semantic term identity.
- Existing component/visibility acceptance cases, including `tests/test_concepts_boundaries.py` B1 and structural component contracts in `tests/test_composition_revision.py`.

Independently executed the two authorized existing binaries:

- Construction suite: **11 passed**.
- Alias suite: **6 passed**.

Inspected the supplied focused/final logs. Their other Rust results were not independently rerun. No files were written, builds performed or current peer reports read. Only the two authorized untracked prompt files were present.

The counterexamples below are deterministic source traces; arbitrary probe construction/execution was outside the permitted commands.

## Problem, requirement provenance, and scope

The operator authorized completing native application semantics and moving Python consumers to Rust, with Taut, grammar and dependencies unchanged. Before this patch, source resolution treated an authored creation as an opaque nominal instance declaration. Reusing the existing scheduler and instance interner is a supported localized foundation for supplying selected definitions and distinct creation identities.

The patch stays within authorized GARNS resolver, model, tests and evidence components. No dependency or infrastructure prerequisite was introduced. The checkpoint explicitly leaves production switching, publication, pending construction and direct creation references within canonical/probe evaluation unfinished; those missing outcomes are not findings here.

Both findings concern the constructor’s admitted behavior and claimed effect boundary. P2-1 demonstrates allocation despite the explicit unsupported boundary. P2-2 is incorrect rejection of a concrete, fully bound component argument with a satisfied structural contract. Neither requires broadening the component, repository or language scope.

## 1. Findings

### [P2-1] Signature defaults bypass the speculative creation gate

**Location:** `native/resolver/src/templates/retained_selection/source_signature.rs:57–71`; new unguarded creation dispatch at `source_task.rs:780–789`; gate at `source_uses.rs:269–278`.

**Violated invariant:** Canonical alias/probe evaluation must not allocate a new component. Returning unsupported coverage must not leave such allocation behind.

The gate covers only `source_uses::symbol_use`. Signature construction resolves every non-value default through plain `Source::Reference`, whose `Source::Symbol` evaluation invokes `Source::Creation` without checking that gate or any effect permission.

**Counterexample:**

```garns
module Provider {}
create Provider as provider

module Use[component C=provider] {}

module Choose[type T] {}
specialize[type T] module Choose[T]
requires supports(Use[]) {}

module Test {
    alias A=Choose[Integer]
    alias Good=Text
}
```

When the guard obtains `Use`:

1. Causal symbol evaluation requests plain `Source::Symbol(Use, ...)`.
2. Because `Use` has formals, symbol evaluation requests its signature.
3. Signature construction eagerly resolves the `provider` default, before deciding whether the application needs it.
4. This plain reference reaches `Source::Symbol(provider, ...)`, then the new `Source::Creation` branch.
5. The constructor selects `Provider` and interns its instance. The causal gate was never encountered for that reference.

A later unsupported error during default consumption cannot undo that interning. The same bypass is reachable while canonical alias evaluation obtains a family signature, and can occur even when an explicitly supplied argument makes the default unnecessary.

**Impact:** Read-only speculative evaluation mutates component state despite the documented permission boundary. Current tests cover a direct guard reference, not creation references reached through signature metadata.

**Required correction:** Ensure signature constraints/defaults cannot execute creation through the plain source path without an authorized effect context. Defer effectful defaults or fail closed before allocating. Preserve the distinction between immutable semantic/signature sharing and caller-specific effect permission; do not merely grant signatures the ordinary application token.

**Closure test:** Add the program above and a canonical-alias variant. Assert no instance allocation after the speculative query, including error/retry and healthy-query recovery. Include an explicitly supplied argument with an unused creation default, plus an ordinary authorized creation/default control. Verify cold and warm query orders.

### [P2-2] Valid component arguments always fail module-surface constraints

**Location:** `native/resolver/src/templates/admission.rs:69–73`; new component category at `model.rs:998`.

**Violated invariant:** A selected component satisfying a declared public surface must pass its component formal’s structural constraint.

The new wrapper correctly reports `Category::Component`. However, `compatibility_plan` accepts a `Term::Surface` constraint only when the actual category is exactly `Category::Module`. It returns `Done(false)` for every concrete selected component before reaching the newly added component-aware `application_context`.

**Counterexample:**

```garns
module Contract {
    public type Item=Text
}
module Provider {
    public type Item=Text
}
module Need[component C:Contract.Surface] {}

create Provider as provider
create Need[provider] as needs

module Test {
    alias A=needs
}
```

The ordinary creation application selects `provider` and supplies its `Term::Component` to `Need`. Component-kind admission succeeds, but the surface check returns false solely because that term is not a module category. The valid program receives `E_CONSTRAINT`.

**Impact:** Structural contracts reject correct component dependencies. The new unconstrained component tests do not exercise this existing language contract.

**Required correction:** Admit selected components to public-surface structural checking using their selected definition and owned environment. Preserve component-versus-definition kind checking and public-only member admission.

**Closure test:** Add the matching program above as a successful construction. Add missing, private and wrong-typed public members as rejection controls. Include a templated selected provider so resolved bindings, rather than only matching names, determine compatibility. Keep the existing rejection of unselected nested definitions as component arguments.

## 2. Invariant analysis

The exercised identity cases hold: repeated access reuses an instance; separate authored sites and distinct parents with identical arguments retain distinct children. Member lookup preserves selected specialization and enclosing type bindings. Creation cycles and world/build ownership errors do not expose another completed child instance, and healthy queries recover.

The construction path requests existing source/selection dependencies rather than invoking a recursive resolver. Alias sharing and direct private-access tests remain green. Dependent accessibility rejection remains consistent with the existing B1 contract.

The explicit permission-token lifecycle is localized and cleaned up after ordinary application completion and root retirement. Its weakness is coverage: signature evaluation reaches creation without passing that boundary, as P2-1 establishes.

Public interfaces are coherent as a preparatory native model addition. No CLI, graph wire or Taut change was introduced, and no production application completion is falsely claimed.

## 3. Risks and next action

The ancestry scan is linear in owner depth per creation; current tests do not establish growth bounds for deep new component trees. This is a verification limitation, not an additional demonstrated blocker.

Next action: correct both findings in one bounded patch, add their regressions, and return the revised settled tuple for originating-finding verification. Full application publication and consumer migration remain unfinished.
