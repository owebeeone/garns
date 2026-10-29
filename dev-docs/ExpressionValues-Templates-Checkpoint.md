# Shared templates and aliases: Gate 2 checkpoint

Date: 29 October 2026. Implementation checkpoint, not final acceptance.

Current disposition: **Gate 2 accepted at
`3e870487077614c5e7a7ccb7d1c77ab4e860d612` after ReviewCode-4.md and
ReviewState-4.md reported GO** (full common filename prefix). The explicit
fourth local-only authorization is recorded in RemPlan-4.md. State P2-8 is
independently closed, all prior closures remain verified, and the complete
database-free suite passed: 503 tests, zero failures, one skip. This accepts
Gate 2 only; final implementation acceptance remains Gate 3.

The operator authorized implementing the accepted combined expression-values,
template and alias design on main, with common services and staged dual review.
Gate 1 is accepted; see ExpressionValues-Core-Verdict.md. This checkpoint covers
the next integration stage. The design remains ExpressionValues-DRAFT.md and the
implementation/review obligations remain ExpressionValues-ImplementationPlan-DRAFT.md.

## Delivered in this stage

- Primary and full/partial declaration grammar for the inventoried kinds, plus
  declaration-first parameterized aliases and retained target-first aliases.
- Both frontend representations connect declaration adapters to the shared
  binding, matching and ordering services. Candidate Member declarations can
  use the existing bound-definition handle without allocating components.
- Shared substitution permission and selected-body barriers in
  `substitution_context.py`, used by both representations. Reference probes
  discard speculative trace additions and suspend graph-observer callbacks;
  candidate probes retain their transient reference buffers.
- Transparent alias expansion, canonical pending expression replay, needed
  candidate defaults, and a shared alias expansion cycle/depth guard.
- Callable/module/value/type/component alias examples; component aliases share
  an existing allocation. Bound member identities retain lexical captures.
- `test_generic_declarations` covers direct/alias missing-member and operand
  failures, needed/unused defaults, nested no-body/ambiguity, selected non-alias
  body failure, recursion, explicit caller errors and ordinary specializations.

## Ownership and boundaries to review

`template_core.py` owns scheduling (including deduced/defaulted formals), kind
admission, recursive pattern matching, specificity and immutable-tree
substitution. Adapters provide representation lookup, provenance and type checks.
`values/evaluator.py` remains the only constant expression evaluator.
`substitution_context.py` owns whether a typed failure may reject a candidate and
the alias recursion guard. Source ASTs and case-sensitive names remain intact.

The normal `check`/`analyze` route is the Ref/Symbol resolver. Standalone candidate
creation uses the YIDL collector and binder. The reviewer must inspect actual
call sites and cross-route tests, not infer consolidation from equivalent output.

## Still required before final acceptance

This checkpoint does not claim the final all-kind/entry-point inventory is
complete. Gate 3 still requires a full family matrix, regression groups,
user-facing documentation and visitor exposure checks. The standalone candidate
route retains its pre-existing unsupported import, inheritance, general
expression-body and structural constraint semantics; this stage must not silently
claim those capabilities. Review whether any such limitation blocks the shared
context/alias integration claimed here rather than treating the existence of a
grammar production as implementation evidence.

Naming scopes, backend/migrator redesign, SQL behavior and dependency changes are
outside this implementation. The PostgreSQL probe is a regression consumer only.
No branch, PR, push or restoration of the old IR stash is part of this checkpoint.

## Validation

The focused review command is run from the member repository:

```powershell
$env:PYTHONPATH='tests'
..\.venv\Scripts\python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe
```

The review package records the exact committed revision separately. Reviewers may
also run small read-only in-memory source probes against these public frontend
entry points to attack the accepted failure-boundary cases and identity invariants.

Owner run before checkpoint: **114 tests passed**; `git diff --check` passed.

Fourth-round acceptance evidence: the expanded **194-test** focused/reference
group passed independently for the owner and both reviewers. The full default
unit command `../.venv/Scripts/python.exe -B tools/run_tests.py` ran **503 tests**
in 358.580 seconds, exit 0, with one skip and no failures. See the merged verdict
and verbatim fourth-round reports for original-counterexample closure and scope.
