# Flat resolved-graph Taut contract — draft

Status: **DRAFT**, 2 November 2026. The authored definition is
[resolved_graph.taut.py](../../native/resolver/src/resolved_graph/resolved_graph.taut.py). It covers the flat records in
[the graph text draft](../ResolvedGraphText-DRAFT.md), not a graph resolver or
Python object model. This schema is the structural source of truth; the text
draft defines graph invariants and the proposed readable JSON projection.

The operator has selected Taut as the shared record/codec basis. Rust owns
production graph import and reconstruction; Python also gets schema-derived
flat-record read/write tooling for synthetic fixtures and inspection. That is
separate from Python's read-only Rust graph bindings. Both use the same graph
JSON profile. The proposed default artifact name is `resolved-graph.garns.json`.

The original schema task was documentation-only. The operator subsequently
authorized the first graph/transport implementation; see
[the current slice](../ResolvedGraph-FirstSlice.md). Generated sources now live
with their consuming packages. Taut and parser source remain unchanged.

## Tagged-record validation is mandatory

**The schema now uses native Taut `OneOf` and field-local `Case` rules.**
Generated recursive validation enforces tagged payload selection at record I/O
boundaries. Construction and mutation remain unrestricted; validation is explicit.
The graph importer separately validates references and publication invariants:

| Record | Discriminator | Required payload; every other arm must be null |
| --- | --- | --- |
| `NodeRecord` | `tag` | Field with exactly the same name as the selected enum member |
| `SequenceRecord` | `representation` | `items`, `slice` or `concat`, respectively |
| `DeclarationRecord` | `view` | `world`, `resource`, `type_details`, `field`, `callable` or `concept`; base `declaration` has no payload arm |
| `ExpressionRecord` | `view` | `name_details`, `call`, `concept_application`, `literal` or `validation_input`; `structural` has no payload arm |
| `ValueRecord` | `kind` | `integer_value`, `boolean_value`, `text_value` or `list_value`, respectively |
| `PendingRecord` | `operation` | `application`; `evaluation` for value/expansion; `member`; or `index` |
| `PendingSegment` | `kind` | `items` for known, `expansion` for expansion |

Use nullness, not truthiness: false, zero and empty text are legitimate payloads.
The only zero-arm cases are the explicitly listed base declaration and structural
expression. A mismatched arm, multiple arms or a missing required arm is invalid.
Do not pick the first non-null arm, silently discard other arms or treat malformed
input as a pending result. The generated record validator is shared by import/export and checks these rules.

These checks supplement reference validation: every `NodeRef` must exist and have
the category required by its accessor; source/diagnostic references must resolve;
sequence slices and lengths must agree, with no sequence-representation cycles;
and result states must agree with roots, diagnostics and demanded dependencies.
Ordinary graph cycles through declarations/expressions remain allowed.

## How references and presence work

Taut's `Ref.MessageName` means an embedded **record**, not a pointer to a graph
entity. Only `NodeRef(node_id=...)` represents a graph edge. Consequently graph
depth, shared pack tails and recursive declarations do not recursively nest the
wire records. Small details/origin records are inline payloads, not new graph
identities. No RPC service is declared; this is a data-only schema.

`F(..., optional=True)` is Taut's required-nullable mode: the field remains
present on its wire and may contain null. It is not GARNS optionality, Missing
or typed null. `MISSING_OK` is not used. Inactive tagged arms are absent in JSON and become `None` in typed records.
Native oneof encoding omits absent arms; the flattened graph projection also
changes their layout. Ordinary nullable fields retain their existing behavior.

The schema uses exact decimal strings for arbitrary-precision GARNS integers,
sequence lengths/offsets and list-type depth. Taut `INT` is used only for the
version and source coordinates. Graph validation enforces version 1 and the text
draft's positive-coordinate/safe-JSON-integer range. Strings still need their
canonical decimal and ID-format checks; `STR` alone cannot prove those rules.

`ValueTypeRecord(scalar_kind, list_depth)` describes a scalar or nested lists of
that scalar without recursively embedding a type record. Depth zero means the
scalar itself. A list value's descriptor describes its **element** type, so an
ordinary list of integers has scalar `integer`, depth `"0"`. This retains the
type of empty lists without a recursive native struct or an artificial graph ID.

## Mapping to the proposed graph JSON

Current Taut supplies an IR-driven JSON/CBOR bridge in `taut.wire.jsoncodec` and
the `tautc json` command. Its current README still describes canonical JSON as
deferred; source inspection confirms the bridge exists. We can reuse the
supported codec without changing Taut. Its direct JSON shape is **not** the
flattened shape of the graph text examples: native oneof arms are omitted when absent, while ordinary nullable fields remain
fields and Taut `INT` values become decimal JSON strings. The following explicit
projection is therefore required if that readable graph shape is retained.

| Taut record/field | Graph JSON projection |
| --- | --- |
| `GraphDocument` | Same eight envelope fields; `nodes` is the map keyed by node ID |
| `NodeRef.node_id` | `{"ref": id}` |
| `SourceRecord.source_id` / `DiagnosticRecord.diagnostic_id` | `id` |
| `OriginRecord.source_id` | `source` |
| `NodeRecord` | Emit `tag` plus the selected payload's fields; omit inactive arms |
| `DeclarationRecord` | Common fields plus `details` from the selected arm; base declaration uses `{}` |
| `ExpressionRecord` | Common fields plus `details` from the selected arm; structural view uses `{}` |
| `SequenceRecord` | `length` and `representation:{kind,...selected arm fields}` |
| `ValueRecord` | `kind` plus `value` for scalar arms, or `element_type` and `items` from the list arm |
| `PendingRecord` | `operation`, `symbolic_inputs`, `origin`, plus `details` from the selected arm |
| `PendingSegment` | `kind` plus the selected `items` or `expansion` field |
| `NamePath` | Bare `components` array inside resource `identity_paths` |
| `ValueTypeRecord` | Nested `{kind:"list",element_type:...}` wrappers around `{kind:scalar_kind}` according to `list_depth` |
| Enum member `type_view` / `type_role` / `list_value` | JSON `"type"` / `"type"` / `"list"`, respectively |
| Other enum members | Their member-name strings |
| Version/position `INT` | Exact JSON integer within the text draft's specified bounds |

The `type_view`, `type_role` and `list_value` spellings avoid language keyword
conflicts in generated types. They do not introduce new GARNS categories.
`PendingEvaluationDetails` is shared by pending value and expansion operations;
the `operation` discriminator preserves the distinction.

Candidate diagnostics now have an explicit draft field mapping: `label`,
`rejection_kind`, nullable `substitution_kind`, `reason`, nullable `origin`, nullable
`failure_origin`, and ordered related `notes`. Reconcile the adapter to current
diagnostic producers before implementation; this does not change standalone
`garns.diagnostic.v1`. Likewise, enum `Severity.note` is an explicit graph-draft
case, not a claim that every current producer emits it.

The projection must be reversible for valid supported records, preserve IDs and
nulls, and reject malformed/unknown input before the Taut JSON bridge can coerce
or drop fields. The graph contract requires duplicate-key and unknown-field
rejection; do not assume the convenience bridge already supplies those checks.
No second semantic graph model is introduced. Generated record types are
transport data, not the live Python graph-view bindings.

## Evolution and validation

Every field has an explicit tag and each message a `next_id`. Keep these tags
when revising the draft; reserve retired tags/names rather than reuse them.
Taut IR version, graph format version and semantic identity-key version are
different contracts. Exported `.ir.json` and generated language code are derived
from this authored file, not independently maintained sources.

Validate with Taut's supported loader and validator, export/reload the IR, and
generate API-only Rust/Python types. Check generated Rust compiles, Python types
load, and representative flat records survive the existing codec. Those checks
establish schema feasibility, not production graph or resolver acceptance.
The implemented subset now has source -> scheduler -> graph -> JSON -> imported
graph tests, a fixed source/JSON golden and Python fixture interoperability.
Full graph/AST/other-node-family acceptance remains open.

Development compiler: released `taut-proto==0.11.1`, installed in a virtual
environment from `tools/requirements-resolved-graph-codegen.txt`. The generator
checks that exact package version and no longer requires a sibling checkout.

**Build policy (operator selected):** check in the generated Rust/Python source
and the generated codec runtime pieces needed by those targets. Normal builds
consume those files and do not execute or install Taut. Schema development and
regeneration use the pinned development compiler; provide an explicit regeneration command
and a drift check that compares regenerated output with the checked-in source.
Do not hand-edit generated files or maintain separate language definitions.
The generated files are present in the working tree; no commit is claimed here.

Generated output locations, relative to the GARNS member root:

- `native/resolver/src/resolved_graph/generated/`: Rust transport `api.rs` and
  the codec runtime artifacts required by that generated API.
- `garns/resolved_graph/generated/`: Python transport `api.py` and any required
  generated record-codec support. These are transport records, not graph views.

Both are regenerated from
`native/resolver/src/resolved_graph/resolved_graph.taut.py`. The regeneration
command places only the intended output/runtime files into these packages;
generation is not an ordinary build step. `tools/generate_resolved_graph.py`
adds mechanical Serde derives to the Taut Rust output for the explicit JSON
projection, retaining Taut's CBOR methods. Those attributes are generated, not
hand-maintained per-record definitions. Serde supplies typed JSON handling.
The operator's later hash amendment replaces the resolver's SHA-256 dependency
with `xxhash-rust`/XXH3-64; Taut records remain unchanged because IDs are strings.

Validation on this draft:

- Taut's loader/validator accepts **44 messages and 15 enums**. IR export and
  reload preserve the schema exactly.
- API-only generation succeeds for Rust and Python. The generated Rust types
  compile with Taut's existing runtime; generated Python types import normally.
- The three illustrative complete/pending/failed documents were mapped into the
  flat records in scratch. Existing Python CBOR and JSON codecs round-trip those
  records. Generated Rust decodes the Python-produced CBOR and reproduces the
  same bytes for all three; the two example fields retain their shared type ID.
- No production graph export/import, JSON flattening adapter, hash-ID generator,
  graph/variant validator or Python graph binding is implemented by these checks.

From the GARNS member root, install the development compiler and regenerate or
check drift:

```sh
uv venv .venv
uv pip install --python .venv/bin/python -r tools/requirements-resolved-graph-codegen.txt
.venv/bin/python tools/generate_resolved_graph.py
.venv/bin/python tools/generate_resolved_graph.py --check
```

## Native oneof integration checkpoint

All seven tagged record families now use native Taut rules, including the shared
`evaluation` arm and implicit payload-free declaration/expression choices. Both
generated APIs include descriptors and explicit validators. Checked-in runtime
sources let ordinary builds and Python fixture tools run without Taut installed.
The development compiler supports the colliding enum member through `.case.name`.

Focused evidence: 25 Rust integration tests and seven Python record tests pass.
The fixed source/JSON golden is unchanged. Tests include local versus recursive
checks, invalid-draft rejection at I/O boundaries, false-valued payload presence,
repair, Rust graph identity preservation and isolated Python-written fixtures.
This integrates structural validation; it does not extend the producer beyond
plain records and scalar types or prove complete graph publication.

## Root outcome amendment

`RootOutcome.source_id` is nullable field 7 and projects to root `source`. New
writers populate it; complete legacy JSON may omit it. Failed roots require an
explicit source because no result node exists and the error may originate in an
imported file. Regenerated constructors take the added nullable field explicitly.
Rust publishes complete and failed root outcomes with owned diagnostic records.
This does not add a Taut compiler feature or complete every graph node family.
