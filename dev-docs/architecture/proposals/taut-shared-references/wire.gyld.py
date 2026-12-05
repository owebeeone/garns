from graph_spec_concepts import Subject, InSpec
from graph_spec_identity import SharedReferenceSpecification

class CborProfile(Subject):
    'Candidate CBOR graph profile using registered sharing tags.'
    standard = 'Use IANA-registered tag 28 for a shareable value and tag 29 for a reference to the zero-based previously registered value. These are registered extension semantics, not mandatory support in every CBOR library.'
    envelope = 'Candidate graph envelope is the integer-keyed map {0: "taut.graph", 1: 1, 2: schema_contract_id, 3: root_message_name, 4: root_value}. This envelope is a proposed Taut profile, not an IETF standard. Existing tree encoding is not silently wrapped.'
    node_definition = 'At each reference-typed first occurrence encode tag28(message_field_map), registering the node before its fields. The graph root is treated as a reference and registered first. Later references encode tag29(index). No structural-value deduplication.'
    decode = 'Allocate a typed placeholder and register it before reading tag28 contents. tag29 resolves only an already registered index, which can denote an ancestor still being filled. This supports self/mutual cycles without CBOR forward references. A reference to an unfinished node becomes visible only after whole-graph validation.'
    fail_closed = 'Reject negative/noninteger/out-of-range reference indices, tags in scalar/by-value positions, incompatible target types, unknown graph versions, duplicate field keys and trailing bytes. Nonreference fields retain existing wire rules. Unknown semantic tags are not accepted generically.'
    boundedness = 'Use an explicit traversal stack and limits for input bytes, syntactic nesting, distinct nodes, edges, collections and allocations. Following a graph cycle must not increase parser nesting indefinitely.'
    inspec = InSpec[SharedReferenceSpecification]

class JsonProfile(Subject):
    'Candidate pure-JSON graph profile; no new JSON parser required.'
    recommendation = 'Use a small Taut-specific tagged envelope rather than require JSON-LD processing. This is a recommendation requiring review, not a selected standard. JSON Pointer only addresses values; it does not supply the full codec contract.'
    envelope = 'Candidate top-level object: {"$taut":"graph/1","$schema":"contract-id","$rootType":"Root","$root":NODE}. A first definition NODE is {"$id":0,"$type":"Root","$value":{payload_fields}}; a link is exactly {"$ref":0}. An optional absent link is null.'
    field_collision = 'Control keys exist only in profile wrappers. User message fields live under $value, so a real field named $id or $ref remains data there. Enforce exact wrapper shape; mixed definition/reference/value wrappers and duplicate JSON keys are errors.'
    ids_and_resolution = 'IDs are nonnegative safe-integer JSON numbers within an enforced node bound; use the same canonical first-encounter strategy as the profile encoder. Decoder registers definitions, records typed fixups, then resolves them. Forward links may be accepted for interoperability; missing definitions, duplicate IDs and type mismatches fail.'
    values = 'Reuse the existing Taut JSON value conventions: i64 values as decimal strings, bytes as base64, enums by declared wire name, explicit nullable values, existing float representation. Reference IDs are control integers, not i64 payload values. Ordinary JSON parsing does not perform graph linking.'
    determinism = 'Specify unique output key ordering, string escaping, numeric rendering and map traversal before claiming text canonicality. Preserve logical identity through CBOR-to-JSON-to-CBOR; preserve CBOR bytes only for the residual-free deterministic supported profile.'
    inspec = InSpec[SharedReferenceSpecification]

class JsonLdAlternative(Subject):
    'Standards alternative and its trade-off.'
    option = 'JSON-LD 1.1 offers node identifiers, references and graph semantics. It is a real W3C standard; the proposed $id/$ref wrappers above are not JSON-LD or JSON Schema references.'
    cost = 'Full JSON-LD introduces context/IRI processing and linked-data semantics; array ordering, nulls and typed literals need an exact Taut mapping. It does not automatically construct typed Rust/Python objects.'
    decision_needed = 'Review the minimal Taut JSON profile versus a defined JSON-LD profile. Do not label a custom subset JSON-LD without documenting conformance and mapping every existing Taut value.'
    offline = 'Whichever format is selected, graph decode performs no external URI, remote-context, filesystem or network resolution. All referenced definitions must be in the current document.'
    inspec = InSpec[SharedReferenceSpecification]

class IllustrativeDiamond(Subject):
    'Synthetic shared child example; candidate JSON, not an implemented encoder.'
    example = '{"$taut":"graph/1","$schema":"example-contract","$rootType":"Pair","$root":{"$id":0,"$type":"Pair","$value":{"left":{"$id":1,"$type":"Child","$value":{"label":"shared"}},"right":{"$ref":1}}}}'
    invariant = 'Pair.left and Pair.right resolve to the same Child node. A second Child with equal label but different source identity receives another definition. Replace the right link with {"$ref":0} only if its declared type admits Pair; otherwise it is a type error.'
    cbor_shape = 'Inside the candidate envelope root: 28({left_tag: 28({label_tag:"shared"}), right_tag:29(1)}). This is explanatory diagnostic notation, not literal JSON or executable code.'
    inspec = InSpec[SharedReferenceSpecification]
