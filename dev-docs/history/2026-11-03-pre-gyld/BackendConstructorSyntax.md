# Backend constructor store syntax

Status: implemented grammar change, 28 October 2026. No legacy store-selector form.

## Authority and scope

The operator chose a function-shaped constructor with backend-name and version
string arguments and explicitly requested removing the old grammar without a
compatibility branch. Changes cover grammar, the necessary frontend CST consumer,
tests, current examples and their syntax-evidence hashes, generator store-output
lines and documentation. Backend plugins, numeric capability helpers, database
adapters, dependencies and unrelated module_policies.py remain reference-only.
No Git operation is authorized by this syntax-change request.

## Rule

```garns
store main = backend("postgresql", "18.1")
store local = backend("sqlite", "3.50.4")
store documents = backend("mongodb", "8.0") replica_set
```

Exactly two quoted strings are required. The constructor name is the fixed keyword
backend; arbitrary function calls, identifiers, numbers and argument expressions
are not accepted in its place. Existing replica_set/projection_only modifiers remain
after the constructor. A constructor declares configuration; it does not connect
to or create a database.

Both strings are decoded as JSON-style string literals and retained exactly.
Dots, suffixes, Unicode, escaping and backend-specific version labels are data,
not lexer rules or floating-point numbers. The parser imposes no SemVer convention.
The selected backend must eventually validate its registered name and version;
unknown formats may be rejected there without changing this grammar.

Removed forms include a bare backend path, a path with a numeric version, and a
path followed by a quoted version. Tests require their rejection. Historical
design/review documents may quote those old forms as evidence; they do not define
accepted current syntax.

## Frontend boundary

The old CST consumer read a path and discarded a numeric version. It now reads
backend_constructor, preserves the decoded name and version in external_bindings,
and marks version_validated false. The representation-overlay consumer also reads
the decoded constructor name; its old path lookup failed the focused regression
with a missing-node TypeError, demonstrating the necessity of that bounded edit.
These changes avoid a crash or silent version loss.
The supported frontend still records backend selectors as external configuration;
this increment does not wire plugin registration or capability admission into
source analysis. A complete frontend report is not a backend readiness certificate.
No unknown provider or free-form version is silently certified as supported.

EngineVersion remains the existing helper for explicitly numeric profiles in the
separate capability API. It is not used to parse these store strings. Plugin-owned
version interpretation/registry linking remains separate work; no global version
scheme or new backend implementation is introduced here.

## Existing corpus and generators

Six public-corpus schema files contained unversioned store selectors. Their backend
labels and aliases are retained exactly, and the missing version is represented
by the literal string source-unspecified. That is explicit source-evidence debt,
not a real release number, wildcard or validated deployment profile. A future
backend admission pass must refuse until a supported concrete profile is supplied.
No versions were invented, no source-schema contracts changed, and no private
examples were copied. Corresponding artifact SHA-256 entries in coverage.json were
updated for the exact syntax edits. The separate renamer fixture retains its
previous explicit major version as the string "18".

Two inventory generators' store-emission lines were updated without running them
or changing inventory/schema logic. One, select_inventory.py, also emits older
assembly/instance constructs outside this store change; those were not silently
migrated as prerequisites. Evidence is its CapeApplication/CapeWorld output block;
the current grammar has no assembly declaration. Regenerating that whole program
could therefore produce invalid current syntax. Suggested follow-up is a separately
scoped generator modernization with output parsing tests. This pre-existing
limitation does not block the direct store-syntax migration and was not repaired.
The representation unit fixture uses a synthetic external backend/version pair;
it tests representation checking, not backend registration or readiness.

## Verification scope

Regression cases cover multi-dot/alphanumeric/escaped version text, preservation
of decoded strings, two literal arguments, modifier placement and rejection of all
old selector forms. Existing grammar, representation, renamer and selected-frontend
tests plus public corpus syntax/accounting tests check the CST consumer migration.

Recorded results:

- Initial focused run: 38 tests, with one representation-overlay missing-path
  TypeError; the necessary second consumer was then corrected.
- Corrected parser/frontend/representation regression selection: 136 passed in
  31.706 seconds, including the new constructor and existing renamer tests.
- Public corpus syntax/inventory gate: passed in 158.357 seconds, validating all
  201 artifacts and their syntax-evidence hashes across 13 applications.
- Selected-entry analysis smoke: T2, CAPE and TacticalRMM completed without semantic
  diagnostics. Those thin entry targets select no provider store bindings; they
  are graph-regression evidence, not independent backend-version validation.
- A source scan found no old store selectors in current .garns examples or renamer
  fixtures. Historical quotes and explicit negative tests remain intentionally.

No old-syntax fallback, version coercion, dependency change, database operation,
commit or push was introduced. Existing unrelated edits remain untouched.
