# Target naming frontend implementation

Status: candidate for the single implementation acceptance gate, 29 October 2026.

## Authority and boundary

The operator selected `target_scope` on create and `target_name` on resource,
ordinary bound modules carrying public parameters, with frontend binding and
visitor exposure only. They approved proceeding without a separate design review,
focused binding/visitor tests and one final implementation review gate. Work stays
on main. This checkpoint implements that slice of ScopesAndMigrator-DRAFT.md.

Editable components: canonical grammar, both frontend binding routes, resolved
graph API/adapter, tests and documentation. External packages, backend generators,
legacy renamer and migration code are reference-only. Backend composition,
collision checks, unsupported naming policies and migration hints are deferred.

## Contract

- Both clauses are optional and singular, each followed by a module reference or
  application. Library names and prefix/postfix markers are ordinary declarations.
- Creation attachments use creator lexical scope and bindings; resource attachments
  use the resource's enclosing selected bindings. Shared binding/constant/alias/
  specialization services remain the only selection machinery.
- Metadata is not part of logical identity and does not allocate a component.
- The promoted resolver retains direct creation attachments by selected instance,
  and resource attachments by resolved reference identity. The adapter reads these
  records, exposing outer-to-inner creation ownership (not access-path naming).
- TargetAttachment exposes module, owner_path and read-only clause origin.
  Existing static graph implementations keep empty/None defaults.
- Standalone creation records bound module definitions by owning occurrence in
  sealed target_scopes/target_names maps. Existing unsupported resource semantics
  and import-loading limitations remain explicit, not silently certified.
- The example library is illustrative. Frontend accepts arbitrary valid module
  definitions without guessing database meaning.

## Validation and gate

Nine target-naming tests pass: creator binding, independent instances, nested
ownership, defaults, explicit prefix equivalence, postfix, custom modules,
alias/specialization, invalid attachments, module forwarding, imports, shared
providers across worlds, source origins and read-only maps. Existing static
backend tests cover compatibility through default accessors. Full unit regression
and two peer-blind Code/State reviews are required before acceptance. Reports and
exact settled revisions will be filed under TargetNaming-*; no separate gate or
backend implementation is included.
