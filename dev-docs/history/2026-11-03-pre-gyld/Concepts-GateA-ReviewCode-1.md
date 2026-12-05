# Concepts Gate A — Code-AXIS REVIEW

**Review object:** `bf9ed9e38095b09e8f1bfe5212999525c95f14ae..90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01`; Concepts Gate A, remediation round 1, not accepted. Controlling documents: `dev-docs/Concepts-DRAFT.md` and `dev-docs/Concepts-ImplementationPlan-DRAFT.md`.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` at `6d470128a1a5cdbc5f0355593db3746e90394645`; member `D:/projects/limbo/garns-wz/garns` at `90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01`. Sources read from the working tree after HEAD and cleanliness verification, with committed changes inspected using `git diff`. Start and end tuples matched. Only the two authorized round-1 review prompts were untracked.

**Date:** 29 October 2026

**Axis:** Code, including Surface, architecture, interfaces, call graphs and compatibility. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — all three original Code findings close, but two new P2 findings block. Both new roots are local implementation defects, not architectural roots. I pre-commit to GO on a revision that resolves P2-4 and P2-5 as specified, with passing regression evidence and no material architectural expansion.

---

## Prior-finding closure table

This fresh replacement reviewer inherited the original Code findings and reran each original counterexample.

| Original finding | Verification at reviewed revision | Disposition |
|---|---|---|
| P2-1: non-template module guards ignored | Original local and family false guards now produce `E_TEMPLATE_REQUIREMENT`, respectively “template requirement is false for M” and “family requirement is false for M”. The focused regression tests exercise both representations, true/false outcomes and positioned diagnostics. | Closed |
| P2-2: named callable arguments ignored | Original `Check(wrong=1)` fixture now produces `E_TEMPLATE_REQUIREMENT`; original reordered `Check(y="a",x=1)` fixture has no diagnostics. Focused tests also cover correct names, mixed positional/named arguments, missing names, duplicate bindings and incompatible types. | Closed |
| P2-3: guard presence disables duplicate checks | Original identical guarded full specializations, with only unrelated `M<Integer>` used, now produce `E_DUPLICATE_SPECIALIZATION`. Focused regressions also pass for alpha-renamed partial duplicates, different guards, filtering and use-site ambiguity. | Closed |

## Changed-range analysis

Compared `30bb6efe5777a54b350d6a5b1eba2742317b85ea..90b97098f53a0bb3e0a738e2ee16ab7ebfb80d01`.

The remediation adds `frontend/expression_probe.py`, a shared noncomputing operand-type checker. Both condition adapters delegate primitive expression validity to it. Constant computation and condition composition remain owned by `values/evaluator.py` and its extension mechanism. This is an appropriate shared service within the authorized frontend scope; it does not execute arithmetic or introduce a second Boolean condition evaluator.

The promoted adapter additionally schedules concrete module guards and binds callable argument names before checking types. Duplicate registration now compares position-independent guard syntax, with formal roots normalized by canonical pattern occurrence. The inspected tests preserve member names and argument labels during this normalization.

The changed call graph exposes two local defects: the promoted reference adapter loses the distinction between a type entity and a value of that type, and shared list validation overstates causal dependence when independent elements already conflict. These are P2-4 and P2-5 below. Neither requires replacing the shared checker architecture.

## 0. Evidence base

Read the complete syntax contract cold before implementation and design inspection. Subsequently read:

- Workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop skill.
- `Concepts-DRAFT.md`, `Concepts-ImplementationPlan-DRAFT.md`, `Concepts-GateA-Checkpoint.md`, and `Concepts-IntegrationBaseline.md`.
- The normative immediate-substitution boundary and failure table in `ExpressionValues-DRAFT.md`, beginning at line 251.
- Original `Concepts-GateA-ReviewCode.md` and merged `Concepts-GateA-RemPlan-1.md`. No current peer report was read.
- Complete `conditions.py`, `concepts.py`, `creation_conditions.py`, `expression_probe.py`, and relevant specialization/selection paths.
- Changed ranges in `semantics.py`, `template_core.py`, `templates.py`, `creation_binding.py`, `constant_values.py`, `resolver.py`, parser and values files.
- The new and expanded concept, candidate, validity and expression-probe regressions.

Executed permitted tests from the member root:

| Pattern | Result |
|---|---|
| `test_concept*.py` | 51 passed |
| `test_expression_probe.py` | 9 passed |
| `test_boolean_values.py` | 8 passed |
| `test_value_evaluator.py` | 10 passed |
| `test_specialization.py` | 14 passed |
| `test_creation_sfinae.py` | 19 passed |

Executed in-memory Python probes through the positioned parser/document builder, `Resolver.run`, and standalone `collect_modules`/`create_components`. These reran every original Code counterexample and exercised the new findings, their controls and list-element permutations.

No files were written, Git state mutated or builds run. No complete-suite result is inferred.

## Problem, requirement provenance, and scope

The requested outcome is reusable resolution-time conditions: immutable Boolean values, explicit validity/truth modes, local and family guards, and concept specialization through shared template services. The concrete baseline gap is the absence of named conditions and eligibility filtering.

The original task authority supplied in the canonical prompt authorizes implementation on main, shared algorithms with thin adapters, and the selected language semantics. The draft, plan and checkpoint identify grammar/parser, values, frontend services/adapters, tests and documentation as editable components. External dependencies remain reference-only. No dependency, infrastructure, backend, migration or branch prerequisite was introduced by the reviewed remediation.

The existing supported resolver and standalone routes were feasible: the focused tests and direct probes exercise the requested behavior without external changes. The new shared checker addresses demonstrated validity/computation defects through an authorized frontend service. Localized corrections remain sufficient for the findings below; broader redesign is unnecessary.

Broad all-kind completion, graph exposure, final documentation and the complete acceptance matrix remain Gates B/C obligations. Existing standalone runtime/import limits are separate from this deliverable. Neither finding concerns deferred breadth: both affect implemented expression validity in the shared core or first adapters.

## 1. Findings

### [P2-4] Promoted validity checking treats primitive type entities as primitive values

**Classification:** New local root.

**Location:** `garns/frontend/concepts.py:29–42`, especially primitive classification by `typed.symbol.name`; `garns/frontend/semantics.py:20–25` returns a type reference unchanged from `value()`.

**Violated invariant:** `supports` must type-check its operand. A reference to the entity `Integer`, `Boolean` or `Text` is valid by itself, but is not an integer, Boolean or text value on which value operators can operate.

**Reproduction:**

```garns
module F<type T> requires supports(Integer + 1) {}
export create F<Text> as x
```

The promoted resolver reports no diagnostics and publishes one component. These replacements also report no diagnostics and publish a component:

```garns
supports(not Boolean)
supports(Text + "x")
```

The standalone candidate route rejects the arithmetic and Boolean examples with operand-type diagnostics. Controls `supports(Integer)`, `supports(1 + 1)` and `supports(not false)` succeed through the promoted resolver.

The adapter resolves a type entity, passes it through `value()` unchanged, then maps its name directly to `ValueKind.INTEGER`, `BOOLEAN` or `STRING`. This erases the entity/value distinction before the shared checker validates the operation.

**Impact:** Invalid closed expressions satisfy guards on the supported semantic-validator route. The two first adapters disagree, and a requirement can accept a component using an operation that has no value operand.

**Required correction:** Preserve reference category when describing operand types. Primitive value kinds must describe constants, runtime values and callable results of those types; primitive type entities must retain an entity identity. A bare entity must remain a valid support operand while value operations on it fail.

**Closure/regression test:** Through promoted checking, assert hard positioned `E_CONSTANT_OPERAND_TYPE` diagnostics and no accepted component for `Integer + 1`, `not Boolean`, and `Text + "x"` inside `supports`. Assert successful controls for bare primitive entities and corresponding valid literal/runtime-value operations. Exercise both representations for parity.

### [P2-5] List validity assigns dependent provenance to an independent element-type conflict

**Classification:** New local root.

**Location:** `garns/frontend/expression_probe.py:126–129`, using the union of every element’s causal tokens for a list mismatch; consumed by `garns/frontend/creation_conditions.py:113–122`.

**Violated invariant:** Only errors causally dependent on substituted arguments may reject a candidate. Independent malformed types remain hard diagnostics even when another operand in the same expression is dependent.

**Reproduction through standalone collection/creation:**

```garns
module P {
    public alias enabled = (1);
}

module F<module M> {
    record Fallback { id:Integer }
}

specialize<module M> module F<M>
    requires supports([M.enabled, 1, "x"])
{}

create F<P> as x
```

Observed: no error diagnostics; one specialization rejection with reason “template requirement is false”; fallback objects `x`, `Fallback`, and `id` are published.

Permuting the list to `[1, "x", M.enabled]` has the same result. Removing the substituted element and probing `[1, "x"]` produces the expected hard `DiagnosticCode.RESOLUTION` error, “list elements require matching types”, with no candidate rejection or objects. The valid control `[M.enabled, 1, 2]` succeeds without rejecting the specialization.

The list contains independent integer and text elements that cannot form a homogeneous list for any substitution of `M`. Nevertheless, the checker attaches `M.enabled`’s tokens to the whole mismatch, allowing the standalone adapter to convert it into false support and candidate fallback. The promoted fixture does emit a hard operand-type diagnostic, so the routes also disagree.

**Impact:** A malformed nondependent part of a candidate interface can disappear behind an unrelated dependent list element. This violates the accepted failure boundary and permits successful fallback instead of reporting the source error.

**Required correction:** Validate independent element compatibility before allowing a dependent list mismatch to escape. Preserve causal evidence for the operands that actually establish the mismatch, rather than unioning all list-element tokens indiscriminately. Keep genuinely dependent mismatches eligible for candidate rejection.

**Closure/regression test:** Run the fixture and element-order permutations through both representations. Assert a positioned hard operand-type/resolution diagnostic, no successful fallback and no accepted creation. Include valid homogeneous lists and genuinely dependent mismatches to verify that the correction preserves supported candidate rejection.

## 2. Invariant analysis

The original three Code corrections withstand their original attacks. Concrete module requirements now receive outcomes; callable named arguments map to formals; identical guarded duplicates regain declaration-time diagnostics.

The shared owner split remains coherent: `conditions.py` validates explicit modes and dispatches clauses; `values/evaluator.py` owns computation and Boolean short-circuiting; `expression_probe.py` performs static validity checks. Existing shared binding, matching and `most_specific` ordering remain the selection owners. No concept-specific binder or selector was introduced.

Focused tests pass for Boolean/integer identity separation, mode-labelled conditions, false-value support versus evaluated truth, pending conditions, short-circuiting, selected false concept results, recursive concepts, family/local guards, and differing same-pattern guards. The noncomputing division regressions pass, including instrumentation that prevents operand computation.

The cold surface read found distinct local/family guard nodes, explicit mode meanings, preserved value-predicate roles and an explanation of genuine application/comparison ambiguity. No additional surface-shape finding was established.

The failed attacks above do not establish the complete deferred failure matrix. P2-4 and P2-5 show that the newly introduced type-description and provenance paths still accept invalid behavior despite the passing focused tests.

## 3. Risks and next action

Gates B/C remain incomplete, including broad declaration integration, graph exposure, runtime-call breadth and the final acceptance matrix.

The next action is one bounded remediation patch for P2-4 and P2-5 with the specified regressions, followed by independent verification against a new settled tuple. Both findings are local corrections; this review identifies no new architectural root requiring a lane stop.
