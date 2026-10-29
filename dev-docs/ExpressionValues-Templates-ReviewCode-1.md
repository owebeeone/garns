# ExpressionValues Templates Gate 2 — CODE-AXIS REVIEW, REMEDIATION ROUND 1

**Review object:** Gate 2 integration checkpoint and remediation at `915553536e2982ca800ba294e291d3d62f8abee4`, including `dev-docs/ExpressionValues-Templates-Checkpoint.md`. Implementation checkpoint; final acceptance remains later.

**Baseline:** `D:/projects/limbo/garns-wz/garns` HEAD was `915553536e2982ca800ba294e291d3d62f8abee4` at review start and completion. Reviewed the correction range `fd84aae759bf22d55dee448f5a94e774b1b5a663..915553536e2982ca800ba294e291d3d62f8abee4`, which also equals `HEAD^..HEAD`.

**Date:** 29 October 2026

**Axis:** Code: architecture, shared ownership, interfaces, call graphs, compatibility, alias integration and public surface. Independent, adversarial, read-only. This fresh reviewer replaces the original Code reviewer and inherits its finding. No current peer report was accessed. Filed verbatim by the lane owner.

**Verdict: NO-GO** — original Code P2-1 is closed; two new local P2 findings block. I pre-commit to GO on a revision that resolves P2-2 and P2-3 as specified, subject to regression verification.

---

## 0. Evidence base

Read:

- Complete `ExpressionValues-Templates-PromptCode-1.md`.
- Member `AGENTS.md`, workspace `../AGENTS.md` and `../AGENTS_GWZ.md`.
- `C:/Users/gianni/.codex/skills/review-loop/SKILL.md`.
- Controlling design, implementation plan, integration map, Gate 2 checkpoint and Gate 1 verdict.
- Original Code report and merged remediation plan.
- Public value API, shared template core and substitution-context implementation.
- Reference and candidate binding, specialization, alias expansion, resolution and module-publication call sites.
- Complete `tests/test_generic_declarations.py` and relevant constant-argument fixtures.
- Correction diff across frontend, value evaluation, binding structures and tests.
- Normative immediate-substitution table and seven closure cases.

`dev-docs/CurrentProgramCheckpoint.md` is absent from this member; the supplied exact tuple and Gate 2 checkpoint identify the reviewed object.

Executed the permitted focused command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe test_creation_sfinae test_protocols
```

Result: **163 tests passed**, in 57.704 seconds.

Executed additional no-write, in-memory parser/Resolver/collector/creation probes:

- Independently reran original alias/type mismatch.
- Reran record/type, module/record and module/world mismatches.
- Tested dependent lookup through a successfully resolved member alias.
- Independently reproduced the owner's supplied nested module/profile/recipe alias-adapter counterexamples.

No files were written, no git mutations were performed, and no backend/database operations were run. Unrelated untracked documents were not read or relied upon.

## Problem, requirement provenance, and scope

The operator authorized a common implementation of binding, evaluation, canonical identity, substitution, SFINAE, alias expansion and selection across templatable kinds, on main with staged independent Code/State reviews. Gate 2 claims context and alias integration between the Ref/Symbol route and standalone candidate route.

The relevant concrete problem is that these representations must preserve the same declaration validity, failure boundaries and alias target categories. The remediation introduces causal substitution tokens, formal-aware defaults, owner identity and recursion/rejection evidence within the authorized frontend/value/test/document boundary.

No dependency or infrastructure prerequisite was introduced. External dependencies, migrator, naming scopes and PostgreSQL architecture remain reference-only.

Both new defects concern functionality explicitly claimed at this gate. P2-2 breaks dependent lookup parity within an alias candidate interface. P2-3 rejects supported declaration-first aliases merely because their targets are not types. Neither requires reopening deferred imports, inheritance, general expression bodies or structural constraints. Both have localized remedies within existing adapters.

## 1. Findings

### [P2-2] Successful reference member lookup discards causal substitution evidence

**Classification:** Local root cause: missing provenance propagation in a reference adapter. This is a missed integration edge of the existing causal-classification architecture, not a new architectural root.

**Location:** `garns/frontend/resolver.py:660–661`, in `Resolver.members`; downstream classification at `resolver.py:544`.

**Violated invariant:** A dependent failure in a candidate interface, including through transparent alias substitution, rejects that candidate. Successful intermediate lookup must retain the causal substitution evidence needed to classify a later failure.

**Reproduction:**

```garns
module Source {
    public alias Inner = Text;
}
alias Choose<module T> = T;
specialize<module T> alias Choose<T> = T.Inner.Missing;
module Consumer<module T> {}
export create Consumer<Choose<Source>> as x
```

Parse once and run Resolver and candidate creation.

Observed:

- Resolver reports hard `E_MEMBER`: `Text has no resolvable member Missing`.
- Candidate creation reports no diagnostics and successfully falls back to the primary alias.

The captured `T` carries the candidate token. `Resolver.members` resolves `T.Inner` by constructing a new `Ref` with environment, instance and source provenance, but omits `substituted`. The transparent `Inner = Text` alias has no substituted arguments or environment from which to reconstruct that lost token. The final `.Missing` therefore reaches `Resolver.error` with an empty causal token set and becomes hard.

The candidate adapter explicitly combines the prefix's causal evidence into the result of qualified lookup, so it rejects this specialization as required.

**Impact:** The supported entry points disagree on valid source. Chained dependent member lookup through a transparent alias cannot use candidate fallback on the normal check/analyze route.

**Required correction:** Preserve causal evidence from the successfully resolved owner and member when constructing the member reference. Audit equivalent successful-reference rebuilding paths within this change for the same omission. Preserve hard selected non-alias body barriers.

**Closure/regression test:** Add this exact program as a cross-route success test and require recorded candidate rejection. Add direct/chained alias variants and declaration-order permutations. Retain negative tests proving a literal nondependent prefix and a selected non-alias body failure remain hard.

### [P2-3] Candidate publication treats an all-entity alias target as a schema type

**Classification:** Local root cause: declaration-category conflation in the candidate publication adapter. No new architectural root is established.

**Location:** `garns/frontend/module_creation.py:354–366`, particularly the unconditional `is_type_argument` check at lines 363–365.

**Violated invariant:** Declaration-first aliases preserve their target's entity kind. An alias to a module or other admitted non-type declaration is valid and must not be subjected to a schema field/type-alias restriction.

**Reproduction:**

```garns
module M {
    public module F<type T> {}
    public alias Chosen = F<Text>;
}
export create M as x
```

Observed:

- Resolver reports no diagnostics.
- Candidate creation reports error: `a schema field/type alias requires a type`.

The same independent probe reproduced the failure with:

```garns
public profile F<type T> {}
```

and:

```garns
public recipe read F<type T> {}
```

as the target declaration.

The candidate binder can resolve these alias targets. During publication of `Chosen`, however, `declared_type_syntax` causes the target to enter a block that requires every resolved result to be a type. A declaration-first general alias is consequently rejected as though it were a field or type alias.

**Impact:** Valid nested aliases to applied module/profile/recipe definitions fail whenever their enclosing module is created. This blocks the all-entity alias integration claimed by Gate 2; it is not merely a missing final inventory test.

**Required correction:** Distinguish general alias target resolution from field/type-alias validation in publication. Preserve the resolved target's kind and identity without allocating an additional component or weakening actual schema-field/type-alias checks.

**Closure/regression test:** Add the exact nested module example and corresponding profile/recipe examples to cross-route success tests. Verify aliases retain target bindings and identity, and that aliases to module definitions do not allocate components. Retain rejection tests for an actual field/type alias supplied with a non-type target.

## Prior-finding closure table

| Original finding | Status | Independently verified evidence |
| --- | --- | --- |
| Code P2-1: candidate selection admits specialization of the wrong declaration kind | **Closed** | `creation_selection.py:55–57` compares specialization body and family `symbol_kind` before candidate probing/admission. Exact alias/type reproduction now yields hard errors in both routes. Record/type, module/record and module/world probes likewise yield hard errors. Matching-kind regressions and the 163-test focused gate pass. |

This fresh replacement reviewer performed the originating counterexample rerun; closure does not rely on the implementer's narrative or original reviewer's pre-commitment.

## 2. Invariant analysis

### Changed-range analysis

The correction changes shared failure interfaces and their consumers:

- `EvaluationError` carries causal dependence.
- Ref and TemplateArgument bindings carry transient substitution-token sets outside canonical identity.
- The evaluator annotates the failing subtree using resolved-reference evidence.
- `SubstitutionContext` associates permission frames with candidate tokens.
- Reference and candidate adapters pass failure evidence into the shared rejection decision.
- Formal-aware argument formation is reused for needed candidate defaults.
- Candidate member keys retain selected-owner identity.
- Alias selection gains a pre-selection recursion guard.
- The reference report retains candidate rejection evidence.

These are coherent extensions of existing owners. Both entry points still use `template_core` for binding scheduling, kind admission, matching and ordering, and `values.evaluator` for constant evaluation. No second evaluator or replacement selection algorithm was introduced.

P2-2 demonstrates that the new causal interface is not yet propagated through every necessary reference call site. P2-3 concerns the existing publication consumer newly exposed by all-entity declaration-first aliases.

### Immediate-substitution boundaries

The focused suite passed the seven closure-case categories and expanded remediation cases:

- Direct and alias-mediated missing members.
- Direct and alias-mediated substituted operand failures.
- Needed dependent defaults and unused deduced defaults.
- Hard nondependent malformed alias targets.
- Nested no-body rejection and hard ambiguity.
- Hard selected non-alias body failures, including a constraint route.
- Explicit caller errors and direct/indirect/growing alias cycles.

Tests also passed for literal-only inner failures remaining hard, nested candidate dependence not escaping its token, typed empty defaults and rejection-reason retention.

These results establish useful bounded evidence, but P2-2 supplies a distinct successful-intermediate-lookup path absent from that matrix.

### Identity and speculative effects

Inspected changes retain substitution evidence outside canonical identities. Selected owner identity is included in candidate bound-member keys, and qualified lookup restores the owner frame. Focused tests passed for repeated members, transparent aliases and distinct allocations.

Reference speculative effects include candidate-rejection trace rollback; candidate references remain probe-buffered. Alias selection and expansion use the shared guard. This review found no additional confirmed Code defect in those corrections.

### Public surface

The public immutable value constructors and canonical identity contract remain intact. The new optional `EvaluationError.dependent` field supports frontend classification without changing value identity. No lifecycle command, option-default or unrelated interface-shape finding was established.

## 3. Risks and next action

The full declaration/entry-point inventory, visitor exposure, broad regression groups and user documentation remain Gate 3 obligations. Deferred candidate import, inheritance, general expression-body and structural-constraint limitations were not treated as findings.

Original Code P2-1 is closed. New P2-2 and P2-3 are **local roots**; this review identifies **zero new architectural roots**. The existing architectural-root count is unchanged, and this remains remediation round 1.

The next action is one merged, bounded correction for the open findings, followed by verification on an exact revised tuple. Gate 2 cannot be accepted at this revision.

HEAD remained `915553536e2982ca800ba294e291d3d62f8abee4` at review completion.
