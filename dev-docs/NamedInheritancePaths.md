# Named inheritance paths

Implementation brief, 28 October 2026. The operator authorized ordinary inheritance
aliases and mandatory stable names for inherited storage branches after the
inheritance stress tests exposed ambiguous paths. Aliases participate in normal
name resolution as well as renamer addressing; the earlier renamer-only label
proposal is superseded.

Scope: GARNS grammar, semantic resolver/composition, naming inventory, necessary
synthetic regression fixtures and documentation. Backend adapters, migration
execution and external dependencies are reference-only. No commit or push is
implied by this implementation instruction.

An inheritance edge may use `Base<Arguments> as name`. The name refers to the bound
base contribution within the existing owner; it never allocates a fresh component.
At concrete instantiation, every ordinary inherited base that contributes owned
storage, directly or transitively, must have an alias. Type-only inheritance may
remain unnamed. Alias collisions with local declarations or other base aliases are
errors. Unqualified inherited lookup remains available where unambiguous.

Renamer enumeration follows named base edges and explicit child creations rather
than flattened inherited member names. It never traverses type formals as components.
Aliases of the same bound origin deduplicate; separately bound bases and separate
explicit creations stay distinct. Shared inheritance already refers to a named existing component; it keeps its
existing alias/reference-path syntax and does not allocate another branch. Physical names remain mapping values.
Definition-only moves can preserve creation-derived paths; ownership moves, alias
renames and schema changes still need continuity/migration validation.

## Validation checkpoint

The 16 focused inheritance regressions passed in 3.555 seconds. They cover ordinary
qualified access, direct/transitive storage-name requirements without a renamer,
specialization, alias collisions, same-bound diamond deduplication, different
bindings, separate parent creations, private storage visibility, recursive creation
detection, shared providers, and definition moves/renames preserving accepted paths.
The public syntax/inventory gate passed across all 201 artifacts. The final broad
database-free run and all thirteen default-entry analysis checks were still running
when the operator requested committing and pushing this checkpoint.

The initial broader run found three old fixtures that required inheritance names;
those fixtures were migrated rather than weakening the rule. Two public schemas
also gained inheritance aliases and their exact artifact digests were refreshed.
No database adapter, migration executor or dependency changes were made.

Final follow-up evidence: the broad database-free run passed 436 tests in 162.609
seconds; all 16 focused inheritance regressions passed, including the subsequently
added namespace-move case. The public syntax/inventory gate and thirteen default
application entry analyses both passed (two corpus tests, 514.181 seconds).

A follow-up constant-time guard avoids walking a reference identity when the
inherited-view registry is empty. This preserves the prior ordinary-definition
fast path; an instrumented regression verifies that no identity traversal occurs.
The resulting 91-test composition, inheritance, relationship and reference selection
passed in 15.193 seconds, including all 17 inheritance regressions. These selections
overlap and are not additive unique-test counts. Database integration was not rerun
because adapters and physical migration code are unchanged.
