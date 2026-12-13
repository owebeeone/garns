# Native selected-component remediation 1 — CODE-AXIS REVIEW

**Review object:** GARNS `0d4802f107a047fc9e42b0db087908ef8739a47e..13f75aae1250852085923aceb86e5e49d3335366`; focused remediation from `c16591f2f816b9e7af90fced62043934dfaf69f5`; controlling `dev-docs/Resolver-Application-Components.md`, implementation in progress.

**Baseline:** Workspace `e2bd5bfda5e40e979f0bdaa3399cf879b8c68791`; GARNS `13f75aae1250852085923aceb86e5e49d3335366`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the verified working tree and committed diffs. All three HEADs matched at review start and end.

**Date:** 2026-11-03

**Axis:** Code — originating-finding closure, semantic interfaces, scheduler dependencies and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its current report. Filed verbatim by the lane owner.

**Verdict: NO-GO** — both original Code findings are closed, but one new P2 finding blocks. The new finding is a bounded component-wrapper integration omission, not a new architectural root. I pre-commit to GO on a revision resolving P2-3 as specified.

---

## 0. Evidence base

Read the public component/model interfaces before the controlling document, then:

- Root/member instructions, review-loop skill, phase-three boundary, component contract, original Code/State reports and RemPlan-1.
- Original component implementation and the correction, particularly scheduler `Key.effects`, source memo/depth identities, source request dispatch, component construction and lexical closedness.
- Signature/default formation, causal application/default binding, member lookup, surface projection, structural admission and component-owned environments.
- Existing Python surface behavior in `garns/frontend/resolver.py:526–531` and dependent accessibility contracts.
- New construction regressions and supplied `/tmp/garns-components-remfinal.log`.

Independently executed the authorized binaries:

```text
native/target/debug/deps/scheduler_components-c12871c69f090b8a --test-threads=1
native/target/debug/deps/scheduler_aliases-0c851b94aa40c0ba --test-threads=1
```

Results: **17 component tests and 6 alias tests passed**. The supplied broader focused evidence was inspected, not independently rerun.

No builds, file writes, Git mutations or current-round peer-report access occurred. Status contained only the two authorized untracked remediation prompts.

## Problem, requirement provenance, and scope

The operator authorized completing native application semantics and moving Python consumers to Rust while retaining Taut, grammar and dependencies. The observed construction gap is concrete: baseline source dispatch represented creations as opaque nominal declarations rather than selecting targets with owned component identities.

The scheduler/model construction changes remain within authorized GARNS components. No dependency or infrastructure prerequisite was introduced. The correction replaces an incomplete access-route gate with effect provenance carried through scheduler dependencies and memo identities, while reusing canonical creation and alias producers.

Production switching, publication, selected-body checking and explicitly unsupported construction paths remain unfinished. Those missing outcomes are not findings in this constructor checkpoint. P2-3 instead affects a fully bound component used in the structural-constraint path the checkpoint now admits; it does not require canonical creation-obligation transport or broader application publication.

## Prior-finding closure table

I am the fresh replacement Code reviewer and inherited both original Code findings.

| Finding | Independent verification | Disposition |
|---|---|---|
| **Code P2-1 — Signature defaults bypass speculative creation gate** | Source dependencies now carry effect mode; signatures and canonical/probe evaluation become read-only, and forbidden creation requests fail before producer/cache lookup. Component defaults remain authored pending references until demanded. Executed regressions cover applied and bare-family guard inspection, canonical inspection, constraint-mediated paths, cold/warm orders, unused defaults, ordinary consumed defaults and healthy recovery. | **Closed** |
| **Code P2-2 — Selected components fail module-surface constraints** | Admission now permits component-category actuals to enter public-surface checking through their selected definition and owned environment. Executed matching, missing, private, wrong-type and templated-provider cases pass, along with unselected-definition rejection. | **Closed for its original counterexample** |
| **State P2-2 — Captured unbound owners appear closed** | Inspected the new lexical-formal binding check before instance interning and executed the open/dependent/concrete owner regression. Open paths remain unsupported or dependent without allocating; concrete captures preserve bindings and identity. | **Correction corroborated; State retains its closure duty** |

## 1. Findings

### [P2-3] Implicit surface projection does not recognize selected components

**Location:** `native/resolver/src/templates/retained_selection/source_task.rs:1095–1142`, particularly the cursor match in `surface_member`.

**Violated invariant:** A fully bound selected module component retains its public surface. Using a bound component formal’s surface must reach structural admission rather than attempt an authored member lookup for `Surface`.

**Counterexample:**

```garns
module Provider {
    public type Item=Text
}

module Need[component C, component D:C.Surface] {}

create Provider as provider
create Need[provider,provider] as needs

module Test {
    alias A=needs
}
```

This was source-traced, not executed, because custom probe execution/builds were outside the allowed commands.

The initial signature can retain the dependent `C.Surface` constraint. During ordinary binding, the first actual supplies a completed `Term::Component` for `C`. The binder then requests the second formal’s slot using the prepared prefix environment (`source_uses/application.rs:982–997`).

Resolving `C.Surface` retrieves that bound component. `surface_member` follows applications to families and recognizes nominal/bound/family terms, but does not handle `Term::Component`. It returns `None`. Ordinary member lookup then unwraps the component’s selected definition and searches its authored members for a declaration literally named `Surface`, producing `E_MEMBER`.

This is not the deferred direct-creation-reference case: the constraint reads the already-bound formal `C`, and no new creation is required. Existing module surface semantics apply to selected components as well; the Python frontend retains the module symbol kind and recognizes this projection.

**Impact:** A valid, fully bound component dependency is rejected despite satisfying the newly supported structural constraint. The current tests use `Contract.Surface` on an unselected module definition, so they miss the component-receiver projection.

**Required correction:** Teach implicit surface projection to recognize the component wrapper while preserving its selected definition, bindings and appropriate component identity. Keep the existing checks for unsupported open-family surfaces and public-only member admission.

**Closure test:** Add the program above and require successful construction. Also exercise direct ordinary `provider.Surface` projection, a templated provider, missing/private/wrong-typed member controls, warm repeats and healthy recovery. Existing structural and alias suites must remain passing.

**Root classification:** This is a bounded integration omission in the existing projection helper. It does not require changing the scheduler effect protocol, producer identity or component representation, and is not a new architectural root.

## 2. Invariant analysis

The original effect bypass is closed on the inspected paths: effect mode propagates through source dependencies and memo keys; pure signature/alias/probe requests cannot join an effectful creation producer. Ordinary default consumption remains supported.

Canonical alias sharing, direct private-access behavior, dependent accessibility, distinct creation sites and distinct parents remain passing. Lexical closedness now checks captured formal bindings before publishing an instance.

The admitted structural path correctly handles component actuals against module-definition surfaces. Its remaining gap is constructing a surface from a component receiver, as P2-3 describes.

## 3. Risks and next action

Deep component ancestry growth remains unmeasured by these new tests; existing scheduler-growth evidence does not establish that separate bound. No additional performance blocker is asserted.

Next action: correct P2-3 within the existing projection helper, add its regression and return the revised settled tuple for focused verification. Full phase-three migration remains unfinished.
