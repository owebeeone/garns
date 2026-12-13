# Resolved graph JSON golden migration

Status: implemented for the existing Rust resolver golden corpus. All ten shared
source fixtures and ten inline source cases use whole resolved-graph JSON goldens:
20 snapshots, 176 requested root outcomes. No Rust acceptance test reads the old
`.expected` files; those remain historical evidence. The custom result renderers
were removed from `template_goldens.rs` and `scheduler_variadics.rs`.

## Scope and acceptance

Editable components: GARNS graph publication/import, transport schema and checked-in
records, native Python graph bindings, focused tests and graph documentation.
Read-only scheduler accessors expose already-retained application bindings and
selected bodies; they never select, bind or evaluate again. Taut implementation,
parser semantics and grammar are unchanged. The earlier operator-authorized ABI3
configuration remains in place; this checkpoint does not release a package.

The common test helper calls production `resolve_program`, requires empty legacy
route audits, compares the complete JSON file, reverses requested-root traversal
and checks identical node IDs/data, then imports and reexports without resolution.
An explicit `GARNS_UPDATE_GRAPH_GOLDENS=1` developer action rewrites snapshots;
ordinary tests never update evidence. Routing, causal, identity and work assertions
remain direct tests. No tests are skipped to hide missing graph publication.

| Snapshot under `native/resolver/tests/data/templates/` | Roots |
| --- | ---: |
| `alias_patterns.resolved.garns.json` | 7 |
| `alias_probes.resolved.garns.json` | 10 |
| `argument_probes.resolved.garns.json` | 28 |
| `defaults.resolved.garns.json` | 3 |
| `expansions.resolved.garns.json` | 5 |
| `family_patterns.resolved.garns.json` | 10 |
| `family_probes.resolved.garns.json` | 6 |
| `index_probes.resolved.garns.json` | 10 |
| `inline_alias_replay_does_not_hide_later_independent_comparison_failures.resolved.garns.json` | 3 |
| `inline_constructed_replay_and_nested_family_forwarding_preserve_causes.resolved.garns.json` | 4 |
| `inline_failed_prefix_formation_precedes_tail_construction.resolved.garns.json` | 3 |
| `inline_forwarding_alias_templates_and_public_formals_keep_identity.resolved.garns.json` | 2 |
| `inline_independent_written_arguments_survive_a_soft_earlier_failure.resolved.garns.json` | 2 |
| `inline_member_support_preserves_missing_member_and_body_failure_boundaries.resolved.garns.json` | 4 |
| `inline_pack_builtins_indices_and_type_defaults_are_scheduler_dependencies.resolved.garns.json` | 6 |
| `inline_written_module_families_auto_apply_but_captured_families_do_not.resolved.garns.json` | 6 |
| `member_values.resolved.garns.json` | 4 |
| `nested_probes.resolved.garns.json` | 59 |
| `peeling.resolved.garns.json` | 2 |
| `recursive_written_constructors.resolved.garns.json` | 2 |

A one-time structural comparison confirmed that the 176 historical target names,
arguments, exact values and error codes remain consistent with these snapshots.

## Published contexts and identity

The Rust arena preserves declaration, scalar value and ordered argument-pack
identity. Closed module applications retain arguments and formal bindings. A
captured family remains distinct from its application, including empty packs.
Formals with equal qualified paths in different specializations retain distinct
identity through their owning definition and header. Repeated completed contexts
share identity. Python exposes immutable Rust declaration views and existing
immutable scalar Value objects; it does not run a second resolver.

Canonical node IDs include instance arguments, bindings and declaration context;
positions and allocation order are excluded. Ordered node/object keys and logical
source records are deterministic. Root and semantic sequence order are preserved.
The existing XXH3-64 collision suffix exception remains unchanged. Checks cover
reversed traversal, separate processes/hash seeds and working directories.

## Failed roots and source recovery

Resolution failures reached in a selected root produce `state: failed`, no result
node, and references to owned diagnostics. Successful sibling roots remain usable.
Document state reflects the aggregate root outcomes. Diagnostic codes, messages,
origins and related notes survive Rust/JSON/Python import. Import rejects dangling
references and inconsistent root, document or diagnostic state.

The Taut `RootOutcome` adds nullable `source_id` at field 7, projected as `source`.
This is necessary because a failed root has no result node, and its diagnostic
may refer to an imported file rather than the requested entry file. New writers
emit the explicit source reference. Complete legacy JSON without it remains
readable using the result declaration's origin; failed roots require it. This
compatibility statement concerns the JSON projection, not older generated CBOR
record APIs. Generated constructors now take the added nullable field explicitly.

Native graph API version 2 exposes nullable root declarations, root/document state,
owned diagnostics, arguments and bindings. Older graph binaries are rejected by
the Python facade. Parser API version 2 is unchanged. Loading/linking, malformed
requests, unsupported coverage and internal failures still raise; they are not
misrepresented as successful or pending roots.

## Verification and limits

53 focused Rust tests pass. The same `cp310-abi3` wheel passes 24 Python tests with
23 subtests under both Python 3.11 and 3.14. Generated-source drift and whitespace
checks pass. The existing import-path checks are included in this focused set.
No broad regression or independent agent review was requested for this checkpoint.

This completes migration of the existing golden comparisons, not complete graph
publication for every language construct. Worlds/resources, expression/requirement
views, pending results, guarded/inherited module publication, parameterized builtin
type views and record extensions remain outside the admitted producer slice.
Unsupported forms fail explicitly. Argument packs currently use item sequences;
preserving native slice/concat representations is further publication work.
Neither the older evaluator nor its caches were retired by this checkpoint.
