# First production Rust graph slice

Date: 2 November 2026. Status: first graph and transport slice implemented and
regression-green; independent review waived by the operator for this checkpoint.
The operator authorized committing
and pushing this implementation checkpoint; see the continuation log.

The operator authorized one parsed GARNS record, resolved through the existing
strict scheduler, published behind an owned read-only Rust graph API. Its first
acceptance case has two distinct fields sharing one Integer type node. This is
the real graph for the later Taut serializer/deserializer step, not a test-only
graph producer or another evaluator.

Editable components: the native resolver's new `resolved_graph` module, module
registration, focused tests/synthetic sources and these handoff notes. Existing
declaration metadata and scheduler services are reused. Taut, parser, grammar,
external dependencies, serialization and Python binding implementation remain
reference-only. No commit or push is requested.

The operator subsequently authorized generated transport integration and a JSON
round trip including Python-written fixtures. That extends the boundary to the
colocated Taut schema/generation script, checked-in Rust/Python transport outputs,
the graph JSON projection/importer, Python record I/O and focused tests. Rust
adds direct references to existing locked Serde and SHA-256 packages: generated
Serde derives provide strict typed JSON decoding, including duplicate-key
validation through Serde's visitor API; SHA-256 supplies the selected portable
ID algorithm without a handwritten hash implementation. Taut and parser sources
remain read-only; ordinary builds do not execute Taut. The Python semantic graph
adapter and live PyO3 graph-view integration are outside this slice.

This first slice supports selected plain record declarations and their scalar
builtin-typed fields. Unsupported graph features must return explicit capability
errors rather than fabricate absent links or use legacy resolution. Expansion to
worlds/resources, generic bindings, expressions, pending dependencies and the
full graph contract is subsequent work. Local graph identities are not the
portable hash IDs planned for text output.

The implemented transport subset is complete library roots containing plain
records, distinct fields, scalar builtin declarations and item sequences. JSON
uses schema-generated Taut types with a mechanical Serde projection in Rust,
and generated dataclasses plus the same graph-JSON profile in Python. The wider
44-message schema is not a claim that all graph features are supported. Pending/
failed artifacts, expressions, world/resource views, aliases, generic bindings,
slice/concat sequence views and cyclic semantic graphs remain explicit capability
gaps, not silently omitted data. This slice does not close graph/ARCH acceptance.

Import allocates all declaration identities, validates/links their references,
then publishes the same read-only graph view. It invokes no resolver or parser.
Canonical imported JSON is retained as a nonsemantic encoding cache to preserve
external IDs on re-export; `retained_transport_bytes` counts that storage. Runtime
graph identities remain graph-local; text now uses XXH3-64 semantic keys with
the operator-approved collision suffix rule. For this nongeneric slice keys are
profile-2 versioned tuples of kind, logical source and authored declaration path; sequences
hash their ordered IDs once. Extending those keys to shared generic packs must
preserve the no-repeated-tail-work requirement.

Source layout:

- `native/resolver/src/resolved_graph/`: consumer API, graph construction,
  transport projection, validation/import, and the authored Taut schema.
- `native/resolver/src/resolved_graph/generated/`: checked-in Taut-derived Rust
  transport types and codec runtime.
- `garns/resolved_graph/generated/`: checked-in Taut-derived Python records.
- `garns/resolved_graph/records.py`: record read/write and standalone fixture
  round-trip CLI; not a Python resolver or graph reconstruction layer.
- `tools/generate_resolved_graph.py`: explicit regeneration and `--check` drift
  check, using the developer-only pinned requirements alongside it.

Normal Rust builds use committed/generated source with no Taut process or build
script. The standalone Python record CLI uses the standard library and generated
records only. Package imports use the project's existing Python requirements;
the observed missing-Lark environment was checked using the supported pinned
Lark dependency, without changing parser/package initialization.

## Evidence and remaining work

- Full native resolver regression: **472 passed, 0 failed, 1 existing timing
  ignore**. This includes 11 graph integration tests and the forced-collision
  identity-unit check. Existing variadic fixtures and bounds are unchanged.
- Python record binding tests: **4 passed**. They check the actual source golden,
  file read/write, strict keys, tagged arms, primitive types and Unicode.
- The fixed `shared_type.garns` / `shared_type.resolved.garns.json` golden uses
  the strict scheduler and published graph. Normal tests compare it; they do not
  regenerate it. Rust -> Python-record read/write -> Rust import preserves it,
  and a separately Python-authored generated-record fixture also imports in Rust.
- The 64 -> 256 field check stays within 4.5x for publication visits/nodes,
  scheduler transition count, JSON bytes and retained transport bytes. This is
  bounded shape evidence, not a global proof of every hashing/linking cost.
- Generated-source drift, authored Rust formatting and whitespace checks pass.
  No conditional declarations were added. Existing lib.rs CRLF is preserved.

Reproduce the real source-to-JSON example from the native workspace (logical path
mapping is explicit):

```sh
cargo run -p garns_resolver --example resolved_graph -- \
  resolver/tests/data/resolved_graph/shared_type.garns main.garns Data User
```

Python records support `loads_records`/`dumps_records` and file-based
`read_records`/`write_records`. The same module is a standard-library-only
stdin/stdout fixture round-trip CLI. Neither route imports Taut or runs a Python
resolver. Rust `read_records`/`write_records` handle typed transport documents;
`ResolvedGraph::from_json` additionally validates/links before graph publication.

The operator subsequently waived independent review of this checkpoint. This
records a waiver, not a completed independent review or formal graph acceptance.
The standing review policy for later batches is unchanged. Live PyO3
graph views, expressions and other full-contract node families are separate
bounded extensions, not implemented or accepted here. The broader normal-entry
switchover/old-evaluator retirement remains open.

External documentation finding (nonblocking): Taut's README says canonical JSON
is deferred, but its current `wire/jsoncodec.py` and CLI implement it, verified
with the draft records. This can mislead consumer planning; update the upstream
README in a separately authorized Taut task. Taut source was not changed here.

## Short identity hash amendment

The operator subsequently selected noncryptographic XXH3-64: 64 bits, rendered
as 16 hex characters. The graph writer replaces SHA-256 and moves to identity-key
profile 2; full-key comparison and collision suffixes are unchanged. The reader
can preserve older IDs as opaque references with no legacy hashing code. The
fixed source/JSON golden is intentionally refreshed for this authorized change.
`xxhash-rust` with only its `xxh3` feature supplies the implementation; dependency
source is not edited. Parser/grammar security fingerprints remain unchanged.

Acceptance: source -> parser/declaration core -> strict scheduler -> owned graph;
inspect fields and shared type identity through the public API. Verify retained
lifetimes after parser/session destruction, distinct declarations, authored
origins, no old-route audit transitions and explicit unsupported/error behavior.
Graph observation must not run semantic work or expose mutation of published
nodes. Focused growth checks include graph construction/retained nodes.
