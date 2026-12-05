# Values, templates and aliases: Gate 3 settled acceptance checkpoint

Date: 29 October 2026. Status: **accepted at
`0e2bdeb1b82407ecfbbed12c66fd544855777e46` after the Code and State remediation-1
reports returned GO**. Corrected full suite: 517 tests, zero failures, one skip.
See ExpressionValues-Acceptance-Verdict.md for exact accepted scope. Gate 2
remains accepted at `3e870487077614c5e7a7ccb7d1c77ab4e860d612`.

## Authority and scope

The operator authorized implementation of the accepted combined design on main,
one common implementation across templatable node kinds, and three staged gates.
After Gate 2 passed, the operator directed progressing into Gate 3 without extra
intermediate reviews. The controlling design is ExpressionValues-DRAFT.md; its
accepted review is ExpressionValues-Verdict.md. The implementation plan defines
Gate 3 as final family/entry-point inventory, visitor access, regression and
documentation acceptance. This gate has exactly two independent reviewers.

Editable components are the existing frontend value/template/alias integration,
resolved graph visitor API/adapter, synthetic tests and user/development docs.
The supported shape and shared owners remain unchanged: no copied IR, JSON
layer, new selection/evaluation algorithm, dependency, backend, scope or migrator
implementation. Those components remain reference-only. Preserve the unrelated
IdentifierAliases and MigrationHints drafts and the old IR stash.

## Completed acceptance work

The behavioral matrix covers module, world, build, deployment, type, intent,
record, trait, value, recipe (read and mutate), profile and general alias.
For each, primary/full/partial applications assert the selected body and
instrument shared binding/matching/ordering calls through both representations.
A grammar inventory guard detects a new templatable production missing from
that matrix. Existing cases retain deduction, defaults, alias identity, nominal
types, errors, recursion, reference isolation and the seven failure boundaries.

String/list exact matching checks normalized/evaluated identity, list order,
typed empty patterns and dependent formal context. The inspection found an
existing empty-list pattern gap: both pattern adapters bypassed ordinary
formal-aware argument formation. They now use that existing path and shared
binding schedule. Reference-side contextual empty-list patterns replay with
the bound family type. Once a non-deduced value expression has successfully
evaluated and matched, both adapters use its canonical Value identity in shared
first-order ordering. Deduction variables and deferred type/member patterns
retain their existing representation. This closes an observed cross-route
discrepancy: a partial generic empty-list pattern was incorrectly incomparable
with its full literal case on the reference route, while the candidate route
already had its concrete value. Tests also cover computed expressions and
independent aliased list elements so context formation is not a syntax-specific
exception. Full-versus-partial ordering is tested in both declaration orders,
including nested/grouped empty lists. Literal lists do not
silently erase nominal intent element types.

Pattern formation checks formal kinds and uses preceding patterns as type
context; actual caller arguments cannot make an independently malformed fixed
pattern appear valid. Dependent expected types retain a pending expression and
are replayed after deduction. The same evaluator validates independent payload
subtrees before reporting a pending type, so generic context cannot hide an
unsupported operation or independent malformed value. This reuses the accepted
Gate 2 validation pass and scoped permission, not a parallel evaluator.

The graph visitor now exposes immutable constant values, ordered applied
arguments and explicit alias targets through additive default accessors.
Bindings include actual formal declaration objects: formals are stored on
declarations and were previously absent from the adapter's symbol lookup.
World declaration enumeration includes aliases without duplicating resource
identity; ordinary find still follows aliases. Open alias templates have no
resolved target until applied. Authored validation ASTs, name occurrences and
case-preserving structured paths remain intact. Parser-free smoke implementers
remain compatible because new accessors have defaults.

TEMPLATES.md documents the implemented forms, values, failure boundaries,
visitor access and standalone limits. Its GARNS examples are parsed and
semantically checked together by an acceptance test. README and frontend
structure link to that guide. No runtime/body capability is inferred from
template selection.

## Entry-point limits and shared owners

The supported check/analyze routes use the Ref/Symbol resolver. Analyze and
the graph adapter inspect selected worlds; check also admits open generic
definitions with explicit pending obligations. The standalone YIDL candidate
route does not load imports or implement general inheritance, arbitrary bodies
or structural constraints. This gate accepts its binding/selection/identity
integration, not those unsupported body semantics. See TEMPLATES.md and the
updated integration map for actual owners and limitations.

The core owns scheduling, kind admission, matching, ordering and tree
substitution; the evaluator owns values/operations; the context owns candidate
permission, rollback and alias guards. Declaration-specific adapters supply
lookup/type context/publication. Reviews must inspect call sites as well as
outputs, including the new formal-aware pattern paths and visitor surface.

## Validation and review

From the member root, focused tests add `test_template_acceptance` to the
expanded Gate 2 group. Final full gate is
`../.venv/Scripts/python.exe -B tools/run_tests.py` (all default database-free
unit tests, not the separately selected live database/corpus groups).

Commit a source checkpoint on main before reviewing. Use the canonical
review-loop prompt template and a fresh replacement Code/State pair. Code
includes public visitor/documentation Surface review; State attacks typed
list pattern context/ordering, pending values, nominal and instance identity,
alias transparency and speculative effects. Both inherit Gate 2 historical
closure duties and independently check necessity and authorized scope. File
reports verbatim, merge exact-tuple verdicts and full-suite evidence. No extra
pre-gate review or automatic broad refactor is authorized.

Owner pre-checkpoint validation: the expanded focused/reference/acceptance group
passed **204 tests** in **81.656 seconds**. `git diff --check` passed. Final
independent review and complete-suite results are not yet claimed.

## Initial review and bounded correction

The initial tuple `66c3efe244c3539b6de99560815455a62ca5276c` passed 513 default
unit tests (zero failures, one skip), but both final reviewers reported NO-GO
on three new local boundary defects. See the verbatim Acceptance ReviewCode and
ReviewState reports and RemPlan-1.md. The owner has not self-closed them.

The combined correction parses decimal integers in bounded chunks, renders
opaque constant UIDs without decimal conversion limits, and subjects constant
alias patterns to the same formal-aware admission as literals. Pending alias
types retain their existing replay contract. Public canonical keys and value
semantics are unchanged; no new evaluator, selector or identity architecture is
introduced. Original counterexamples and controls are now checked-in tests.
Final acceptance still requires both originating re-verdicts and a corrected
full-suite pass on one settled tuple.

Those requirements are now satisfied at the accepted tuple above. Both
originating reviewers independently closed their exact findings and reported
no new roots. Each passed the 208-test focused gate. The complete default
database-free suite ran 517 tests in 372.715 seconds, exit 0, with zero failures
and one skip. The final verdict accepts this implementation within its explicit
entry-point limits; it does not authorize deferred backend/runtime features.
