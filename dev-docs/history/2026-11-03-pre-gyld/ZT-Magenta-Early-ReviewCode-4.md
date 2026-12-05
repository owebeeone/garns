# ZT-Magenta continuation — early causal-path architecture check

**Verdict: NO-GO for propagating this mechanism until the causal-result and scalar-boundary findings below are corrected.** This is an early architecture check, not final-batch acceptance.

The representative `alias_patterns_are_scheduler_only` test passes. The new demands use the existing runtime and correctly include both semantic `EnvironmentId` and `UseContext`—token and use environment—in their identities. Source signatures, binding, selection, member identity and bounded scalar computation are reused. No asynchronous Session/frame borrow spanning a suspension was found in the inspected representative path.

The passing fixture does not yet establish correctness for constructed application causes, higher-order forwarded family views, pending identities or independent hard failures.

## Findings

### P2-C1 — application completion drops argument causes from aggregate result facets

**Location:** `retained_selection/source_uses/application.rs`, final module application result in `complete`.

The result is derived using:

```rust
ArgumentUse {
    term: application,
    environment: bc.environment,
    member_evidence: member,
    ..rv
}
```

`rv` is commonly a closed lexical family use. Unlike the established application constructor, completion does not accumulate supplied argument evidence into the application’s value, validity and shape facets or retain its constructor link.

Consequently, `alias Wrap[value N:Integer] = Box[N]` can return a whole application with closed payload evidence even when `N` carries the caller’s token. Exact argument-child bindings do not replace aggregate facets: deferred comparison consumes `expected.evidence`.

**Impact:** a non-deduced mismatch against closed `Box[1]` can lose dependence on the captured `N`, making a support failure hard or producing an incomplete selection witness.

**Correction:** construct the complete causal application result using the shared application-facet rules, preserving argument causes, member-choice causes, constructor link and exact child bindings. Do not reconstruct causal results from the plain semantic term.

**Closure:** scheduler-only replay/probe cases where a constructed expected application depends on one caller argument and the compared application is closed. Verify success, dependent rejection, an independent hard error, caller order and warm reuse; assert facets/routing as well as answers.

### P2-C2 — comparison reduction preserves an earlier soft error over a later hard error

**Location:** `source_uses/scalar.rs`, comparison accumulator.

The arm `(Some(Err(e)), _) => Err(e)` precedes handling a later error. A prior token-dependent failure therefore masks an independently malformed later operand.

**Reproduction shape:**

```garns
alias Chain[value N:Integer] = 0 < (1 / N) < (1 / 0)
```

Use `Chain[N]` as a deferred specialization check and instantiate with `N = 0`. The first division failure depends on the captured argument; the later literal division by zero must remain hard. The current accumulator can retain the earlier soft failure and reject the candidate instead.

**Correction:** propagate a hard completed comparison result before combining it with an earlier soft result, preserving authored hard-failure precedence.

**Closure:** scheduler-only alias-replay regression for this chain, including the reversed hard/soft order and warm repeats.

### P2-C3 — pending causal scalar identity drops its semantic environment

**Location:** `source_uses/scalar.rs::combine`, dependent-result arm as first inspected.

The initial implementation called:

```rust
defer_constant(at, scope, s.store.empty_environment())
```

This conflates the same pending expression evaluated under distinct immutable bindings.

**Correction:** preserve the demand’s semantic environment when interning a pending result, or explicitly decline the unsupported case.

The implementer began threading the environment during this inspection. The original defect is documented here; independent closure still requires its context-distinction regression.

### P2-C4 — formed-input application bypasses family-contract forwarding

**Location:** `source_uses/application.rs`, `if let Some(pack) = formed`.

The formed-input branch binds synchronously and returns directly through `complete`, bypassing the `contract` forwarding logic used by the written-input branch. For a `FamilyView` receiver, this can manufacture an application of the formal/view instead of forwarding completed arguments to the supplied family.

**Reachable shape:** higher-order alias replay through two forwarding aliases:

```garns
module Base {}
module P[module X = Base] {}

alias Inner[module F[module X = Base]] = F[]
alias Outer[module G[module X = Base]] = Inner[G]
```

Replay `Outer[F]` in a candidate whose captured `F` is `P`. The nested views must preserve both formal contracts and ultimately produce `P[Base]`.

**Correction:** make formed and written inputs share contract completion/forwarding. Required defaults remain graph dependencies; an unsupported formed path must decline explicitly rather than constructing the wrong application.

**Closure:** scheduler-only nested-forwarding replay test comparing the result with explicit `P[Base]`, including different supplied/formal defaults, both caller orders and warm reads.

### P2-C5 — proof-budget errors become false token-membership answers

**Location:** `source_uses/scalar.rs`, the three `uses.contains(...).unwrap_or(false)` calls.

`Uses::contains_at` can return a resource failure through `budget.frame`. Treating that failure as `false` changes rejection permission or dependence without establishing membership.

**Impact:** a proof-depth failure can become an unrelated hard semantic error or a closed dependency, losing the resource diagnostic.

**Correction:** propagate membership failures as closed `UseFailure`s. A failed membership query cannot authorize either positive or negative semantic conclusions.

**Closure:** a focused proof-membership resource regression plus a scheduler-only failure/reuse case. Confirm the resource diagnostic survives and a later valid demand remains usable.

## Additional architecture observations

- The `retained_isolated_check` extraction shares the existing stage reduction rather than introducing a second reducer. Preserve its availability checks when broadening replay to candidate defaults and partial captures.
- The formed causal branch currently enumerates use packs and creates term arrays. That is not sharing evidence; storage, hashing, comparison, traversal and projection measurements remain necessary before claiming variadic performance.
- Source plain/causal scalar and application paths still contain parallel scheduling logic. Their convergence and retirement remain required; this early check does not approve permanent duplicate evaluators.
- Explicitly unsupported causal expansion/index/probe/condition cases remain implementation gaps. They must not become accepted unsupported answers.

## Evidence and integrity

Ran:

```text
cargo test -p garns_resolver --test scheduler_variadics alias_patterns_are_scheduler_only -- --nocapture
1 passed; 0 failed
```

The review concerned a live early working path, not a frozen manifest. The implementer was notified of findings as discovered and began corrections. No reviewer files or Git state were changed. Heads remained workspace `c7d5eab` and GARNS `eb38b3f`. The prior `.3` checkpoint and unfinished storage stash remain separate from acceptance of this new causal mechanism.
