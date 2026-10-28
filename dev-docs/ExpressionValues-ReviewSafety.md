# Safety review — ExpressionValues

## Object, baseline and verdict

- Date: 29 October 2026
- Axis: Safety
- Repository: `D:/projects/limbo/garns-wz/garns`
- Baseline: `97e85142075d03c0df8ce0e3e3f6dfe5a70a8518`
- Object: `dev-docs/ExpressionValues-DRAFT.md`, complete combined value/template/alias draft.
- HEAD matched the baseline at review start and end.
- Verdict: **NO-GO**

This verdict concerns draft contract completeness, not implementation readiness.

## Evidence

Read the committed object and contextual `ScopesAndMigrator-DRAFT.md`, repository instructions, review-loop instructions and resumed review mandate. Inspected reference-only grammar, argument structures, binding, candidate selection and specialization code. No files were modified; no builds or tests were run. The other current-round review was not consulted.

The existing selector provides concrete evidence of a deliberately narrow substitution boundary: `creation_selection.py` enters `probe.substitution()` for captured-kind checks and deferred dependent-member resolution. Its existence does not establish equivalent boundaries for new alias targets, value evaluation or other declaration families.

## Problem, requirement provenance, and scope

The requested outcome is immutable, canonical GARNS expression values and shared template machinery, extended by the resumed operator requirements to universal specialization and aliases for all entity kinds. The draft addresses these requirements without authorizing implementation, installation or backend changes.

String normalization, exact integers, immutable lists, the public API, prohibited characters, the absence of a Unicode version pin and uniform syntax are settled operator choices. Deferred numeric extensions are honestly identified. No unsupported infrastructure prerequisite or unauthorized implementation expansion was found.

## Findings

### P2-1 — Immediate substitution contexts are referenced but never defined

**Location:** `dev-docs/ExpressionValues-DRAFT.md:135–145`, `237–240`, `300–303`, `346–349`.

**Violated invariant:** Candidate rejection must have a consistent, observable boundary across all templatable kinds. The draft expressly requires this boundary to be specified, but delegates it to “shared,” “explicitly specified,” or “agreed” contexts without enumerating them or identifying a controlling definition.

**Counterexample:** Consider a parameterized alias whose target contains a dependent member lookup, such as `alias Project<type T> = T.Item`, used while matching a specialization candidate. Bind `T` to a declaration without `Item`.

An implementation can treat expansion of that alias target as immediate substitution and reject only the candidate. Another can treat the alias target as a selected template body, diagnose a hard error and abort resolution. Both can cite this draft: it permits dependent alias substitution failure in agreed immediate contexts while requiring selected-body failures to remain hard. It does not establish which rule owns this alias expansion. Equivalent uncertainty applies when nested alias substitution evaluates a dependent value expression.

**Impact:** Different declaration adapters can produce different selection outcomes or suppress errors while claiming to use the same mechanism. This defeats the selected uniformity requirement and prevents a deterministic acceptance test.

**Required correction:** Define the immediate-substitution boundary once and apply it to every declaration adapter. Identify the treatment of candidate patterns, parameter constraints/defaults, alias target substitution and nested applications; distinguish these from selected definition bodies and failures caused by instantiating those bodies. State how dependence and nested expansion affect propagation. Existing implementation boundaries may inform this definition but cannot substitute for it.

**Closure test:** Add a compact contract table with expected outcomes, then require fixtures covering:

- A dependent missing member during candidate matching, with a viable alternative.
- The same lookup reached through a parameterized alias.
- Dependent value evaluation through that alias.
- A malformed nondependent definition.
- A failure inside an already-selected body.

Each case must prescribe candidate rejection or hard diagnostic, independent of declaration order and declaration kind.

I pre-commit to GO on a revision that resolves P2-1 as specified.

## Invariant analysis

- **Canonical identity:** Kind separation, equality/hash agreement, nominal identity and selected context are explicitly preserved. Persisted Python hashes are prohibited.
- **Unicode:** Construction rejects the selected characters and surrogates. Concatenation renormalizes, covering a base-character/combining-mark boundary. The selected version policy is accurately stated without claiming cross-version guarantees.
- **Numbers:** Arbitrary-precision integers and Boolean rejection avoid accidental Python coercion. Other numeric kinds remain explicitly unsupported.
- **Lists:** Identity includes resolved element type and ordered recursive element identities. Empty-list inference and immutable storage are specified.
- **Execution:** Explicit AST operations and prohibition of host evaluation establish a suitable execution boundary.
- **Dependent state:** Pending expressions remain distinct from failures. Candidate isolation and hard-error preservation are required, but P2-1 prevents consistent application.
- **Aliases:** Target identity, component status, provenance and recursive-expansion diagnostics are required; aliases do not allocate storage.

## Risks and next action

Resolve P2-1 in the document and obtain a focused Safety re-verdict. Implementation acceptance must subsequently demonstrate the stated value invariants, parser extensions, candidate isolation and cross-kind template integration. No implementation correctness or runtime capability is established by this review.
