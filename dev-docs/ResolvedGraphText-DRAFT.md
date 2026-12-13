# Resolved graph text output — draft specification

Status: **DRAFT overall contract; JSON v1 selected, full coverage not accepted.**
Date: 2 November 2026. A bounded implementation now emits the
plain-record subset; see [implementation scope](ResolvedGraph-FirstSlice.md).
This is not implementation or acceptance of the full draft.

## 1. Authority and boundary

The operator requested a formal text-output specification and a graph-first
acceptance boundary. D-31 requires one scheduler-driven Rust resolver. D-32
preserves the public [graph API](../garns/resolved_graph/api.py) and includes
explicit generic dependencies. This proposal adds a versioned observation of
that graph/result API. It does not introduce another resolver, Python graph copy,
mandatory JSON round trip for live consumers, backend IR or database naming
policy. The operator subsequently requested a serializer/deserializer delivery
step for this format; section 13 records that step.

Deliverables for this documentation task: this draft, illustrative JSON artifacts,
and links from the existing graph note and migration backlog. Resolver, parser,
grammar, Python implementation, dependencies and existing goldens are read-only.
The proposed API additions in section 12 require reconciliation before coding;
writing this specification does not claim they already exist.

**Current implementation:** plain record library roots, scalar builtin field
types and item sequences round-trip through the new Rust graph API/JSON reader,
with Python generated-record tooling, a source/JSON golden and frozen native
Python graph views for both live and imported graphs. Expressions,
worlds/resources, pending/failed graphs, generic bindings, slice/concat views and
semantic cycles remain future increments. Original
documentation-only scope statements below describe the drafting task, not a
claim that the later authorized implementation does not exist.

The older Python adapter is not a sealed Rust graph: its
`alias_target` can dereference through the Python resolver, and
`Concept.constant_value` can evaluate a concept. The proposed writer cannot use
those lazy getters as a semantic fallback. The Rust publication boundary must
supply the required results under the agreed root-demand policy.

MUST, MUST NOT and SHOULD below describe the proposed v1 contract. The operator
has selected Taut for the portable record definition and codec basis, with JSON
files and Rust-owned graph reconstruction. Exact field/projection details and
the additive API surface remain draft recommendations.

The operator requested a formal Taut definition of the flat records. The authored
[Taut schema](../native/resolver/src/resolved_graph/resolved_graph.taut.py) is the structural source of truth;
its [mapping and validation note](schemas/ResolvedGraphTaut-DRAFT.md) specifies
the JSON projection and graph checks beyond Taut's type system. In particular,
**tagged records require exactly the matching payload** (with explicit zero-arm
base cases); Taut field-type validation alone does not enforce this rule. The
schema does not create a graph, resolve references or implement the serializer.

## 2. Existing JSON and the YIDL distinction

GARNS already uses JSON for positioned CST output, core-link parity, template
reports, diagnostics and physical migration snapshots. Those are distinct
artifacts; none is the complete resolved-graph serialization proposed here.
Examples: `native/resolver/src/declarations/parity.rs`, `tools/core_parity.py`,
`garns/diagnostics.py`, `garns/migrations/model.py`.

The candidate module model imports `dataclass`, `field`, `const` and `initvar`
from `yidl_dataclass`. `scopeclass` adds identity policy and uses YIDL's runtime
freezing. No `dataclasses_json`/`dataclass_json` use was found in GARNS. The pinned
[YIDL README](https://github.com/owebeeone/yidl-dataclass/blob/0f2fce6d2a8bde55ccf4010d8e2e907e95229acb/README.md)
describes dataclass generation, data helpers and freezing. That lifecycle does
not define the resolved graph's JSON contract. This is not a claim about every
possible extension of that external library; it was inspected read-only.

## 3. Format recommendation

| Format | Fit for this output | v1 recommendation |
| --- | --- | --- |
| JSON | Structured records, existing Python/Rust tooling, exact explicit references; familiar diffs | One complete UTF-8 document; recommended |
| XML | Can express the same graph with IDs/references and schemas; more markup and namespace policy | Alternative if an actual consumer needs XML |
| YAML | Readable, but anchors/aliases and scalar typing add policy beyond JSON's data model | Defer; do not use anchors as graph identity |
| JSON Lines | Useful for incremental records; requires framing, forward-reference and completion rules | Keep existing diagnostic JSONL; defer graph streaming |
| TOML | Good configuration syntax; awkward for large heterogeneous graph/edge tables | Not the initial graph dump |
| Custom text / DOT | Useful human summaries or visualization; less complete as a machine contract | Optional derived display, not authoritative acceptance data |

Pretty and compact JSON MUST carry the same records. The initial version does
not require several encoders or a graph deserializer. JSON syntax alone does
not provide graph identity, cycles, exact numeric policy or determinism; the
following rules do.

## 4. Producer, publication and observation

The production resolver owns source-to-graph semantics. It assembles, links and
validates privately, then publishes read-only semantic views. Python accesses
handles/views of that Rust-owned graph, with a lifetime that keeps referenced
nodes alive. Publication must be enforced explicitly; merely writing Rust or
freezing an outer Python wrapper does not freeze a mutable underlying graph.

The text writer MUST traverse that published graph/result API. It MUST NOT run
name lookup, choose a specialization, re-form arguments, retry failures, invoke
the old/Python evaluator, inspect CST to infer missing semantic links, or resolve
extra declarations to make a dump appear complete. Private observer caches may
memoize formatting; they MUST NOT change semantic results or public identity.

The producer, not the writer, defines selected roots and their language-required
closure. This draft does not change alias laziness, create new instantiations,
force every generic body, or introduce static assertions. Unsupported API data
is a reported capability gap, never an empty/null substitute for a known link.

## 5. Envelope and result states

A v1 document has exactly these top-level fields:

```text
{
  "format": "garns.resolved-graph",
  "version": 1,
  "state": "complete" | "pending" | "failed",
  "sources": [Source, ...],
  "roots": [RootOutcome, ...],
  "nodes": {NodeId: Node, ...},
  "diagnostics": [Diagnostic, ...],
  "generic_dependencies": [Ref, ...]
}
```

`NodeId` follows section 6's hash policy; examples abbreviate IDs as `n0`, `n1`, etc.
`Ref` is **exactly** `{"ref": NodeId}`. It never names a URL or external file.
`Source = {"id": SourceId, "path": string}`; preserve case and structured source
identity. Paths may be project-relative only under an explicit producer path
base. The writer must not silently strip directories or normalize names.

`RootOutcome` contains `role` (`world` or proposed `library`), structured
`selector` (an array of name components), `state`, `node` (Ref or null),
`diagnostics` (diagnostic IDs), and `generic_dependencies` (Refs). A completed or
pending root has a node. A failed root has null and at least one error diagnostic.
The production API must expose these outcomes; tests must not fabricate them.
Outcomes must cover the producer's requested-root inventory, including failures;
an unexpectedly empty root list is not success evidence. A selector is a display
path, not identity: two binding contexts must retain their distinct nodes/outcomes.
Empty-input/root selection semantics must be explicit in the producer contract.

- **complete:** all selected roots meet their completion contract, no error
  diagnostics and no demanded generic dependencies remain.
- **pending:** no root failed, but at least one demanded obligation has explicit
  symbolic inputs. This is not permission to lower unresolved configuration.
- **failed:** a selected root or program-level obligation failed. The envelope
  contains an error diagnostic. Other successful roots may remain inspectable,
  but the artifact MUST NOT be advertised as successful whole-program resolution.

These correspond to existing `passed`/`complete` reporting as `(true,true)`,
`(true,false)` and `(false,false)`. Uninstantiated generic definitions alone do
not create demanded obligations. Missing/unknown states, unavailable producers,
unsupported operations, truncation and malformed output never count as a pass.
A cancelled/truncated stream is not a completed v1 document.

## 6. Identity, references and structural sharing

Every logical node is recorded once. All references must resolve in this
document and target the required node category. Sharing and cycles use Ref
edges; recursive callable bodies are not recursively inlined. Distinct created
instances and expression occurrences MUST NOT be merged because names or values
happen to match. Bindings and selected instance identity remain significant.

Text IDs are distinct from opaque runtime handles and from migration/database
identities. Object addresses, allocation order, task IDs and randomized hashes
MUST NOT leak into portable IDs. The writer must not decode opaque identity
internals to reconstruct semantics missing from the public API.

### Hash IDs and the accepted collision exception

Portable node IDs use XXH3-64 with the standard seed/secret (seed zero), rendered
as exactly 16 lowercase hexadecimal characters, prefixed with `n-`. This is a
noncryptographic identity hash, not an integrity signature. The operator selected
it to reduce computation and reference text size; no benchmark speedup is claimed.
The input is a versioned, domain-separated semantic identity key. The producer supplies
the identity key; the writer does not infer it from allocation handles or resolve
the node again. The key encoding must be unambiguous and versioned, with explicit
type tags, lengths and ordered components. Its exact per-node mapping is an
implementation reconciliation item, not an existing public API capability.

Named declaration identity includes its logical source/owner, declaration role
and name. Instantiated identity also includes the selected definition, semantic
bindings and owning instance context. Anonymous occurrences use their owning
semantic identity and role within it. Source coordinates, task order, process
addresses and cache history are excluded. Do not hash the whole reachable graph:
reference cycles are permitted, and changing a named declaration's contents does
not by itself require a new identity. IDs identify nodes, not immutable contents
or database migration identities.

The writer checks the full identity keys when digests match. Equal keys refer to
the same identity; different keys MUST NOT silently merge. For distinct keys with
the same digest, retain the first ID and assign subsequent distinct identities
numbered suffixes: `n-<digest>-1`, `n-<digest>-2`, and so on. Repeated references
reuse the ID already assigned to that identity. Collision assignments are retained
for repeated dumps of the same published graph.

**Operator decision:** stability in this exceptional collision case is not
required across fresh builds or changed discovery order. Encounter-order suffixes
are acceptable; no globally deterministic collision ordering, secondary hash or
export failure is required solely because a collision occurred. Ordinary IDs
should remain stable for unchanged semantic identities across runs and unrelated
additions. This is a practical stability requirement, not an absolute guarantee.
Changes to an identity key or its version may change the ID; anonymous role
changes may also change IDs.

Hashing and key comparison must preserve shared sequences and memoize shared
identity components. Rehashing or flattening each overlapping pack tail is not
permitted as a way to obtain portable IDs; include that work in section 10's
measurements. Source and diagnostic IDs are separate reference namespaces; this
node-ID rule does not turn diagnostic messages or source positions into identity.

The first nongeneric record implementation uses compact UTF-8 JSON array keys:
`["garns.graph.identity",2,"declaration",kind,logical_file_or_null,path_components]`,
`["garns.graph.identity",2,"source",logical_file]`, and
`["garns.graph.identity",2,"sequence",ordered_node_id_records]`, with `n-` node
and `s-` source prefixes. Sequence key entries use the generated
`{"node_id":id}` record shape. It hashes each supported item sequence once;
generic bindings, shared slice/concat sequence keys and expression-occurrence
keys remain implementation work and must not be filled by flattening tails.

Identity-key profile 2 replaces the checkpoint's SHA-256/profile-1 writer. Normal
new output uses only XXH3-64; the graph envelope version stays 1 because its
record layout is unchanged. Readers retain earlier 64-hex-character IDs as
opaque references and preserve them on re-export without recomputing a legacy
hash. No second hashing writer or resolver path is retained. The documented
cross-profile change intentionally changes producer IDs; ordinary stability
checks apply within the chosen identity profile.

Ordered collections use `Sequence` nodes so overlapping packs, arguments,
bindings and expression children need not be copied into every parent:

```text
Sequence = {"tag":"sequence", "length":Nat,
            "representation": Items | Slice | Concat}
Items  = {"kind":"items",  "items":[Ref,...]}
Slice  = {"kind":"slice",  "source":Ref, "start":Nat}
Concat = {"kind":"concat", "parts":[Ref,...]}
```

`Nat` is a canonical unsigned decimal string (`"0"` or a nonzero digit followed
by digits). Lengths/offsets therefore survive readers that otherwise round JSON
numbers through binary64, including very large shared packs. They are metadata,
not GARNS Text values.

Slice bounds and Concat lengths must agree with `length`; sequence representation
edges are acyclic. Element order and repetitions are semantic. The format imposes
no eight-segment cap and no flattening fallback. A shared prefix/tail view must
stay shared. Physical AVL topology or a backing-buffer address is not semantic
identity. A producer/writer must provide a construction-independent semantic
sequence view or support the equivalence rules in section 10; do not assume raw
Store nodes are already a canonical portable encoding.

## 7. Node records and public accessor mapping

Each node has a `tag`. The following are closed record families; required nullable
fields must be written as null, not omitted. New semantic tags need a versioned
contract. This is a typed field mapping, not an arbitrary properties bag.

### Declarations

Common fields are `tag:"declaration"`, `view`, `kind`, `name`, `path`, `origin`,
`bindings`, `arguments`, `template_requirements`, `target_scopes`, `alias_target`,
`constant_value`, and `details`. `path` is an array of original name components.
The four collections are Sequence Refs. `alias_target` and `constant_value` are
Ref or null with the API's meanings. A pending alias/value is represented through
an explicit pending node/dependency, not mislabeled as a nonconstant declaration.

A binding sequence contains `Binding = {"tag":"binding", "formal":Ref,
"actual":Ref}` records, retaining order and the actual declaration/value identity.

| `view` | Required `details` fields |
| --- | --- |
| `declaration` | `{}`; only the base API is being exposed |
| `world` | `declarations`: Sequence Ref, corresponding to `world.declarations()` |
| `resource` | `row_type`: Ref/null; `fields`: Sequence Ref; `identity_paths`: ordered arrays of components/null; `constraints`: Sequence Ref; `target_name`: Ref/null |
| `type` | `base_type`: Ref/null; `requires`: Sequence Ref; `fields`: Sequence Ref |
| `field` | `declared_type`: Ref |
| `callable` | `parameters`: Sequence Ref; `body`: Ref/null; `implementation_kind`: `garns`, `builtin` or `external` |
| `concept` | `condition`: Ref |

Original aliases remain discoverable; following `alias_target` is explicit.
A declared/nominal type must not be replaced with its scalar base. Resource
fields remain logical fields; no SQL flattening, quoting, names or physical type
choices enter this format. `TargetAttachment` nodes contain `tag`, `module`,
`owner_path` and `origin`, matching the existing attachment API.

### Expressions and syntax

Expression nodes contain `tag:"expression"`, `view`, `syntax_kind`, `children`
(Sequence Ref), `result_type` (Ref/null), `syntax` (Syntax Ref), and `details`:

| `view` | `details` |
| --- | --- |
| `structural` | `{}`; operator/grouping structure is retained through syntax and children |
| `name` | `referenced_declaration`: Ref |
| `call` | `callee`: Ref; `arguments`: Sequence Ref of call-argument nodes |
| `concept_application` | `concept`: Ref; `arguments`: Sequence Ref of bound arguments |
| `literal` | `value`: Value Ref |
| `validation_input` | `validation_owner`: Ref |

A call-argument node has `tag:"call_argument"`, `label` (string/null), and
`expression` (Ref). Calls retain their declaration/context and authored arguments;
visiting children does not enter callee bodies. A syntax node has `tag:"syntax"`,
`form` (`tree` or `token`), `kind`, `text` (string/null), `children` (Sequence Ref)
and `origin`. Preserve original operators, grouping, token spelling and spans;
syntax references are not instructions to re-resolve that syntax.

Requirement nodes have `tag:"requirement"`, `role` (`family` or `local`),
`expression` (Ref) and `origin`, preserving semantic checking order.

### Values, pending work and causes

| Node | Fields and rules |
| --- | --- |
| Integer value | `tag:"value"`, `kind:"integer"`, `value`: canonical signed decimal **string**; arbitrary precision, no `+`, leading zero or `-0` |
| Boolean value | `tag:"value"`, `kind:"boolean"`, `value`: JSON Boolean, never integer 0/1 |
| Text value | `tag:"value"`, `kind:"text"`, `value`: JSON string; preserve the already-evaluated value, no new normalization |
| List value | `tag:"value"`, `kind:"list"`, `element_type`: recursive scalar/list type descriptor, `items`: Sequence Ref of Value nodes; empty lists retain their type |
| Symbolic input | `tag:"symbolic_input"`, `formal`: Ref, `role` (`value`, `type`, `module`, `family`, `pack`), `constraint`: Ref/null, `origin` |
| Pending operation | `tag:"pending"`, `operation`, `details`, `symbolic_inputs`: Sequence Ref, `origin` |
| Generic dependency | `tag:"generic_dependency"`, `pending`: Ref, `symbolic_inputs`: Sequence Ref, `dependents`: Sequence Ref of declarations, `origin`, `causes`: Sequence Ref |
| Cause | `tag:"cause"`, `kind`, `label`, `origin`, `causes`: Sequence Ref; preserve the producer's authored cause/context meaning |

Type descriptors are `{"kind":"integer"}`, `{"kind":"boolean"}`,
`{"kind":"text"}`, or recursively `{"kind":"list","element_type":Type}`.
This is a serialization of evaluated value types, not a new GARNS type system.

Pending `details` are operation-specific: application has `family` and ordered
`segments` (known Sequence Ref or expansion Pending Ref); value/expansion has
`syntax` and `bindings`; member has `receiver` and `name`; index has `receiver`
and `index`. All are existing semantic requests/results, not new evaluators.
Do not replace unsupported operations with an opaque success node.

Missing, typed-null and assertion drafts are not implemented by these tags.
JSON null denotes an API absence only. Empty text, false, integer zero, empty
packs, unbound input and language-level absence must remain distinguishable.
Deferred proof implementation objects must be projected through the existing
exact reporting machinery; do not emit unexplained deferred placeholders or
cached caller permissions as semantic evidence.

## 8. Origins and diagnostics

Origin is null for a legitimately synthetic node, otherwise
`{source:SourceId,line,column,end_line,end_column}`. Positions are the producer's
positioned-source values; unknown coordinates are null, never invented zero.
The implementation must document its column/offset units consistently with the
existing native CST/diagnostic boundary before introducing additional offsets.

Diagnostic records have document-local `id`, `severity`, `code`, `message`,
`origin`, ordered `related`, ordered `candidates`, and `provenance` (Cause Ref/null).
Related notes preserve message/origin; candidates preserve label, rejection kind,
substitution kind if applicable, reason, location, failure location and notes.
Shared causes are stored once. No diagnostic matching by scanning rendered text.

Codes, messages and source-position semantics retain the existing diagnostic
contract. This graph-embedded layout is **not** a silent change to standalone
`garns.diagnostic.v1` JSONL: graph references replace embedded repeated provenance,
so the adapter/projection must be explicit. Existing standalone diagnostic JSONL
remains unchanged; CLI stdout/stderr framing needs an explicit implementation
choice before a command is added.

## 9. JSON grammar, versioning and repeatability

Input consumers MUST reject duplicate object keys, invalid Unicode, nonfinite
numbers, unknown format/version/tag, missing required fields and dangling or
wrong-kind references. The writer emits UTF-8 without BOM, LF newlines, no NaN or
Infinity, and no locale-dependent formatting. Version and present source
coordinates are exact JSON integers within the safe integer range 0..9007199254740991 (coordinates start at one). Sequence lengths and
offsets use `Nat`; GARNS Integer payloads use signed decimal strings. Scheduling,
elapsed-time and work counters are separate measurements, not semantic fields in
this document. Out-of-range or lossy metadata must fail rather than truncate.
Text is escaped by the JSON writer, never handwritten concatenation.

Pretty output uses two-space indentation and one trailing LF. Object keys are
lexicographically ordered. Arrays preserve semantic order; unordered inventories
are ordered by published semantic keys, not hash iteration. Node IDs follow
section 6's hash-key policy, with an identity memo for repeated references.
Version 1 does not promise runtime-handle stability across runs.

Repeated observation of the same published graph must produce identical text and
must not create semantic tasks. Different query orders, warm history or physical
sequence layouts must describe the same logical graph and identities, subject to
the explicitly accepted collision-suffix exception. Before
claiming byte-identical dumps across all such histories, implementation must
establish canonical semantic sequence/proof views; that claim is not supplied by
this draft or by simply sorting JSON keys.

## 10. Acceptance comparison and measured work

Goldens exercise parsed sources -> production scheduler -> production graph
result -> this writer. Focused term tests remain useful but do not replace that
acceptance path. The graph/result API must be exercised directly as well as via
JSON; a test-only producer or hand-built expected "actual graph" is not evidence.

The comparator validates the envelope and reference integrity first. It compares
all public semantic fields and root states, diagnostics, symbolic inputs and
cause witnesses. Semantic comparison may remap document-local IDs bijectively;
separate ID-stability checks must compare IDs directly for noncolliding keys so
remapping cannot hide unstable IDs. A forced-collision check must verify distinct
nodes, correct references and suffix reuse; cross-build suffix stability is not
required. The comparator must preserve
aliasing and distinct declaration/instance/expression identities. Only declared
nonsemantic variations (path-base mapping, pretty whitespace, equivalent sequence
encoding and proof representation) may be normalized; sequence order, repeated
elements, type identity, origins and failures may not be dropped. Sequence/cause
comparison must memoize shared regions rather than expand every tail per parent.

Text observation must count discovery, ID assignment, hashing/equality, sequence
traversal, proof projection, diagnostics, output bytes and retained storage. It
must not introduce per-parent materialization or quadratic normalization. Existing
4x-input/4.5x-work gates remain; only the two already approved report-cache counters
have 6x. Do not relabel avoidable flattening as unavoidable output size. Measured
bytes may be reported separately without removing CPU/storage work from gates.

Required cases: shared and distinct instances; cycles; aliases/nominal types;
explicit versus default arguments; empty/reordered packs; prefix/tail recursion;
member/concept contracts including private visibility; exact large integers and
typed empty lists; pending inputs and known independent failures; error/candidate
positions; repeated dumps and query orders; no old/Python semantic fallback.

## 11. Illustrative artifacts and validation status

[complete.json](examples/resolved-graph-text/complete.json) shows a world, resource,
record and two fields sharing one Integer declaration.
[pending.json](examples/resolved-graph-text/pending.json) shows an explicit open
application and its dependent alias.
[failed.json](examples/resolved-graph-text/failed.json) shows a failed root with a
positioned diagnostic rather than a success-shaped empty graph.

The examples retain short symbolic node labels for legibility; those labels
stand in for section 6's hash IDs and are not literal v1 wire IDs. They are not
hash test vectors.

These artifacts are schema sketches checked for JSON syntax, required envelope
structure and referential consistency. They were **not generated by the Rust
resolver**, are not new compiler goldens and prove no graph-production coverage.
The authored Taut definition governs flat record structure; these tables and its
mapping note describe the readable JSON projection and graph invariants. Taut
schema validation is not JSON Schema or graph-integrity validation. The graph
validator and production JSON projection belong to the first implementation slice.

## 12. Reconcile before implementation

1. **Public API:** the current ABCs expose selected worlds, not general library
   root outcomes. Additive root/result access, declaration inventory, pending
   operations, generic-dependency and cause views must be specified on the
   production Rust/Python boundary. Do not fabricate worlds or resolve CST in
   the writer to accommodate existing module-only tests.
2. **Shared collections:** current API docs often say tuple. Introduce read-only
   sequence views where needed so pack/binding sharing survives export. Preserve
   the logical existing accessors; do not leak arbitrary Store topology.
3. **Completeness:** define producer root discovery/required closure and its
   existing language completion rules. The text format cannot settle evaluation
   demand policy, partial-result publication or missing semantic coverage.
4. **Syntax/diagnostics:** reconcile exact CST field names, source units and the
   embedded diagnostic projection with their existing contracts. Keep standalone
   diagnostic JSONL unchanged and choose CLI framing explicitly.
5. **Identity/canonicality:** specify the producer's typed semantic-key mapping
   and encoding, then verify ordinary hash-ID stability and shared sequence/cause
   comparison on real graphs before freezing byte-level goldens. Keep the
   operator-approved collision-suffix exception; do not make universal collision
   stability a prerequisite.

Recommended sequencing is graph/result API and one real source-to-graph example
first, then expansion of scheduler coverage behind that same interface, then
application integration. This draft does not by itself rewrite or approve every
remaining migration task; the backlog link records the graph-first direction.

## 13. Planned serializer/deserializer step — operator requested

Deliver a graph-aware Rust writer and reader for the agreed version of this
format as part of the first production graph slice. Establish the production
graph/result API and its first supported source program, then implement both
directions against that interface. Expand coverage through the same pair as the
graph API gains supported node families. Do not wait for every resolver operation
to migrate before proving the first round trip. This is a recorded implementation
step; the present edit delivers documentation only.

The serializer observes the published graph, writes each identity once and uses
references for shared links and cycles. It preserves shared sequences rather
than expanding them per consumer. It cannot perform resolution or use the old
evaluator to fill missing graph data.

The deserializer restores a Rust-owned graph/result implementing the same
read-only consumer interface. It is an import/construction boundary, not another
resolver or a mutable Python graph mirror:

1. Parse and validate the versioned envelope and typed records. Reject duplicate
   IDs/keys, malformed values and unsupported records explicitly.
2. Allocate private node identities and index the serialized IDs, retaining the
   distinction between different IDs even when their payloads match.
3. Link references through that index, preserving sharing and permitted graph
   cycles; reject missing or wrong-kind references and invalid sequence views.
4. Validate root states, diagnostics and generic-dependency consistency, then
   publish the completed imported result as read-only. On failure, publish no
   partially linked graph. Pending and failed result documents retain their
   recorded states; importing them does not try to complete or repair them.

No parser, name lookup, template selection, default evaluation or scheduler
semantic work occurs during import. Runtime handles may be newly allocated;
the serialized identities and their sharing relationships are preserved. Python
can access the live or imported Rust graph through the same view boundary and
need not serialize/reload the live graph to use it.

Deliver Python bindings for the production graph/result API and both export and
import operations in this same slice. Live resolution and text import return
views over Rust-owned graphs with the same consumer contract. Wrappers keep the
owning graph alive, preserve shared node identity and expose no mutation of a
published graph. They do not construct a parallel Python dataclass graph or
perform Python-side resolution. Exact callable names and transport types remain
API mapping decisions; reuse the project's existing native binding route.

### Taut adoption and Python record tooling

The operator selected Taut to read/write the portable records. Generate the Rust
transport types/codecs and Python record bindings from the same authored schema;
reuse Taut's codec machinery and the single agreed graph JSON projection rather
than create independent handwritten record definitions or wire codecs. Production
graph loading and linking remain in Rust. Codec reuse does not replace the graph
validator or the ID-to-node linking step.

Check in generated source and required codec runtime artifacts. Ordinary builds
must work without Taut installed or invoked. Taut is a pinned schema-development
tool: regeneration and generated-output drift checks are explicit developer/CI
operations, not implicit build prerequisites. Do not hand-edit generated output.

Python has two distinct entry points under this contract:

- Graph access and graph import/export call Rust and return read-only views of
  Rust-owned nodes, retaining their owner and identity semantics.
- Record-level read/write uses the Taut schema/bindings to inspect or construct
  flat documents, including synthetic test fixtures. This can run without a
  Python resolver or reconstructed Python graph. Mutable fixture records do not
  imply that a published graph is mutable.

Both languages must read and write the **same** graph JSON profile, including
the tagged-payload projection, numeric rules, references and result states.
Python fixture tooling must not accidentally emit Taut's differently shaped
direct JSON as though it were the graph profile. Fixtures are not evidence that
source resolution works; real-program acceptance still starts at the scheduler.
Include Python-written -> Rust-imported and Rust-written -> Python-record-read
checks, with shared/cyclic references, states, exact values and negative cases.

Use `resolved-graph.garns.json` as the proposed default filename, with caller-
selected paths permitted. The envelope's format/version identify the contents;
the filename extension does not select a different schema or prove validity.

Acceptance starts with a real parsed program resolved through the production
scheduler, then export -> import -> graph-API comparison and re-export. Verify
all public fields, exact values, roots, origins, bindings, alias targets,
diagnostics and pending dependencies. Check shared-node identity directly, plus
distinct instances, cycles, shared pack tails, and collision-suffixed IDs. For
the same supported document, re-export must preserve IDs and semantic content;
byte equality additionally requires section 9's canonical output rules.
Exercise that round trip through the Python bindings too, including access to
shared nodes after temporary wrapper objects are released, read-only behavior,
and consistent import/export errors. Rust and Python consumers must observe the
same graph contents, sharing and result state.
Malformed-input cases must fail without semantic evaluation or partial
publication. Existing focused term tests remain useful, but a hand-built actual
graph cannot substitute for the source-to-graph round trip.

Measure export, import, linking and validation separately, including hashing,
shared-region traversal, retained storage and bytes. Round-trip support must not
reintroduce quadratic tail/proof expansion. Extend the existing growth checks
under their recorded bounds; this step grants no new performance exceptions.

## Golden serialization ordering contract

Node tables are emitted in ascending lexical order of their portable node ID
(the complete hash label, including any collision suffix). JSON object keys use
ascending lexical order throughout. Neither allocation order, hash-map iteration,
scheduler task order nor the order in which roots are demanded controls this order.
Source records use ascending logical source-path order. Root arrays retain request
order; semantic sequences retain their declared order and duplicates. Do not sort
arguments, fields, bindings, expression children or diagnostic chains as a way of
hiding a semantic ordering difference.

Goldens supply fixed logical source names, such as `main.garns`; working-directory,
checkout and temporary paths are not injected into those names or node identities.
A caller-supplied logical source rename remains an identity change. Portable IDs
exclude line/column positions, while origins retain them and therefore legitimately
change the full JSON when source locations move. The existing rare-collision suffix
exception still applies; no stronger collision stability guarantee is introduced.
Canonical output uses two-space indentation, LF line endings and one final newline.

Conformance checks compare fresh builds, reversed input-file/root traversal (while
retaining requested root order), and fresh Python processes with different hash
seeds and working directories. Graph tables are compared without renumbering IDs.

## Root source and failure publication amendment

Root outcomes now include `source`, a SourceId identifying the requested logical
file independently of any result or diagnostic node. The Taut source is nullable
`RootOutcome.source_id` (field 7). New output always supplies it; complete legacy
JSON can omit it and recover the file from its declaration origin. Failed roots
require it, because their diagnostic origin can be in a different imported file.
A complete root has a node and no error diagnostics; a failed root has no node
and at least one error diagnostic. Successful and failed roots may coexist.
Document state and diagnostic references are checked on import.

Native graph contract version 2 exposes these outcomes and immutable diagnostic
records. The parser contract remains version 2. This amendment does not mean
that every node family or pending result is now produced by the Rust slice.
