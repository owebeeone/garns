# GARNS resolution-time assertions — draft

Date: 1 November 2026. **Design draft: proposed syntax, not implemented coverage.**
This records the operator's requirements and a proposed first implementation.
This documentation task changes no grammar, resolver, dependencies or example
sources and authorizes no implementation by itself.

## Purpose and current position

Libraries should declare input contracts and checks of their own resolved results.
The compiler evaluates them and reports library-defined explanations with concrete
causes. This supports configuration authors and LLMs using the resolver as a
precise reasoning service.

Current `assert` syntax belongs to operation effects. Concepts and `requires`
express conditions, but do not provide mandatory static-assertion declarations.
A library `StaticAssert[value B:Boolean] requires all evaluate(B) {}` can fail
when demanded; its declaration alone runs nothing, and its failure is a template
requirement diagnostic. That is useful feasibility evidence, not this feature.

The [metadata examples](examples/target-metadata/README.md) are motivating cases.
Their current source files remain unchanged until an assertion implementation is
available.

[Missing, typed nulls and defaults](Missing-TypedNulls-Defaults-DRAFT.md) treats
presence and payload nullability separately. Known Missing and typed null are not
pending assertions; contracts must explicitly check the property they require.

## Requirements established in the discussion

- Static assertions are language constructs, usable inside imported libraries and
  module/template definitions, not only opt-in test suites.
- All applicable assertions run on every compilation, including otherwise-unused
  library checks. Repeated imports of one canonical library share the work within
  that compilation. Identical instantiations share checks; different bindings
  retain their own outcomes.
- A failed assertion invalidates its selected module. It must never become a
  specialization filter or a reason to retry another implementation.
- The author supplies arbitrary compile-time text: a label, explanation or message
  formatted from values. No centrally registered user-error catalog is required.
- Assertion failure has a structured identity and outcome independent of printed
  text. Its explanation uses the original condition evaluation and causal record.
- Negative checks can expect an assertion failure from a specific attempted
  resolution, including its author text. They do not scan compiler output.
- All evaluation uses the same Rust scheduler, canonical contexts and result/cause
  machinery. Temporary frames retire normally; assertions create no backend
  configuration components.
- No persistent assertion cache or disable switch is planned initially. Consider
  either only after a measured performance need. Ordinary within-compilation
  sharing remains required.

Detailed rules and spellings below are proposals, not additional operator rulings.

## Proposed syntax

Working spelling: a static declaration with a condition and diagnostic text:

```garns
static_assert evaluate(Example.Data.Schema == "sales"),
    "the example must resolve its schema to sales";

static_assert evaluate(Example.Data.IsMigration),
    "the migration option must be enabled";
```

Reuse condition modes and Boolean combinations. `evaluate(...)` requires a
constant Boolean; `supports(...)` checks validity. A false constant can pass a
validity check, so a truth assertion must choose the correct mode.

An input contract can assert a concept:

```garns
module MigrationContract[module Input] {
    static_assert evaluate(HasSchema[Input]),
        "migration metadata requires a Schema member";
}
```

Presence alone does not prove a nonempty name or a database naming policy. Those
requirements need appropriate concepts. The syntax above is not accepted by the
current parser; exact spelling and whether the message is optional remain open.

## Applicability, timing and completeness

Collect assertions during declaration processing. Complete the relevant import
linking and specialization registration before evaluation. Never select against a
partially registered candidate set.

Proposed applicability:

1. Top-level assertions and assertions in active nongeneric module contexts become
   mandatory library-validation roots, even when those declarations are unused.
2. Template-body assertions apply on instantiation, including a nongeneric
   declaration nested in that body. Only the selected specialization's assertions
   apply. Do not instantiate every possible template to discover checks.
3. Initially, all template-body assertions wait for instantiation, even if an
   expression appears independent of parameters. Earlier checking is a possible
   optimization only if applicability and diagnostics remain equivalent.

After selection and binding, an instance's assertions are dependencies of its
validation. Input assertions may gate dependent members; output invariants may
read computed members. Neither is an eligibility guard.

An uninstantiated generic definition can retain assertion descriptions. A demanded
assertion with genuine unbound inputs is pending, not passed. Preserve its symbolic
inputs, origin and dependent declarations. Generic analysis may return explicitly
incomplete results, but a concrete configuration or library advertised as fully
validated must have no applicable pending assertions.

Intermediate member values may exist internally. Do not publish the owner as
successfully validated before its required assertions pass.

## Outcomes and hard-failure behavior

| Condition evaluation | Outcome |
|---|---|
| Concrete Boolean true | Completed assertion success |
| Concrete Boolean false | Structured static-assertion failure |
| Genuinely unbound generic input | Pending assertion obligation |
| Wrong type or inherently nonconstant expression | Ordinary condition/type error |
| Cycle, resource exhaustion or unsupported operation | Its own resolver failure |
| Failure constructing the author text | Diagnostic-construction error with assertion context |

A false assertion remains hard even when dependent on substituted input.
Ordinary probing must not soften it. An explicit negative expectation can inspect
it as data, as described below; that does not alter its canonical failed outcome.

## Diagnostic record and message construction

The failure record contains:

- A distinct static-assertion failure kind.
- Assertion declaration identity, library/source identity and source span.
- Canonical binding context for the affected instance.
- Evaluated author text, or information about its construction failure.
- The failed condition and references to its existing causal evidence.
- Related facts and diagnostics needed to explain the failure.

Identity is independent of text. An optional author label may be convenient, but
the compiler needs no globally unique user string. Repeated text at different
sites does not merge their records. Current import/demand/instantiation notes are
added on reporting; do not cache the first caller's location as the shared origin.

The message is a compile-time `Text` expression in the assertion's lexical and
binding context. Formatting must reuse ordinary constant/text services. Check the
existing supported formatting route before adding helpers or grammar; this draft
does not claim a particular formatting facility already exists.

Proposed policy: construct the text when the condition is false, enforcing its
required type in the instantiated context. A formatting error retains the failed
condition's context, invents no expected message and cannot count as a successful
negative test. Literal text is sufficient for the first implementation slice;
formatted messages remain an intended capability.

## Negative assertion expectations

Proposed form:

```garns
module PrefixOnly { public alias Prefix = "app_" }

static_assert expect_assertion(
    MigrationContract[PrefixOnly],
    "migration metadata requires a Schema member"
), "prefix-only metadata must fail the schema contract";
```

`expect_assertion` is a special condition form, not an ordinary eager function.
Its operand remains unevaluated until the expectation boundary is installed. It
requests that resolution and its applicable validation through the same scheduler.
The expected text must itself be valid compile-time text; matcher errors cannot
be mistaken for operand failures.

Proposed behavior:

- V1 permits it only within static-assertion conditions, not in specialization
  guards as a general mechanism for softening hard errors.
- It succeeds only on a structured assertion failure in the attempted dependency
  closure with exactly matching author text. No global diagnostic log is searched.
- Operand success, wrong text, ordinary errors, cycles and unsupported operations
  do not satisfy it. Pending does not pass.
- Additional unexpected independent failures make the check fail. Repeated
  propagation and explanatory notes for one canonical failure are not additional
  independent errors.
- A mismatch retains the actual outcome as evidence for the enclosing assertion.
  Keep assertion identity available; an optional qualified-origin matcher may
  later disambiguate repeated messages within one attempted closure.

The failed operand stays failed. A normal caller sharing it still receives that
failure; the expectation merely observes it. Do not mark its module valid, roll
back arbitrary shared results or suppress matching errors globally.

An intentionally failing fixture must be instantiated inside the delayed operand,
as the generic `MigrationContract` is above. Independently applicable library
assertions outside the boundary remain mandatory. Overall validity follows the
required roots and their failure propagation, not a scan for every failed node
retained internally as expected evidence.

Existing metadata duplicate checks currently produce requirement failures. They
must not satisfy a typed assertion expectation merely because their text matches.
Adapting them to first-class assertions is an explicit later implementation step.

## Scheduler integration and cost

An assertion is a producer keyed by declaration and canonical semantic context.
It publishes outcome and causes once. Do not create a new runtime per assertion,
re-run resolution to explain it, or add a parallel test interpreter.

Declaration/member readiness and owner-validation completion must be distinct.
An assertion can read its owner's computed members without waiting on the
validation barrier that is itself waiting for the assertion. This avoids an
artificial self-cycle; genuine dependency cycles retain ordinary diagnostics.

Temporary tasks and waiters retire through the existing lifecycle. Retain shared
results, obligations and diagnostic evidence as needed, without adding assertion
declarations to the backend's metadata fields. No runtime/database effects or
additional host I/O are introduced.

Use existing resource budgets. Count assertion evaluation, proof processing,
message construction, expectation handling, projection and reporting. Exercise
representative configuration sizes and repeated imports/instantiations. A check
of shared data must not multiply resolution or expand a shared proof per caller.
Do not infer negligible cost from source line count alone.

## Proposed implementation sequence

This is a plan for a separately scoped implementation, not a change to the active
resolver work from this documentation task.

1. **Minimal positive slice:** settle declaration spelling; collect origins;
   schedule literal-message assertions for libraries and concrete selected
   bodies; expose typed failures and pending obligations. Update the canonical
   grammar and parser consumers consistently, without adding Python resolver
   semantics.
2. **Negative checks:** add delayed operand demands, exact-text matching of typed
   failures, mismatch evidence and isolation from ordinary consumers.
3. **Rich diagnostics:** expose original causes and current demand context;
   validate the smallest formatting route; check stable reporting under sharing.
4. **Metadata self-checks:** preserve the original examples as controls and add
   asserted variants covering fields, defaults, reordering and duplicate errors.
   Include inheritance only when actual support is available.

Use one implementer and one bounded review. Integrate with the
[single-resolver migration](RustResolver-MigrationBacklog.md); do not introduce a
temporary legacy implementation or another evaluation engine for assertions.

## Acceptance cases

| Case | Required evidence |
|---|---|
| True/false closed library assertion | Success/failure with the typed record and author text |
| Otherwise-unused applicable declaration | Its assertion is still demanded |
| Repeated imports and identical instantiations | One evaluation per assertion/context |
| Different bindings and caller orders | Correct independent outcomes and diagnostic origins |
| Unselected specialization | Its body assertions do not execute |
| Failed selected-body assertion under a probe | Hard failure; no candidate fallback |
| Generic pending, then concrete binding | Pending never counts as passed; concrete checks resolve |
| Wrong type, cycle or exhausted budget | Original error kind, not a fabricated assertion failure |
| Literal/ formatted text and formatter failure | Correct text and causes; no false expected-error success |
| Expected assertion versus success/wrong/unrelated failure | Only the scoped matching typed failure passes |
| Extra failures and repeated propagation | Unexpected independent failures fail; shared evidence is not double-counted |
| One failed producer used normally and by an expectation | Normal use fails; expected use can pass; no contamination |
| Metadata examples | Fields, types, defaults, order and duplicate behavior are checked |
| Route, storage, growth and retirement | One resolver; bounded shared work, including final projection/reporting |

No acceptance ledger state changes through this draft. It implements neither
inheritance, backend migration execution nor the remaining frontend port.

## Surface choices still open

- Final `static_assert` / `expect_assertion` spelling and optional-message policy.
- Optional named assertions or qualified-origin matching for negative checks.
- Initial formatting API and expected-versus-actual diagnostic presentation.

These are refinements for an implementation brief. Mandatory library checks,
freeform author text, structured failure identity and reuse of the single resolver
are already requirements from the conversation.
