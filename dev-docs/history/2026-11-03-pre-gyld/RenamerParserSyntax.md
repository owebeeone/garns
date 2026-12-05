# Renamer parser increment

Subsequent implementation: [RenamerMappingValidation.md](RenamerMappingValidation.md)
adds concrete mapping validation and explicit proposal output. The syntax below is
current; statements about semantic refusal describe the historical parser-only
milestone and are superseded by that implementation record.

Status: syntax, ordinary scoped-import linking and declaration-kind discovery
implemented; semantic mapping validation and lowering integration are not
implemented. 28 October 2026.

## Authority and scope

The operator requested adding renamers to the parser, then required a top-level,
non-template renamer with a literal file import directly inside a fully specified
deployment. No import may be speculatively selected through a template definition
or specialization. Concrete instances of reusable templates may still supply the
application being deployed. The operator authorized proceeding.

Changes cover the canonical grammar, synthetic syntax fixtures/tests, documentation
and bounded import loading/linking/discovery plus a Resolver guard. Inspection showed unknown declaration nodes would
otherwise be traversed without validation and an exported renamer could crash
export linking. The guard is necessary to avoid falsely reporting semantic success;
it does not implement renamer semantics. Existing dependencies, backend adapters,
migrators and unrelated module_policies.py edits remain reference-only. No push.

This milestone supersedes two parts of the unimplemented RenamerModuleDesign.md
sketch: entries now have braces and explicit states, and imports use the existing
top-level deployment node. The proposed unified `target` keyword is not introduced
here. The deployment/conventional target-selection redesign is separate. Later
operator clarifications move the output destination into the renamer, permit an
initial output-only proposer, and require ordinary import selection with no
renamer-specific import syntax.

## File and entry syntax

The initial configuration may be only a proposer:

```garns
export renamer Names {
    proposal "names.proposed.garns"
}
```

The proposal field is an output destination, not another input/import. The output
file need not exist and is never read to initialize this configuration. This form
has no accepted mappings and cannot establish continuity or deployment readiness.
Actual proposal generation is not implemented by this parser increment.

Generated mapping files carry the fuller envelope and entries:

```garns
export renamer Names {
    format "garns.renamer" version 1
    state proposed
    target mainDeployment
    lowerer "garns.postgresql" mapping version 1
    backend postgresql
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode bootstrap
        accepted none
        applied none
        physical none
        model "sha256:4444444444444444444444444444444444444444444444444444444444444444"
        binding "test/crm/postgresql"
    }
    rename mainDeployment.application.data.Companies {
        state resolved
        object "relation:company"
        property "relation.table_name" = "companies"
    }
    rename mainDeployment.application.data.LegacyCompany.name {
        state unresolved
        object "field:legacy-name"
        property "field.column_name" = "company_name"
    }
    rename mainDeployment.application.data.Companies.id {
        state unmapped
        object none
        property "field.column_name" = none
    }
}
```

The repeated digit digest is synthetic syntax-test data, not a computed/verified
model fingerprint. Checksum correspondence is a later semantic obligation.

File state is accepted or proposed. Baseline mode is bootstrap or continuation.
Version fields use integer syntax. Digest fields use quoted `sha256:` plus exactly
64 lowercase hex digits, or none for accepted/applied/physical; model needs a digest.
Header and baseline members have the displayed fixed order in this first grammar.
The entry path has at least two name segments and cannot contain template arguments.
Full concrete path validity still requires later semantic resolution.

Entry states are:

- resolved: literal object anchor and property value are both required.
- unresolved: retain the old full path, anchor and physical value verbatim for
  reconciliation; it need not resolve in the candidate graph to be parsed.
- unmapped: identify a current path/role; anchor and value may be none, or hold
  a proposed literal allocation. This does not establish accepted continuity.

Properties and physical values are literal strings in this slice. No callbacks,
expressions, templates or further imports are allowed inside a renamer container.
Export is optional; the container itself must be top-level. Parsing a file marked
accepted does not establish that its entries are resolved: stage/state consistency,
anchor ownership, path existence, backend property contracts, collision checks and
adoption all remain semantic work. The supported frontend currently refuses every
selected renamer rather than accepting an unchecked file. Selected-target analysis
does not activate a renamer hidden in an unselected package namespace; full-file
checking still checks standalone renamer declarations explicitly.

## Concrete deployment owns the import

```garns
deployment mainDeployment {
    create Application<Text> as application
    world application
    store main = backend("postgresql", "18")
    import "names.accepted.garns" as Mapping select {Names}
}
```

The import is a direct member of a top-level deployment declaration with no formal
template parameters. It is not allowed at file scope, in build/world/module bodies,
in a nested module, or in a generic deployment. Ordinary file-scope imports remain
valid as before. A concrete deployment may have multiple ordinary imports, with
other deployment members before or after them. The deployment-level
propose-renamer clause is removed and rejected; the destination belongs only to
the renamer. Import and output filenames are literal strings, so they cannot depend
on template parameters or runtime expressions. The alias is a simple name with no
arguments. The import path is relative to the deployment source file; the proposal
path is relative to the renamer file that declares it. Future semantic validation
must reject output aliases of the active input (including symlinks), rather than
overwrite the imported configuration or accepted mappings.

The package alias Mapping does not select a renamer. The existing select clause
binds Names directly as a deployment member. Discovery examines those members by
declaration kind, without a use-renamer clause. A package-only import selects none;
two aliases of the same selected symbol count once; distinct selected renamers are
ambiguous and report E_RENAMER_AMBIGUOUS. Only exported symbols can be selected.
Scoped names do not leak into the file scope, and scoped selections cannot use
the file-level re-export modifier. No new import declaration node or syntax exists.

This replaces the pattern of placing the renamer inside ApplicationDeployment<T>.
Bind the reusable application's template arguments within the concrete deployment
instead. Existing generic deployments without renamer imports remain accepted
for compatibility. The legacy runnable analysis fixture remains unchanged; the
new syntax-only worked fixture shows a generic build and concrete deployment.

An inherited selection or a created application's type arguments must eventually
be proven fully bound by semantic analysis. The parser cannot prove that a named
base exists or that a concrete-looking type reference satisfies its parameters.
Until that validator exists, no renamer-bearing deployment is semantically admitted.

## Actual boundary and tests

`python -m garns parse tests/renamer_fixtures --dump-tree` emits the new CST nodes
and source spans. The semantic loader follows ordinary imports, including scoped
deployment imports, but never follows a proposal destination. The linker binds
selected renamer declarations, without validating entry paths, checksums or plugin
contracts. `check`/`analyze` emit E_RENAMER_UNSUPPORTED with source locations instead
of treating an unvalidated map as accepted. Exported renamers participate in normal
export linking. Automatic name proposals, accepted-file adoption,
the backend plugin seam and database renames are not implemented here.

Tests cover all three entry shapes, accepted/proposed and bootstrap metadata,
retention of old unresolved entries, invalid statuses/digests/versions/values,
container placement, concrete deployment imports, literal filenames, ordinary
selection/aliases/scoping, absence of template formals/arguments, legacy generic syntax, CST spans
and explicit semantic refusal. The new fixtures use only synthetic schema data.

Initial syntax-stage validation, before the output-destination and ordinary-import
refinements:

- Parser/frontend regression selection: 125 passed in 27.479 seconds, including
  renamer syntax, existing templates, imports, specialization and relationships.
- Final focused renamer rerun after expanding fixture/placement cases: 12 passed.
  These overlap the regression selection and are not 12 additional distinct tests.
- Public corpus syntax/inventory gate: passed in 151.357 seconds across all 201
  artifacts from 13 applications. This is syntax compatibility, not new lowering
  admission or migration execution.
- CLI parse of the renamer fixture directory: exit 0. CLI analyze of its main
  file: exit 1, complete false, with two positioned E_RENAMER_UNSUPPORTED records.

No dependency or database changes were made in this parser increment. No commit,
push, tag or merge was requested or performed for these parser changes. The
pre-existing module_policies.py edit remains untouched.

Subsequent ordinary-import refinement evidence:

- The regular-import implementation passed the 388-test database-free group in
  144.264 seconds. The current grammar passed the 201-artifact corpus syntax gate
  in 153.576 seconds. These runs preceded a final semantic guard/identity refinement.
- Final targeted checks then passed 79 tests in 13.412 seconds, including three
  added regressions: an unused package's renamer is not activated, a directly
  selected renamer remains unvalidated, and an imported created world preserves
  its concrete arguments and instance identity.
- Proposal destinations are never loaded as dependencies, even when absent.
  Ordinary scoped inputs are loaded, linked and selected using the existing syntax.
- The plain-module root test initially violated the existing world-only deployment
  rule; its fixture was corrected to import/create a world rather than weakening
  that rule. No product behavior was relaxed to obtain a passing test.

All these tests overlap where noted and are not summed as unique coverage. The
existing generic build fixture is unchanged; the new worked fixture binds a generic
application inside a concrete deployment. Full paths identify those selected
instances; template arguments do not appear in entry-path syntax. Matching their
resolved bindings across versions remains future semantic work.
