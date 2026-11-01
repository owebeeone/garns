# Rust resolver handoff after M4

Date: 1 November 2026. Operator-authorized checkpoint and transfer from G6AU.
Use the workspace lock in the commit containing this document to identify the
member revision. G6AU is a historical lane name, not a required development path.

## Resume here

Read the receiving workspace's `AGENTS.md` and `AGENTS_GWZ.md`, then the member's
`AGENTS.md`. Use GWZ for workspace status, synchronization and commits. Verify the
workspace and member revisions agree with the committed lock before editing.

The immediate baseline is reviewed **M4**, recorded at checkpoint
**G6AU-D31-M4-C** in [the continuation log](RustResolver-Continuation-Log.md).
The [migration backlog](RustResolver-MigrationBacklog.md) contains the approved
delivery/review policy and inheritance acceptance scaffold (section 7a). Its
older inventory and progress paragraphs are historical: the latest dated
checkpoint and decision records supersede stale statements such as "M1b next"
or D-32/D-33 awaiting decisions. Do not restart an inventory or reopen those
decisions merely because an older paragraph says they are pending.

This handoff records already-authorized development direction. The transfer task
itself changes documentation and checkpoints the reviewed implementation; it
does not implement the next batch or close any acceptance row.

## Baseline and evidence

- M1b joined root member selection and nested constant-member reads into one
  scheduler run per root member query, including captured module reads.
- M3 made parameter slots and callee signatures graph requests, sharing the
  existing algorithms. Bounded builtin lookup and admission helpers are not
  separate resolver implementations.
- M4 makes admitted value arguments and required value defaults graph requests
  driving one resumable binder. Completed steps are not replayed. The old
  synchronous support-probe preparation was removed.
- In the TargetOptions audit, in-graph `use-argument` fell from 102 to zero;
  `use-reference` remains 321. This is actual migration, not counter relabeling.
- M4's implementer/reviewer recorded: full debug suite **395 passed, 0 failed,
  5 ignored**; composition verification **331 passed**; the member legacy oracle
  passed; contextual comparison summary unchanged from M3. The 64-to-256 caller
  growth workload stayed at or below 4.00x on every counter.
- The review's P1 (lost probe permission on a default reading an earlier
  parameter) and P3 (overbroad diagnostic-message pin) are fixed with coverage.
  These are the existing reviewed results, not new independent test runs by the
  checkpointing agent. Avoid duplicating the baseline run without a reason.

**Qualification:** binder default evaluation is demand-driven, but signature
construction still evaluates defaults separately through the legacy constant
evaluator. Do not claim fully lazy defaults, completed argument migration, a
single production resolver or formal acceptance.

Other explicit remaining paths: type/module arguments, constraints depending on
earlier formals, pack segments, written constructor arguments in guards,
top-level application binding, scalar leaves and the broader backlog. A support
probe and a call can separately form equivalent arguments; measured growth is
linear but these formations are not shared across those contexts.

The six captured contextual populations have current control evidence; the
historical 458-context population is still largely unavailable, not a complete
parity pass. Consult the latest logs rather than treating a green summary as
coverage of unavailable records.

## Delivery in three outcome groups

The operator approved larger coherent batches with fewer review/approval cycles.
These are three overall outcomes, not a claim that the entire remainder needs
only three edits or three reviews. Retain the detailed backlog as an internal
checklist and respect actual dependencies between the groups.

### 1. Complete variadic coverage and performance

Start with one coherent continuation batch around the remaining argument/default
and expression dependencies needed by variadic resolution, rather than seeking
operator approval after each M4b/M5 sublabel:

- Remove duplicate signature-time default evaluation while preserving the
  signature's public semantic contract; use the existing M4 comparison switch
  to expose actual behavior differences, not to grandfather a discovered defect.
- Move written-constructor arguments in guards and the necessary related
  argument-formation paths into the existing graph. Reuse the resumable binder.
- Integrate the scalar/alias/member prerequisites needed by that deliverable
  through the existing evaluator and outcome/cause machinery. Keep unmigrated
  root and type/module paths explicit; a wrapper around old recursion does not
  count as a migrated semantic dependency.
- Reconcile the remaining variadic coverage list against current tests:
  typed/constrained/defaulted packs, nested packs in expansion positions,
  pack-dependent specialization patterns and non-deduced member-route checks.
  Separate supported older-route behavior from scheduler coverage and from
  confirmed unsupported semantics. Do not implement a speculative language rule.
- Address measured sharing costs through shared pack/proof representations and
  consumers: X-14 legacy projection and X-15 written-prefix recursive expansion
  remain quadratic. X-17's deferred-proof premise and observer determinism also
  remain open. Count preflight, projection/reporting and storage as well as tasks.

At batch start, record a concise bounded scope and required evidence. If the
whole group is too large, split at a coherent observable result, not at every
helper function. Report variadic completion separately from the total Rust port.

### 2. Complete the single scheduler-driven Rust resolver

Finish the remaining native entry points and excluded forms, using the M-series
checklist and strict route audit. Each semantic operation has one implementation
that produces both its result and causes. Pure bounded helpers can remain
synchronous. Retire duplicate legacy production evaluators and replay/caches as
their consumers migrate; no permanent legacy fallback or restart path is allowed.

Use the unchanged documented metadata examples as integration controls. The
inheritance-based variant is a future acceptance scaffold in backlog section 7a;
it is not implemented by the local-field TargetMembers control. Schedule it from
real dependencies. Reuse member/base requests in the existing graph, preserving
conflict evidence and caller-specific diagnostics; do not create an inheritance
evaluator. Broader graph-port dependencies can overlap this outcome as required.

### 3. Complete Rust graph production and application integration

Implement the G/P-series against D-32(a) and D-33(a), already decided:

- Rust owns the resolved graph and preserves the existing public graph contract.
  Explicit generic dependencies retain pending applications, symbolic inputs and
  bindings, origins and dependent declarations.
- Port remaining production semantics by area after the shared foundation.
  Connect the supported check/analyze/graph entry points to Rust. Python may be a
  wrapper or test oracle, but must not supply production resolution semantics.
- Prove parsed sources produce the expected Rust-owned graph and diagnostics,
  with no hidden fallback. Complete growth and strict-route evidence, then the
  required formal acceptance reviews. ARCH-1 through ARCH-6 remain open until
  their own evidence warrants closure.

## Review policy and boundaries

Use one implementer and one independent reviewer. For a new mechanism or changes
to binding semantics, context identity, failure boundaries, shared-proof
invariants or execution model, review the first working representative path
early. Skip this check for an unchanged reviewed pattern. Then perform one final
batch review, building on the early check rather than repeating it.

Run focused tests during development and appropriate broader checks on the final
corrected tree. After findings are fixed, review and verify the affected changes;
repeat a full review only for material design changes or demonstrated wider risk.
Keep unrelated findings separate. Do not repeatedly ask the operator to approve
internal steps inside the agreed batch. Ask for real semantic decisions, scope
changes or external blockers. Existing formal gate/dual-review requirements stay.

Grammar, parser, external dependencies and Python reference semantics remain
reference-only for native continuation work unless separately authorized or a
scoped port explicitly requires a change. Assertions and Missing/typed nulls
remain separate drafts, not prerequisites for completing the existing examples.
No blanket formatting or dependency updates. Follow the repository's bracing and
conditional-compilation boundaries, including disabled branches.

Keep the chosen scheduler architecture. The operator's clarification is that
async is an engineering choice for retained execution and controlled scheduling,
not proof that GARNS fundamentally cannot use memoized recursion. No fresh
scheduler redesign or rewrite is commissioned. Correctness and nonquadratic
sharing must come from precise contexts, shared outcomes and measured work.

## Transfer notes

The operator authorized committing and pushing this checkpoint, updating the root
workspace and retiring G6AU after preservation is verified. The receiving machine
must obtain both repositories through the workspace's supported GWZ route and
verify the lock. This task does not access that unspecified machine.

Local ignored review/population evidence is not a portable source dependency and
does not belong in Git. A local backup is preserved outside the workspace before
lane retirement. The receiving agent can reproduce evidence from committed
tests/tools, or request the appropriate evidence bundle if it needs historical
artifacts. Do not copy private application data or raw snapshots into the repo.
