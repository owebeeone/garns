# Generated CBOR compatibility finding

Status: bounded compatibility investigation, 2026-11-03. This finding authorizes no upstream/compiler, dependency, schema, or public API change. Examples are synthetic. The supported public resolved-graph transport is versioned JSON; raw generated CBOR interoperability is a separate question.

## Observation and evidence

The current generated Rust and Python readers require a map key even when its declared value is nullable. For example, `FieldDetails.default_expressions` occupies key 2 and `policy_expressions` occupies key 3. Current encoding with no expression sequence links contains both keys with CBOR null; omitting that key fails decoding rather than producing `None`.

Minimal synthetic `FieldDetails` encodings for `declared_type = NodeRef("n-0000000000000001")`:

| Shape | Hex | Current Python reader |
| --- | --- | --- |
| Current nullable field present | `a301a101726e2d3030303030303030303030303030303102f603f6` | Decodes with `default_expressions=None, policy_expressions=None` |
| Reconstructed prior one-field shape | `a101a101726e2d30303030303030303030303030303031` | Raises `DecodeError: MissingKey: {'key': 2}` |

The second buffer is a reconstruction of the preceding one-field record shape. It is **not** a retained buffer produced by an older generated package. No historical generated artifact or raw CBOR fixture was located in the bounded current-fixture/installed-package check, and Git/history was not accessed. Compatibility with a particular deployed old binary artifact therefore remains unverified. The current decoder's rejection of the concrete reconstructed buffer is confirmed.

The Rust source explains the same behavior: `FieldDetails::from_cbor` calls `c.try_get(2)?` before interpreting null, and now also requires key 3. The Python generated codec likewise requires every declared field key. Newly nullable declaration ownership and World metadata fields have the same structural risk. New enum cases and record families also need explicit version handling; nullable-field adaptation alone would not make an old reader understand v2 content.

## Impact and requirement boundary

A consumer directly using generated CBOR APIs must not assume that adding a nullable field provides missing-key backward compatibility. Previously encoded maps with omitted new keys can fail current readers. This is a confirmed limitation of the tested current decoder behavior, with historical deployed-buffer compatibility unverified as stated above.

This does not establish a public graph JSON regression or a new requirement to support old raw CBOR buffers. The JSON v1 adapter explicitly inserts nullable typed fields on read and strips null additions on write; non-null v2-only fields reject downgrade. The existing v1 golden JSON remains byte-identical under the tested reader/writer. No upstream change is a prerequisite for the authorized JSON migration.

If raw CBOR version interoperability becomes an explicit requirement, a separate scoped design should choose a version envelope plus an old-shape adapter that supplies authorized missing nullable keys, or a separately reviewed compiler policy for absent optional fields. It must also define handling of new record categories and enum cases and retain real old-produced binary fixtures. Silently accepting or dropping v2 metadata is unsuitable. Upstream Taut remains reference-only in the current task.

## Current generated roundtrip coverage

Current-code self-consistency is tested separately from historical compatibility:

- `tests/test_resolved_graph_v2_records.py` uses the vendored Python codec for actual byte encode/decode of current FieldDetails (None and Some), ComponentViewRecord, ComponentEdgeRecord, LookupRecord, decimal-literal ValueRecord, and null-literal ValueRecord. It also asserts rejection of the reconstructed preceding FieldDetails shape.
- `native/resolver/tests/resolved_graph_v2_profile.rs` tests Rust generated CBOR-value encode/decode of FieldDetails, ComponentViewRecord, DecimalLiteralDetails and NullLiteralDetails, plus decoding the concrete current FieldDetails byte buffer. Rust byte encoder internals are not exported by the graph's public records module; this test does not claim a public raw-CBOR transport API.
- The same profile suite checks byte-identical v1 JSON and typed v2 JSON projection. These tests do not equate JSON compatibility with raw CBOR compatibility.

Reproduction from the GARNS repository:

```sh
/tmp/garns-graph-bindings-venv/bin/python -m unittest tests.test_resolved_graph_records tests.test_resolved_graph_v2_records
```

From `native/`:

```sh
cargo test -p garns_resolver --test resolved_graph_v2_profile --test resolved_graph_oneof
```

The optional FieldDetails sequence links are unreleased v2 work and may evolve before release. Its exact key and shape above describe the tested snapshot, not a permanent external CBOR promise.
