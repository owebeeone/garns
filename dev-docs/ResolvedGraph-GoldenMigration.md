# Resolved graph JSON golden migration

Status: partial implementation. The scalar-golden/ABI3 checkpoint is committed locally; remaining migration is open.

Scope: replace custom resolver-result renderers with snapshots from the normal
strict-scheduler graph publication API, then round-trip through Rust import and
Python native views. Edit GARNS publication, transport, bindings and focused tests.
Taut implementation, parser semantics and grammar remain reference-only. The
operator separately authorized the native stable-ABI build configuration change.

## Converted shared fixture groups

| Fixture | Roots | Snapshot |
| --- | ---: | --- |
| peeling | 2 | peeling.resolved.garns.json |
| alias_patterns | 7 | alias_patterns.resolved.garns.json |
| argument_probes | 28 | argument_probes.resolved.garns.json |
| family_probes | 6 | family_probes.resolved.garns.json |
| nested_probes | 59 | nested_probes.resolved.garns.json |

Snapshots live beside the original source fixtures under
`native/resolver/tests/data/templates/`. The 102 scalar target types were compared
with the former text expectations during migration. Those files remain as
historical references; the converted test calls no longer read them. The legacy
aggregate no longer repeats these four converted scalar groups; peeling has a
dedicated graph acceptance test there. Scheduler tests retain explicit routing
and work-counter assertions where those are their purpose.

`tests/support/graph_golden.rs` calls production `resolve_program`, compares the
whole canonical JSON file, verifies reversed request traversal preserves all node
IDs/table ordering, and imports without invoking resolution. Snapshot rewriting
requires the explicit developer environment switch `GARNS_UPDATE_GRAPH_GOLDENS=1`;
ordinary tests never rewrite expected output. Expected strings are not wrapped
in JSON and no second test-only serializer is used.

Production publication now supports non-generic alias roots resolving to scalar
builtin type declarations. Alias identities remain distinct while common targets
share identity; both Rust and Python expose those links on live/imported graphs.
Malformed alias targets and non-published results still fail explicitly. This is
not proof that all internal template contexts or the whole program are published.

## Remaining migration

- defaults and expansions: publish instantiated modules, ordered arguments,
  bindings, and captured families without collapsing distinct semantic roles.
- alias_probes and index_probes: publish exact constant/value targets.
- family_patterns: also publish per-root failures and diagnostics within a graph
  containing successful roots.
- Inline scheduler goldens: convert the remaining custom text comparisons after
  these same production paths work. Keep direct causal/routing/work assertions.

Existing comparisons remain active until their graph equivalents exist; no test
is skipped or replaced by an expectation that publication is unsupported.

## Stable serialization

The text contract now explicitly requires lexical node-ID/object-key ordering,
logical source-path ordering, requested root ordering, authored semantic sequence
ordering, two-space indentation, LF endings and a trailing newline. Source names
come from logical inputs and never from the test working directory. Tests cover
fresh builds, reversed input traversal and separate Python processes/hash seeds.
The finite-hash collision exception remains unchanged.

## Native ABI checkpoint

PyO3's `abi3-py310` preserves the extension's declared Python 3.10 minimum while
allowing one standard-CPython wheel across minor versions on the same platform.
GARNS itself requires Python 3.11. Test one built wheel under Python 3.11 and 3.14;
there is no release or cross-platform/free-threaded compatibility claim here.
The earlier test crash came from loading a CPython-3.11-specific development build
under newer interpreters through an untagged filename. Normal wheel tags and the
stable ABI replace that unsafe test setup; no Taut defect was involved.

## Verified checkpoint

48 focused Rust tests pass (graph publication, native oneof, scheduler and
template golden suites), with no failures or ignores. The exact same built
`cp310-abi3` wheel passes 17 Python tests plus 12 subtests under each of Python
3.11 and 3.14. Generated Taut drift and whitespace checks pass. Changes remain
uncommitted; no release was attempted.
