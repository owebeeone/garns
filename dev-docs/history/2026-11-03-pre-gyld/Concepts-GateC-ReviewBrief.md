# Concepts Gate C and native LALR integration review brief

Status: final acceptance candidate; not a GO verdict. This package completes
concepts after the operator-directed deterministic/native parser migration.

## Original authority and scope amendments

The operator requested concepts through all implementation phases on main, using
parallel implementation where useful, with the accepted design and staged gates.
Concepts Gate B accepted shared all-kind selection and its substitution, identity
and isolation boundaries. Gate C remains the final graph/documentation/regression
gate in `Concepts-ImplementationPlan-DRAFT.md`.

During final corpus verification, a 94 KB file took roughly 35 seconds under
Earley and exceeded the CLI worker deadline. The operator explicitly prioritized
an efficient grammar over AST stability, permitted syntax changes, requested
Lark LALR first, then a separate Rust benchmark, the Python bridge experiment,
and production Rust integration followed by Gate C. The operator selected one
grammar/new AST with Python/Lark fallback when native support is unavailable,
and explicitly rejected keeping the old AST. Original selector words, named
argument equals and query-map spelling were retained after factoring proved
their proposed replacements unnecessary.

The operator subsequently requested removal of the CLI byte cap and its option,
then commit and push. The integration checkpoint was pushed before acceptance;
it was explicitly not presented as Gate C GO. A separate untracked
`ScopedTemplateExtensions-DRAFT.md` belongs to another discussion and is excluded.

Editable scope is this GARNS member: grammar/parser/native runtime and build
component, new CST consumers in both resolvers/shared values/graph/probe/audits,
tests, current usage documentation and audited corpus syntax fixtures. External
projects and database services remain reference-only; no live database or new
backend implementation is required. Native dependencies are scoped to the optional
component, with Python fallback preserved. No claim of cross-platform wheel
availability or release readiness is made from one Windows build.

## Required invariants

- One strict conflict-free LALR grammar generates both engines' semantics and
  tables. Generated native tables must be reproducible and fingerprint checked.
- Both engines return CST v2 directly; no former-AST reconstruction layer.
- Native absence/incompatibility may fall back; native syntax, budget and
  internal errors must never retry through Python or invent success.
- Typed immutable values, specialization, substitution, failure classification,
  canonical identity and speculative effect rollback retain shared owners.
- Concepts remain Boolean eligibility only: local `requires`, primary-only
  `requires all`, explicit `supports` versus `evaluate`, no strength ordering,
  no retry after selected false/non-alias body failure.
- Author syntax, source positions, binding contexts, declaration/callee links
  and read-only graph views survive direct native CST consumption.
- Flat Boolean expressions do not create artificial nesting. Genuine nesting
  above 128 retained nodes reports an explicit shared document budget error;
  isolated malformed/deep cases must not crash the native process. There is no
  byte cap; the normal CLI worker deadline is unchanged.
- Existing SQL goldens and source-accounting policy assertions are preserved.

## Surface and source migration

`README.md`, `native/parser/README.md`, `LALR-CST-Contract.md` and the current
grammar describe the supported surface. Applications use `::<...>` while formal
declarations retain `<...>`. Angle comparisons inside actuals/defaults are
parenthesized; adjacent header-close/assignment tokens are separated as `> =`.
Queue assignments use commas and query chains omit internal semicolons.

`LALR-Corpus-Migration-Audit.md` and its exact hash plan document the 201-file
source migration. Every original manifest hash was verified before conversion;
12,693 marker insertions plus token-gap whitespace reflow preserve exact inverse
bytes. Only 178 schema files and their existing schema artifact hash entries
changed; unrelated evidence-script hashes were not adjusted to manufacture GO.

## Evidence and limits

- Complete unit run: 751 tests passed, one pre-existing Windows symlink privilege
  skip. Subsequent nested-optional type correction has three focused regressions;
  native/public API follow-ups have focused evidence. A final settled unit run
  is required before the lane owner's verdict.
- All 201 actual corpus schemas pass inventory/hash/line-length/syntax admission.
  Complete Python/native documents match across all 201 (nodes, tokens, spans,
  schema, file and source digest), plus 35 additional controls.
- Actual compiler and selected-world analysis methods pass for 12/13 applications,
  with original per-application deadlines. OSF check/analysis pass after byte-cap
  removal; OpenedX passes its existing longer deadline.
- TenantMind's runtime host value passed to a compile-time argument fails on both
  the accepted pre-concepts baseline and this package. TacticalRMM evidence-script
  hash discrepancies also predate this package. See
  `Concepts-CorpusBaselineFindings.md`. These are explicit compatibility debt,
  not suppressed assertions, not a strict full-corpus GO, and not authority to
  relax compile-time semantics or rewrite unrelated evidence.
- Graph 17 and PostgreSQL 15 tests pass, retaining SQL goldens. Native boundary,
  deterministic generator and isolated stack/depth tests pass. Exact test counts
  may grow as final coverage is filed; inspect executable tests rather than
  treating an aggregate count as a substitute for the minimum A1-D7/F map.
- Production warm benchmark on the migrated navigation file (94,929 bytes):
  native usable Python document median 57.65 ms, Rust parsing 25.63 ms, versus
  Python/Lark document median 397.45 ms. These local timings are not cross-machine
  guarantees or an assertion that semantic checking takes milliseconds.

Review both the final concepts obligations and the newly authorized parser
integration. Challenge code, parity, failure/identity boundaries and scope;
do not reopen operator-selected syntax merely because it differs from C++.
Record independent pre-existing corpus debt separately from introduced defects.
