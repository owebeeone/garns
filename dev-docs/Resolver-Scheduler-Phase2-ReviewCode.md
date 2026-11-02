# Resolver-Scheduler-Phase2 — CODE-AXIS REVIEW

**Review object:** GARNS diff `6d820a6..674441f6be519c1d1659651f10f5acff3aae4a0b`; controlling document `garns/dev-docs/Resolver-Scheduler-Phase2.md`, implementation complete and independent review pending, 3 November 2026.  
**Baseline:** Workspace root `c68813c18a825580a1cc6f2fcd04933652a15f68`; GARNS `674441f6be519c1d1659651f10f5acff3aae4a0b`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the clean checkout and committed diff. All three HEADs verified unchanged at review start and end.  
**Date:** 3 November 2026  
**Axis:** Code: architecture, interfaces, call graphs, ownership, visibility and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. I pre-commit to GO on a revision that resolves P2-1 as specified, provided the correction does not introduce another material defect.

---

## 0. Evidence base

Inspection only; no writes, builds or tests were performed.

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md`, and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- `Resolver-Scheduler-Phase2.md`, including authorized boundary, sharing, contract repairs and verification.
- `RustResolver-CausalContract.md`, particularly the principle, resource/cycle invariants and D-28 amendment.
- Relevant `RustResolver-CausalContract-Cells.md` amendments and decision mappings, including T-S21.
- `RustResolver-DecisionRequests.md`, including D-25 and D-28 through D-33.
- `RustResolver-MigrationBacklog.md`, particularly the current completion record and graph-first scope.
- GARNS diff statistics and targeted diffs for scheduler tasks, guard projection/proofs, source contract admission and changed tests.
- `templates/resolve.rs`, including normal entry, environment ownership and alias target lookup.
- `retained_selection/source_task.rs`, especially lines 157–202 for depth propagation, source execution/memoization, symbol evaluation and lines 878–1002 for member visibility.
- `retained_selection/source_alias.rs`, including canonical keys, producer memoization, caller projection and lazy environment rebasing.
- `retained_selection/source_uses.rs` and its application, builtin, description and scalar modules.
- `retained_expression_plan.rs`, especially the source-active `SourceUse` planning route.
- `retained_selection/value_task.rs`, especially lines 20–43.
- `retained_selection/source_binding_task.rs`, especially lines 37–98.
- `retained_selection.rs`, especially `retained_job` at lines 318 onward.
- Scheduler task, member and support execution paths and their depth checks.
- `tests/scheduler_aliases.rs`, `scheduler_pending.rs`, and changed `retained_formal_members.rs` assertions.

Read supplied verification logs:

- `/tmp/garns-phase2-isolated-final.log`: successful Rust test targets, consistent with the recorded 503 passing tests and one existing ignore.
- `/tmp/garns-phase2-verified-python-3.11.log` and `3.14.log`: each reports 21 passing tests and 19 passing subtests.

`git status --short` was empty at start and end. Searches for synchronous resolver entries found the normal entry routed to the scheduler and no retained production recursive evaluator escape in the inspected paths.

## Problem, requirement provenance, and scope

The operator requested one Rust resolver driven by the existing scheduler, removal of superseded evaluators and caches, repair of remaining contract violations, and preservation of meaningful-binding sharing, caller-specific visibility and original resource limits.

The observed architectural problem was the scheduler operating beneath recursive plain/use evaluators, with duplicate execution and caches. The implementation addresses that problem: `Session::resolve` enters the source scheduler; source formation, selection and causal consumers use its runtime; alias producers share semantic work while projecting caller evidence separately.

Authorized editable components are GARNS resolver/scheduler/graph code, necessary native integration, synthetic tests and migration evidence. Taut, grammar, parser and dependencies remain reference-only. The inspected diff is confined to resolver code, tests, a graph golden and migration documents. No dependency or infrastructure expansion is presented as a prerequisite.

Retaining the supported scheduler and migrating its callers is consistent with the requested remedy. No broader replacement infrastructure is necessary. The remaining defect has a localized remedy within the authorized resolver boundary.

Phase-three Python application/CLI migration, release and Taut changes remain deferred. They do not cause this verdict. P2-1 concerns the explicitly preserved resolver resource contract.

## 1. Findings

### [P2-1] Source expression requests reset contextual expansion depth across selection boundaries

**Location:** `garns/native/resolver/src/templates/retained_selection/value_task.rs:31–41`, together with `source_task.rs:174–192` and `source_binding_task.rs:68–75`.

**Violated invariant:** Original resource limits must remain effective across meaningful expansions. D-28 requires resource failures to remain hard and contextual execution to retire rather than continue indefinitely. The phase-two document specifically claims that depth is charged to meaningful expansions.

The `ExpressionKind::SourceUse` branch sends its source dependency with depth `0`. In `source_task::request`, a request whose owner is not `Operation::Source` accepts that supplied depth directly. Consequently, entering a source expression from a selection job discards the contextual depth already accumulated by that job.

This source expression can itself request another concrete application. `source_binding_task::select` creates that application's job with the locally reconstructed source depth plus one. `retained_job` stores the supplied depth; it does not restore the ancestor's depth or impose a separate cumulative expansion bound.

**Source-trace counterexample:**

```garns
module Loop[value N:Integer]
requires evaluate(Loop[N + 1].Value > 0) {
    public alias Value = 1
}
module Test {
    public alias A = Loop[0]
    public alias Good = Integer
}
```

Resolve `A` in a session with a finite depth limit comfortably above this expression's fixed syntax depth, such as 64.

1. Selecting `Loop[0]` evaluates its requirement.
2. The comparison is planned as `SourceUse`: it is neither a direct concept call nor another specialized retained call form.
3. `value_task` requests that comparison at depth zero.
4. Its left operand requests and selects `Loop[1]`.
5. `Loop[1]` evaluates the same requirement through another non-source expression task, again requesting source work at depth zero.
6. This repeats for `Loop[2]`, `Loop[3]`, and so on.

Each application has a distinct meaningful binding, so completed memo reuse and semantic cycle detection cannot stop the chain. Each iteration traverses only the same bounded local syntax depth. The intended cumulative depth limit therefore does not stop these meaningful expansions.

This is a source-traced counterexample, not an executed probe; execution was prohibited by the review command boundary.

**Impact:** An input that should terminate with a positioned hard resource diagnostic can instead keep allocating scheduler jobs, environments and constants. Finite chains through the same route can also exceed the configured expansion limit without receiving the required diagnostic.

The modified depth sweep in `tests/retained_formal_members.rs` does not close this hole: it now checks the code only *if* resolution fails, so universal success would satisfy the assertion.

**Required correction:** Preserve contextual expansion depth when crossing from a retained selection/expression task into source work. Avoid double charging wrappers, but charge each new meaningful application expansion across both task families. Consult completed results before imposing contextual charges, as the existing sharing contract requires.

**Closure/regression tests:**

- Add a bounded recursive requirement using an arithmetic comparison around a nested module member, ensuring it takes `SourceUse`. With more expansions than the configured limit, require a hard resource diagnostic; with a sufficient limit, require the expected result.
- Cover an increasing-binding nonterminating variant with a bounded test mechanism, requiring resource failure before an excessive number of jobs is created.
- After failure, resolve an unrelated healthy query and verify retirement and continued usability.
- Repeat warm and with another query order, preserving completed-result reuse.
- Strengthen the existing depth sweep to require failure for a demonstrably over-limit case, instead of merely validating failures when they happen.

## 2. Invariant analysis

- **One normal scheduler entry:** Held in the inspected call graph. `Session::resolve` delegates to `resolve_scheduled`; registration and source dependencies join the scheduler.
- **Retirement of recursive evaluators:** The inspected replacements and symbol searches support removal of the old production plain/use evaluator paths. Source-free literal evaluation remains a bounded service rather than a resolver callback.
- **Canonical alias sharing:** Producer keys use declaration and semantic environment, with definition-site canonicalization. Caller tokens and diagnostic sites remain outside the producer key. Tests cover equal and distinct bindings.
- **Caller visibility:** Member identity checks visibility before requesting the member producer. Private access depends on lexical scope, and public structural surface failures remain distinct. Inspected tests cover authorized/unauthorized query orders and warm reuse.
- **Caller-specific causes and D-25:** Alias consumers instantiate input-relative evidence. Candidate permission ownership excludes unrelated enclosing bindings while retaining recipe markers for later projection. The explicit enclosing-binding test preserves transparent member-alias evidence.
- **Pending versus empty:** The inspected builtin/application paths retain pending segments and distinguish known prefixes from unknown suffixes. Pending selection checks precede definitive body exposure.
- **Mandatory siblings:** Builtin formation retains a dependent rejection while checking later operands; application recovery separately schedules remaining independent written inputs.
- **Resource limits:** Failed at the retained-expression/source boundary described in P2-1. Existing direct-call depth checks do not establish coverage of this alternate path.
- **Conditional boundaries:** Inspected conditional test sections use enclosing modules. No misplaced conditional attribute was found in the targeted changes. This review did not independently rerun the reported syntax-aware check.
- **Graph compatibility:** Supplied Python logs support retained graph/record compatibility on Python 3.11 and 3.14. Those passing checks do not exercise the contextual-depth counterexample.

## 3. Risks and next action

The supplied passing suite is meaningful evidence for sharing, visibility, pending behavior and graph compatibility, but its depth coverage does not establish a cumulative limit across all scheduler task families.

The next action is one scoped remediation for P2-1, with explicit over-limit assertions and recovery checks, followed by focused re-review of the corrected task boundary. No dependency, parser, Taut or Python application change is needed.
