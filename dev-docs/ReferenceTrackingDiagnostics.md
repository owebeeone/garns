# Selected application reference tracking

## Scope

Implement analysis coverage in GARNS's import-aware frontend and analyzer, with
regression tests and measured reports for the public application corpus. External
packages and the source-derived application schemas are reference-only. Intent
enforcement, schema cleanup, code generation and migrations are deferred.

## Meaning of a reference

Track resolved declarations with their bound template arguments and selected
component instance. Aliases of one selection retain one identity; independent
creations remain distinct. Inventory only the selected worlds, their instantiated
components and inherited bodies. Unselected definitions and specializations are
outside the graph.

Queries, questions and mutations establish executable use. Follow their references
through helpers and views. A foreign key, type annotation or declared dependency
assertion alone does not establish relation access. Record/default callbacks also
establish uses of required host contracts, as do validators attached to referenced
types. A resolved use of a host contract does
not prove that its runtime implementation has been supplied.

## Diagnostics

- `E_REFERENCE_RELATION`: a concrete relation has no query or mutation accessing it.
- `E_REFERENCE_FUNCTION`: a required callable/context/task slot has no executable
  use or callback attachment in the selected graph.
- Context signature methods are checked per slot and method. Using one method or
  a different slot with the same signature cannot satisfy another requirement.
- `W_REFERENCE_TYPE`: a declared record, native or other named data type has no
  resolved incoming type reference. These are warnings, including intentional
  public types; no automatic schema changes follow.

Coverage diagnostics are separate from semantic diagnostics. Preserve semantic
`passed`/`complete` in the frontend report and expose `coverage_complete` separately;
the analyze command fails on either semantic or coverage errors. Do not claim full
coverage when semantic checking failed.

## Grouping

Group findings by code and originating declaration. Each group retains the exact
selected occurrences, bound arguments, source location and consuming main targets.
A used instance must never mask a missing use in another instance. Multiple target
names selecting the same world share one occurrence with both target names.

Each occurrence includes readable template bindings and the callable's concrete
parameter and return types. The successful-use edges carry the same information
and their source location. Methods whose types do not mention a template argument
still retain the owning selected signature instance. Reusing a declaration does
not merge those requirements.

The corpus report is evidence for follow-up review, not a canonical specification
of each upstream application's intended domain model.
