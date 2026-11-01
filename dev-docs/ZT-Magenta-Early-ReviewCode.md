# ZT-Magenta — early architecture check

**Verdict: NO-GO for propagation until P2-1 through P2-3 are corrected.** The peeling path itself passes scheduler-only answer and routing checks. This is an early mechanism review, not final-batch acceptance.

Reviewed uncommitted work over workspace `c7d5eabed00d56ec742dadc9158df97ed16e1a36`, GARNS `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`. Read workspace/member instructions and delivery policy. No files or Git state were modified by the reviewer. The preserved M4C-W1 stash was not applied.

Source-file SHA-256 at review:

- `source_task.rs`: `8C5FABB685E1FBFE1B11EAEE34981716A455ECE40CB75056CC5DB191606D7835`
- `source_binding_task.rs`: `A9EB904BA014EBFB43F74BF4FAAE79AC0DA6F2E5E1D7C3FC8EAF5FFD8D5A6D30`
- `source_registration.rs`: `A64CC147CD1987EB462D3441FEC26F2F3C0AAE235B8A79D68432C3C0B834C588`

## Problem, necessity and scope

Extending the existing runtime with authored-source dependencies is a demonstrated prerequisite: the previous entry path recursively resolved the reference/application/alias shell, and the existing retained member result carried constants rather than peeling’s type-valued `.Result`.

The new source operations use the same `Runtime`, selection producers, candidate work, matcher, ranker and resumable positional binder. Peeling does not merely wrap the old evaluator in a scheduler task. The source registration adapter shares declaration collection and duplicate validation. These changes fit outcome 1’s demonstrated prerequisites.

However, `resolve_scheduled` is currently an additive migration API. Normal `Session::resolve` and superseded supported operations remain. This is acknowledged incomplete work and cannot be presented as final evaluator retirement.

## Blocking findings

### P2-1 — symbolic member receivers panic while an immutable Session borrow remains live

**Location:** `native/resolver/src/templates/retained_selection/source_task.rs:243–255`, `member`.

The wildcard receiver arm calls `host.borrow_mut()` while `let session = host.borrow()` remains live and is still used to read `name`.

**Reproduction:** resolve the authored RHS of:

```garns
module Test[type T] {
    public alias A = T.Member
}
```

in an empty environment through the source scheduler. `T` is a `Term::Variable`, reaching the wildcard arm. It raises a `RefCell` borrow panic instead of a symbolic member result or supported diagnostic.

**Correction:** finish immutable receiver inspection, release the borrow, then intern the symbolic result.

**Closure test:** scheduler-only unbound receiver/member test asserting the result or explicit unsupported diagnostic and empty legacy audit; include a dependent application receiver.

### P2-2 — the purported strict entry can execute old signature dependencies

**Location:** `source_task.rs:114–118`; `resolve.rs`, `signature_node` → `make_signature`.

`Source::Signature` invokes the complete synchronous signature algorithm without proving its nested dependencies are bounded. Non-builtin constraints, non-value defaults and family-formal signatures can call `resolve_at` or recursive signature resolution. Empty audits for peeling do not establish structural strictness of the public source entry.

**Reproduction shape:**

```garns
module F[type T = Integer] {}
module Test {
    public alias A = F[]
}
```

The source signature producer resolves the non-value default through `resolve_at` before later source-selection eligibility can decline it.

**Impact:** a scheduler task can delegate semantic evaluation to the older route, contrary to the strict acceptance invariant.

**Correction:** request signature semantic dependencies as source nodes, or reject unsupported signature shapes before invoking any recursive evaluator. A strict source run must never silently permit an old call.

**Closure test:** non-value default and formal-dependent constraint scheduler tests that assert both the answer/explicit limitation and zero old-route calls. Ensure any strictness guard covers nested candidate/default/admission escapes too.

### P2-3 — warm source application demands reexecute completed selection producers

**Location:** `source_binding_task.rs:75–96`.

Every source runtime recreates a retained job and unconditionally requests `Operation::Selection`, even when the Session already has a reusable completed selection. `Operation::Selection` does not check that cache before starting matching/candidate/admission producers. Only publication notices the existing record and discards the new work.

**Reproduction:** repeat peeling’s `many` source demand in the same Session. The answer remains correct, but candidate matching/admission work runs again before cached publication.

**Impact:** unnecessary semantic reexecution and missing warm-reuse evidence. Merely asserting equal warm answers misses it.

**Correction:** consult reusable completed selections/failures before requesting their producers, while preserving contextual failure/resource semantics.

**Closure test:** snapshot candidate, matching, admission, guard and selection-publication work after the cold demand; assert warm source reads add none of that completed semantic work. Source shell/cache-lookup accounting may increase.

## Nonblocking observations and limits

- The expansion prepass evaluates expansions before written actuals. Investigation confirmed the baseline `source_binding_start` already does this. The initially raised ordering concern is **withdrawn as a batch regression**; changing it would require separate semantic evidence.
- Source nodes currently return plain terms. Before using their results across rejection/proof boundaries, establish how their causes are transported without explanation replay. No incorrect proof crossing was found in peeling’s closed type-result path.
- Source-site indexing still uses a pointer-keyed `syntax_index` with a scope check rather than a `(pointer, scope)` map. Alternating scopes can allocate duplicate source identities. Correct this before relying on broad cross-scope sharing.
- Normalize line endings before final review: the tracked-file diff currently contains large formatting-only churn.

## Verification

Ran:

```text
cargo test -p garns_resolver --test scheduler_variadics -- --nocapture
```

Result at execution time: **2 passed, 0 failed** (`peeling` and newly added forwarding/zip). No acceptance claim is made for remaining variadic cases, performance obligations or old-evaluator retirement. X-14, X-15 and X-17 remain open.
