# Taut shared-reference serialization — draft specification one

Generated from compiled Gyld records. Unreviewed; no implementation authority.

Canonical entry: [specification.gyld.py](specification.gyld.py).

Covers Python, Rust, C++, Go, Java, Kotlin, Swift, JavaScript and TypeScript;
CBOR and JSON; canonical resolved-graph payloads. AST adoption remains open.

## SharedReferenceSpecification

Taut shared-reference serialization: CBOR and JSON, all nine language targets.

**revision:** 1

**lifecycle:** draft

**implementation authority:** none

## OwnerDirection

Owner-authorized specification work and selected graph direction.

**provenance:** Attributed owner conversation, 3 November 2026; not an exported transcript.

**selected direction:** Use Taut records as the canonical resolved-graph payload. Put reusable shared-reference serialization in Taut, rather than bespoke GARNS graph plumbing. Python is required access to the Rust library, not an evaluator.

**authorized now:** Draft a specification covering tagged shared-reference serialization and deserialization in CBOR and JSON for every supported Taut language. No implementation, release, dependency installation or freeze enhancement authorized by this task.

**ast status:** Using Taut for an AST was raised as a question, not selected. Recommended: make the reference facility reusable for AST schemas, but do not require a parser rewrite or AST-to-record conversion before resolved-graph support.

**freeze dependency:** Owner is separately arranging Taut Python build-then-freeze support. Its release/version/API and nested-freeze behavior remain to be verified. This specification does not claim that feature already exists.

## SpecificationStatus

Draft reference-serialization specification, revision one.

**lifecycle:** draft; unreviewed; no implementation authority

**authority boundary:** Owner selected the architectural direction. All wire envelopes, schema syntax, API names, limits and representation choices below are draft recommendations, not owner-approved detailed decisions.

**relationship to architecture:** Companion proposal to Draft Architecture One; does not silently amend its revision-2 snapshot or imply its approval. Its incorporation requires a named later architecture revision.

**purpose:** One identity-preserving typed graph contract with two wire encodings and nine target bindings. A decoder restores recorded data; it does not evaluate GARNS, infer missing semantics or consult source files.

## InspectedBaseline

Bounded source and probe evidence.

**checkout:** /Volumes/projects/limbo/taut-dev/taut

**head:** fcfbe0cfface9241c2b68542973936a166a0c8bc

**current support:** README lists Python, TypeScript, Rust, C++, Swift, Go, Kotlin, JavaScript and Java. Python src/taut/wire/jsoncodec.py supplies an IR-driven CBOR/JSON bridge. Python and Rust low-level CBOR codecs explicitly exclude semantic tags.

**probe:** ../../probes/taut-shared-graph/parity.gyld.py and parity-matrix.json: 13 field-contract tests plus 13 earlier graph tests passed. Rust records alone do not provide a Python API; matching getters were handwritten. Lists/maps, constructors, equality and validation are not automatically identical.

**limits:** No full-graph implementation or performance result is established by the small probe. Target-native JSON and shared-reference codecs remain proposed work.

## StandardsEvidence

Primary standards references and limits.

**json:** https://www.rfc-editor.org/rfc/rfc8259 — JSON itself supplies no graph identity.

**pointer:** https://www.rfc-editor.org/rfc/rfc6901 — addressing a JSON value is not reconstructing shared objects.

**jsonld:** https://www.w3.org/TR/json-ld11/ — node identifiers and linked-data graph representation; not automatic typed object construction.

**cbor:** https://www.iana.org/assignments/cbor-tags — registered tags 28 and 29 identify shareable values and shared references. https://www.rfc-editor.org/rfc/rfc8949 specifies base CBOR.

**qualification:** Tag registration is not universal implementation support or acceptance of this proposed Taut envelope.

## ReferenceTypes

Schema-level distinction between a value and an identity-bearing reference.

**contract:** Add an explicit schema reference type targeting a named message. References can occur as fields, optional values, list elements and map values. Map keys remain existing scalar key types. Exact DSL spelling is deferred; Ref[Message] is explanatory notation only.

**value semantics:** Existing embedded message fields remain by-value; graph mode must not deduplicate merely equal values or reinterpret every message as a reference. Equal content is not proof of shared identity.

**identity semantics:** Every reference targets one logical node identity in one owned graph. Distinct nodes with equal fields remain distinct; aliases to one node remain aliases after either round trip. A target must have the exact declared message contract; subtype/polymorphic references are out of scope for revision one.

**nullability:** Absent optional reference is distinct from a node containing absent/default fields; selected zero, false and empty collections remain values. Missing required references and dangling IDs are errors.

**containers:** Share message nodes, not arbitrary container identities in revision one. Lists/maps can hold shared-node links; their order/key semantics remain those of their existing schema types. Container identity is not promised.

## GraphOwnership

Build once, publish immutable, share without copying payloads.

**contract:** A graph owner retains typed nodes and indexes. A private builder admits nodes and typed links, then finish validates and publishes a read-only graph. Existing nodes cannot be mutated through published views. Python wrappers retain the same owner.

**cycles:** Support DAGs and cyclic message references. Decoding must allocate/register a node before fixing its outgoing links. The owning graph outlives all handles; destruction releases the whole graph even when link topology is cyclic.

**implementation constraint:** Do not represent every edge as an owning reference-counted pointer in targets where cycles would leak. An owning arena with non-owning internal IDs/handles is one feasible candidate, not a requirement to use a particular Rust arena library.

**no second graph:** Runtime indexes and thin handles are permitted derived structures. No copied declaration-shaped records per use, cloned subgraphs per parent, or whole-payload copies per Python getter.

**no locks:** Published graph operations are read-only; no graph locks are required by this contract. Builders are single-owner. Any later mutable/concurrent extension requires separate justification.

## TraversalAndIdentity

Encoding identities are document-local and generated by Taut.

**contract:** Assign reference IDs through an identity map, not structural equality, object hashes exposed on wire, pointer addresses or caller-created serialization IDs. A node is emitted once; later edges reference it.

**determinism:** Use declared numeric field-tag order, list order and a specified deterministic map-key order derived from the existing wire profile. IDs follow first encounter along that traversal. The same ordered typed graph must produce identical bytes/text in the same profile independent of allocation addresses and hash-table seed.

**qualification:** This is deterministic traversal, not graph-isomorphism canonicalization. Different unordered root sets, list orders or independently reconstructed semantic IDs require an explicit application ordering policy. Taut cannot invent stable filenames or semantic identity.

**scope:** Reset identity tables for every top-level message. IDs do not persist across documents or processes. Reference tables may not leak between decoder calls. Stable application node IDs, if needed, remain explicit payload fields.

**cross codec:** CBOR and JSON may number nodes differently; graph topology, typed values and aliasing must agree. Do not compare serialization IDs as semantic node identity.

## CborProfile

Candidate CBOR graph profile using registered sharing tags.

**standard:** Use IANA-registered tag 28 for a shareable value and tag 29 for a reference to the zero-based previously registered value. These are registered extension semantics, not mandatory support in every CBOR library.

**envelope:** Candidate graph envelope is the integer-keyed map {0: "taut.graph", 1: 1, 2: schema_contract_id, 3: root_message_name, 4: root_value}. This envelope is a proposed Taut profile, not an IETF standard. Existing tree encoding is not silently wrapped.

**node definition:** At each reference-typed first occurrence encode tag28(message_field_map), registering the node before its fields. The graph root is treated as a reference and registered first. Later references encode tag29(index). No structural-value deduplication.

**decode:** Allocate a typed placeholder and register it before reading tag28 contents. tag29 resolves only an already registered index, which can denote an ancestor still being filled. This supports self/mutual cycles without CBOR forward references. A reference to an unfinished node becomes visible only after whole-graph validation.

**fail closed:** Reject negative/noninteger/out-of-range reference indices, tags in scalar/by-value positions, incompatible target types, unknown graph versions, duplicate field keys and trailing bytes. Nonreference fields retain existing wire rules. Unknown semantic tags are not accepted generically.

**boundedness:** Use an explicit traversal stack and limits for input bytes, syntactic nesting, distinct nodes, edges, collections and allocations. Following a graph cycle must not increase parser nesting indefinitely.

## JsonProfile

Candidate pure-JSON graph profile; no new JSON parser required.

**recommendation:** Use a small Taut-specific tagged envelope rather than require JSON-LD processing. This is a recommendation requiring review, not a selected standard. JSON Pointer only addresses values; it does not supply the full codec contract.

**envelope:** Candidate top-level object: {"$taut":"graph/1","$schema":"contract-id","$rootType":"Root","$root":NODE}. A first definition NODE is {"$id":0,"$type":"Root","$value":{payload_fields}}; a link is exactly {"$ref":0}. An optional absent link is null.

**field collision:** Control keys exist only in profile wrappers. User message fields live under $value, so a real field named $id or $ref remains data there. Enforce exact wrapper shape; mixed definition/reference/value wrappers and duplicate JSON keys are errors.

**ids and resolution:** IDs are nonnegative safe-integer JSON numbers within an enforced node bound; use the same canonical first-encounter strategy as the profile encoder. Decoder registers definitions, records typed fixups, then resolves them. Forward links may be accepted for interoperability; missing definitions, duplicate IDs and type mismatches fail.

**values:** Reuse the existing Taut JSON value conventions: i64 values as decimal strings, bytes as base64, enums by declared wire name, explicit nullable values, existing float representation. Reference IDs are control integers, not i64 payload values. Ordinary JSON parsing does not perform graph linking.

**determinism:** Specify unique output key ordering, string escaping, numeric rendering and map traversal before claiming text canonicality. Preserve logical identity through CBOR-to-JSON-to-CBOR; preserve CBOR bytes only for the residual-free deterministic supported profile.

## JsonLdAlternative

Standards alternative and its trade-off.

**option:** JSON-LD 1.1 offers node identifiers, references and graph semantics. It is a real W3C standard; the proposed $id/$ref wrappers above are not JSON-LD or JSON Schema references.

**cost:** Full JSON-LD introduces context/IRI processing and linked-data semantics; array ordering, nulls and typed literals need an exact Taut mapping. It does not automatically construct typed Rust/Python objects.

**decision needed:** Review the minimal Taut JSON profile versus a defined JSON-LD profile. Do not label a custom subset JSON-LD without documenting conformance and mapping every existing Taut value.

**offline:** Whichever format is selected, graph decode performs no external URI, remote-context, filesystem or network resolution. All referenced definitions must be in the current document.

## IllustrativeDiamond

Synthetic shared child example; candidate JSON, not an implemented encoder.

**example:** {"$taut":"graph/1","$schema":"example-contract","$rootType":"Pair","$root":{"$id":0,"$type":"Pair","$value":{"left":{"$id":1,"$type":"Child","$value":{"label":"shared"}},"right":{"$ref":1}}}}

**invariant:** Pair.left and Pair.right resolve to the same Child node. A second Child with equal label but different source identity receives another definition. Replace the right link with {"$ref":0} only if its declared type admits Pair; otherwise it is a type error.

**cbor shape:** Inside the candidate envelope root: 28({left_tag: 28({label_tag:"shared"}), right_tag:29(1)}). This is explanatory diagnostic notation, not literal JSON or executable code.

## LanguageContract

All nine targets implement one typed graph and wire contract.

**contract:** Each target must offer typed graph construction, immutable publication/read access, CBOR graph encode/decode and JSON graph encode/decode. Names may follow language idioms; field meaning, identity, range, optionality, validation and error categories must agree.

**native codec:** Direct graph JSON support is part of the proposed target deliverable. A Python JSON/CBOR subprocess bridge is not an accepted production substitute for Rust or other compiled-language JSON support.

**no base class:** No common application-message base class is required merely to obtain references. Use generated descriptors/adapters and a graph-owned reference abstraction. Existing embedded records retain their previous contract outside graph mode.

**field api:** Message field names stay schema-derived. Reference getters expose typed read-only targets or typed handles with a consistent documented dereference operation. Never promise raw generated APIs match across languages without binding tests.

**equality:** Provide explicit same_node identity comparison or equivalent node token within a graph. Equality policy for wrappers must be documented. Avoid recursive structural equality/hash over cyclic graphs; content comparison requires a separately specified bounded algorithm.

**freeze:** Graph publication is an explicit lifecycle boundary, distinct from semantic validation. Python loaded records use the planned deep-freeze facility only after validation and link resolution; Rust-backed Python uses frozen owner-retaining views.

## TargetRepresentations

Candidate language-specific ownership and field exposure.

**Python:** Generated records plus graph owner/link resolver; freeze nested fields/containers after fixups. Rust-backed views expose matching field reads and generated enum classes. Mutation forbidden; constructors and exact isinstance compatibility are separate API decisions.

**Rust:** Generated payload structs in a private builder-owned store; typed graph-local non-owning handles; frozen owner with borrowed views and owner-retaining Python wrappers. No cloned target payload per dereference; cycles must not create owning Arc cycles.

**Cpp:** Graph owner with generated typed non-owning handles/references and const views. Validate graph identity on admission; no raw-offset reflection or owning shared_ptr cycle on every edge.

**Go:** Graph owner and unexported immutable storage behind generated read methods. Exported mutable fields or slices/maps would break freeze guarantees. Expose read-only collection views or explicitly bounded copies; document cost.

**Java:** Generated typed graph references and read-only interfaces/views; no reflective field lookup. Unmodifiable collections alone are insufficient unless backing collections and target records cannot mutate.

**Kotlin:** Generated typed references, private graph storage and read-only access. Kotlin val/List alone does not prove deep immutability; builders and mutable backing aliases must not escape.

**Swift:** Graph-owned storage plus typed handles/read-only views; avoid value-type copies that accidentally duplicate node identity and owning class-reference cycles. Specify collection/view lifetime.

**JavaScript:** Graph-local node identities with privately owned storage; freeze publication API. Object.freeze alone does not freeze Map/Set mutation; collection facade must enforce the contract.

**TypeScript:** Same runtime guarantees as JavaScript; readonly types alone do not prevent runtime mutation. Reuse generated schema metadata without treating compile-time readonly as validation.

## ApiAndCollectionDecisions

Outstanding API choices exposed by the parity probe.

**required reads:** Field lookup, nested target reads, sequence length/index/iteration/slicing, mapping lookup/get/items/key iteration, enums, nullable/default cases, large integer boundary cases, identity tokens and typed errors.

**common policy:** Choose one read-only Python sequence/mapping contract and deterministic iteration order for Rust-backed and pure Python graphs. Native list/dict concrete type or mutating methods are not parity requirements for a frozen API.

**construction:** Private builder construction and public JSON/CBOR loading can be separate from ordinary dataclass constructors. Document defaults and admission equivalently; neither raw Python dataclass construction nor generated Rust Default proves validation.

**validation:** Separate wire/schema/link validity, descriptor rules such as oneof and optional application semantic checks. The selected graph-loading API must name which checks run. In particular do not retain contradictory oneof payloads silently in a supposedly validated graph.

**open:** Exact freeze method name, Python constructor policy, wrapper equality behavior and container protocol need agreement before API implementation. These do not require another semantic representation.

## DecodeAndAdmission

One private construction path, one validated publication boundary.

**pipeline:** Check profile/schema identity and bounds; parse into private typed candidates; register nodes; collect/fix references; validate every reference and schema rule; publish immutable owner. On failure discard the entire candidate; never expose partially linked graphs.

**schema identity:** The envelope identifies a schema contract and root type resolved against caller-supplied local descriptors. IDs are not class names to import or arbitrary constructors to execute. Exact contract fingerprint/export rules must be specified before implementation.

**failures:** Errors include category, JSON pointer or CBOR byte/field path, reference ID if applicable, expected and observed type, and violated bound. Equivalent input errors have equivalent categories in every target; error strings need not be byte-identical.

**residuals:** Existing Python JSON bridge does not preserve unknown residual fields. Revision-one graph JSON makes no unknown-data round-trip promise. Unknown fields/references in graph CBOR must fail closed until safe residual/reference-table interaction is specified; opaque residuals cannot silently retain tags whose reference indices would change.

**lifetime:** Handles from another graph or builder must be rejected, not reinterpreted as local node numbers. Builder finish consumes mutable capabilities; foreign references require explicit graph import/remapping, not accidental pointer reuse.

**depth:** Distinguish syntactic nesting bounds from logical reference-chain length. Deep valid chains must use bounded explicit stacks; cycles are not automatically invalid or endlessly traversed.

## ComplexityContract

Whole-pipeline costs, not only resolver costs.

**bound:** For V distinct reachable nodes, E reference edges and B scalar/collection bytes, graph traversal, fixup and validation target O(V+E+B) time and O(V+E) indexing/fixup space, apart from explicitly accounted deterministic map sorting O(sum k log k). No graph-isomorphism pass.

**encoding:** Register each node once; repeated edges only encode references. Never repeatedly rescan all prior nodes or copy transitive descendants. Hash/interner lookups must not trigger recursive structural hashing.

**views:** A field or reference getter does not copy an entire graph/subtree. Small owner-retaining wrappers are allowed. Full export/copy is explicit and its cost documented.

**measurement:** Add deterministic work counters for nodes visited, edges processed, payload bytes copied, fixups and allocation/destruction. Growth tests cover build, both encoders/decoders, freeze, wrapper navigation and destruction; timing alone is insufficient.

**fixtures:** Long chain, wide fan-out, repeated diamond, dense shared graph, self-cycle and mutual cycle. State expected counts and wire size; increase input at fixed ratios and assert justified linear or sorting bounds.

## CompatibilityAndScope

Explicit opt-in profile; no accidental wire reinterpretation.

**contract:** Graph profile is selected explicitly by caller/schema/runtime and carries a version. Existing tree JSON/CBOR remain their current profile; tag28/29 must not be accepted silently in legacy tree decode.

**old decoder:** Older tree-only decoders should reject graph envelopes/tags, not return a misleading partial tree. Version negotiation and generated descriptor contract identity must diagnose incompatible artifacts.

**no garns legacy:** Keeping Taut tree encoding for unrelated consumers does not imply a second legacy GARNS resolved-graph format. GARNS can select one current graph profile.

**exclusions:** No automatic semantic evaluator, parser rewrite, remote references, polymorphic object instantiation, weak links, cross-document identity, arbitrary object graphs, schema migration, new RPC integration or freeze implementation in this task.

**ast:** The same message-reference facility can represent AST nodes and source links if selected later. Do not duplicate a parser CST merely to claim Taut coverage. Evaluate direct generated AST payload feasibility as a named later design choice.

## CrossLanguageAcceptance

Conformance corpus for all targets and both formats.

**matrix:** For each format, every one of the nine encoders feeds all nine decoders: 81 directed combinations per format, 162 format/target combinations per fixture. Reuse one compiled runner per target; do not rebuild once per pair.

**identity cases:** Single node; distinct equal nodes; diamond; long/shared lists/maps; multiple typed targets; optional absent links; self/mutual cycles; root backreference. Verify value contract, same-node aliasing, distinct-node separation and lifetime after original owner variable is dropped.

**value cases:** False/zero/empty/default distinctions; i64 extremes and >2^53 exactness; byte payloads; enum names/values; selected oneof zero and contradictory oneof rejection; existing float edge cases; Unicode/control-key-shaped user names.

**malformed cases:** Duplicate keys/IDs, dangling or negative refs, out-of-range CBOR sharedref, mismatched target type, mixed wrapper shapes, missing schema/root, unknown version/tag, corrupted/truncated CBOR, invalid JSON, trailing data, cross-graph handles, excessive nodes/edges/depth/bytes and repeated decoder calls.

**determinism cases:** Repeat serialization after allocation perturbation and map insertion-order changes under defined map semantics. Golden bytes/text assert the profile, while independent topology/value checks assert requirements; snapshots alone do not prove completeness.

**freeze cases:** Mutating a nested loaded Python record/container fails; Rust-backed setters absent; retained wrappers remain valid; no leaked mutable builder aliases; cyclic graph destruction releases ownership. Run Python API parity against both loading paths.

## DeliveryAndReviewGates

Small proof before nine-target implementation.

**gate one:** Review and select JSON profile, schema reference semantics, owner/handle lifecycle, schema identity, equality/container and validation policies. Review this revision, not a moving document. No implementation authority implied.

**gate two:** One bounded feasibility spike for Python plus Rust with a diamond and cycle, using registered CBOR tags and the selected JSON profile. Demonstrate cross-route identical typed reads and release without leaks. Freeze release verified separately.

**gate three:** Freeze the cross-language corpus and error categories. Implement shared metadata/codecs once where supported, then target adapters in bounded slices; validate each slice before parallel target work. No nine simultaneous speculative implementations.

**gate four:** Run full 162-combination corpus, pipeline growth counters and API freeze checks. Only then select the feature for the new resolved-graph architecture. AST reuse remains a separate decision.

**pending choices:** Minimal custom JSON versus JSON-LD; exact schema DSL and exported contract identity; unknown residual policy; default limits; supported schema evolution/version negotiation; native ownership representation per language; direct JSON runtime dependencies.

**completion claim:** Passing this proposal capture proves record structure/pins only. No encoder, decoder, nine-language parity, whole-graph performance or freeze feature is implemented or proven here.
