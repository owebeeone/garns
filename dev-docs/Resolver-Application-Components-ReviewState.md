# Native selected-component construction — STATE-AXIS REVIEW

**Review object:** GARNS `0d4802f107a047fc9e42b0db087908ef8739a47e..c16591f2f816b9e7af90fced62043934dfaf69f5`; controlling document `dev-docs/Resolver-Application-Components.md`, implementation in progress.  
**Baseline:** Workspace `9e930f8382b4a60bc6b86c31494495fa36ba6119`; GARNS `c16591f2f816b9e7af90fced62043934dfaf69f5`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the verified working tree and committed delta.  
**Date:** 2026-11-03  
**Axis:** State: allocation permissions, immutable ownership, incomplete construction, retirement and recovery. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on its report. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. Both concern behavior admitted by this constructor, rather than the explicitly unfinished application migration.

---

## 0. Evidence base

Verified all three HEADs at review start and end. They remained unchanged. GARNS status showed only the two authorized untracked review prompts.

Read:

- Root/member instructions and the review-loop skill.
- The controlling component document and phase-three authority/boundary.
- Every changed production hunk.
- Source signature/default formation, registration, reference/member dispatch, causal symbol handling, application argument formation, component construction and environment ownership.
- Model dependence flags and existing selected-application context handling.
- New component tests, existing alias tests, and the B1 accessibility and B9 speculative-allocation contracts in `tests/test_concepts_boundaries.py`.
- The supplied final construction and focused regression logs.

Independently executed the two permitted binaries:

```text
native/target/debug/deps/scheduler_components-c12871c69f090b8a --test-threads=1
native/target/debug/deps/scheduler_aliases-0c851b94aa40c0ba --test-threads=1
```

Results: **11 component tests and 6 alias tests passed**.

The counterexamples below were established by source tracing. They were not executed: custom probes and builds were outside the permitted command set. No files were modified or peer report consulted.

## Problem, requirement provenance, and scope

The operator authorized completing phase three: native application semantics and results, switching Python consumers, and end-to-end verification. The concrete construction gap is demonstrated by the baseline source dispatch: `Kind::Instance` previously became an opaque nominal declaration rather than selecting a target and preserving owned component identity.

Using the existing scheduler and existing `InstanceKey`/`CreationId` services is a localized remedy within the authorized GARNS native resolver/model/test boundary. No dependency, grammar or Taut change is required or introduced.

This checkpoint expressly leaves production switching, graph publication, selected-body checking, pending construction support and canonical creation-obligation transport unfinished. Those omissions are not findings here. However, the implemented boundary claims to reject unsupported pending construction and prevent speculative allocation. The counterexamples cross those claimed boundaries and therefore remain in scope.

## 1. Findings

### [P2-1] Plain signature dependencies bypass the creation-effect gate

**Location:** `native/resolver/src/templates/retained_selection/source_uses.rs:269–278`; bypass through `source_signature.rs:57–71` and `source_task.rs:756–789`; allocation at `source_creation.rs:160–174`.

**Violated invariant:** Inspecting a candidate or canonical interface must not allocate a new component. An unsupported effectful dependency must fail before allocation, including when reached indirectly through a signature.

Consider:

```garns
module Provider {}
create Provider as provider

module Factory[component C=provider] {}

module Pick[type T] {}
specialize[type T] module Pick[T]
requires supports(Factory) {}

module Test {
    alias A=Pick[Integer]
    alias Good=Text
}
```

Trace:

1. The guard describes `Factory` through causal symbol handling.
2. Because `Factory` has formals, that handler requests plain `Source::Symbol(Factory, ...)`.
3. `evaluate_symbol` requests its signature.
4. Signature formation eagerly evaluates the non-value default `provider` through plain `Source::Reference`, without carrying the guard’s creation permission.
5. Plain reference dispatch requests `Source::Symbol(provider, ...)`.
6. The new instance branch requests `Source::Creation` directly. It does not pass through the causal symbol gate.
7. The creation producer selects `Provider` and interns an instance.

The speculative guard has therefore allocated `provider` before its final outcome, regardless of whether describing the bare family subsequently succeeds or fails. A later error does not undo that instance or its cached source result. Signature constraints and nested source-reference dependencies expose analogous bypasses.

**Impact:** The new allocation boundary is enforced at one access route, rather than at the effectful operation and every dependency reaching it. Rejected or unsupported interface inspection can retain component state.

**Required correction:** Ensure the creation producer receives and enforces an explicit effect contract through signature/default/constraint and other plain-source dependencies. Alternatively, fail closed before following these effectful dependencies in this checkpoint. Merely adding another causal-symbol special case is insufficient.

**Closure test:** Add the source above and a constraint-mediated variant. Assert no instances are allocated by the guard or canonical inspection, including rejected/unsupported outcomes, cold/warm query orders and healthy recovery. Preserve ordinary explicit creation arguments and their existing passing tests.

### [P2-2] Captured unbound owners are mistaken for closed creation targets

**Location:** `source_creation.rs:69–96`; supporting member environment formation at `source_task.rs:960–968` and dependence classification at `templates/model.rs:608–636`.

**Violated invariant:** A creation whose target still depends on an unbound enclosing definition must not become a completed component. Under this checkpoint’s stated coverage, it must return explicit unsupported coverage without allocation.

Consider:

```garns
module Outer[type T] {
    public module Inner {
        public alias Item=T
    }
    public create Inner as child
}

module Test {
    alias A=Outer.child
}
```

Trace:

1. `Outer` resolves to an open `Term::Family`.
2. Member lookup permits its `child` member and creates an owned `Outer` environment with no binding for `T`.
3. The creation target `Inner` resolves as a bound nested definition carrying that lexical environment.
4. Applying `Inner` supplies no explicit arguments: its own header has no formals.
5. `contains_dependent(definition)` examines the application’s family and explicit arguments. `Term::Family` and `Term::Bound` do not inspect their captured environments for missing or dependent lexical formals.
6. The empty-argument application therefore appears nondependent. Its selected environment is accepted, and `Store::instance` is called despite the unbound enclosing `Outer.T`.

The returned component can later expose a still-dependent `Item`, contradicting its completed construction status.

**Impact:** The pending-construction check covers explicit argument dependence but misses lexical captures. An open definition can produce a concrete component identity instead of remaining pending or explicitly unsupported.

**Required correction:** Establish target closedness from the selected environment and relevant lexical owners/captures, including missing bindings. Do not treat the term’s existing dependence flag as a complete closure certificate. Retain concrete enclosing-creation captures and their distinct identities.

**Closure test:** Add the source above and a variant forwarding an explicitly dependent enclosing argument. Require pending behavior or the checkpoint’s documented unsupported error, with zero allocated instances. Include concrete `Outer[Text]` and `Outer[Integer]` creations and verify correct child bindings, distinct identities, warm repeats and recovery.

## 2. Invariant analysis

The permitted tests corroborate:

- Repeated accesses reuse one instance; separate creation sites and identical arguments under separate parents retain distinct identities.
- Concrete defaults, specialization and component-member bindings survive the new environment layers.
- Direct private accesses remain hard; dependent accessibility follows the existing B1 rejection policy.
- Tested creation cycles retire with an instance-cycle diagnostic, and healthy subsequent queries succeed.
- The explicit causal guard case allocates nothing.
- Existing alias sharing, caller-specific visibility and causal regressions remain passing.

Those positive cases do not cover indirect signature effects or unbound lexical captures.

The changes introduce session-local state only. Filesystem durability and process-restart transactions do not arise. Scoped token removal and root cleanup are present, but cleanup cannot reverse allocations performed through the bypass in P2-1.

## 3. Risks and next action

The new ancestry scan walks every parent for each creation. Its growth and work accounting deserve focused measurement before the complete application closure is claimed; the supplied growth tests concern existing scheduler paths, not long newly constructed component chains. No independent performance finding is asserted here.

Next action: remediate both construction-boundary findings in one patch, add their regression cases, and return the revised settled tuple for originating closure checks. Production switching and full phase-three acceptance remain unfinished.
