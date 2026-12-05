from graph_spec_concepts import Subject, InSpec
from graph_spec_identity import SharedReferenceSpecification

class OwnerDirection(Subject):
    'Owner-authorized specification work and selected graph direction.'
    provenance = 'Attributed owner conversation, 3 November 2026; not an exported transcript.'
    selected_direction = 'Use Taut records as the canonical resolved-graph payload. Put reusable shared-reference serialization in Taut, rather than bespoke GARNS graph plumbing. Python is required access to the Rust library, not an evaluator.'
    authorized_now = 'Draft a specification covering tagged shared-reference serialization and deserialization in CBOR and JSON for every supported Taut language. No implementation, release, dependency installation or freeze enhancement authorized by this task.'
    ast_status = 'Using Taut for an AST was raised as a question, not selected. Recommended: make the reference facility reusable for AST schemas, but do not require a parser rewrite or AST-to-record conversion before resolved-graph support.'
    freeze_dependency = 'Owner is separately arranging Taut Python build-then-freeze support. Its release/version/API and nested-freeze behavior remain to be verified. This specification does not claim that feature already exists.'
    inspec = InSpec[SharedReferenceSpecification]

class SpecificationStatus(Subject):
    'Draft reference-serialization specification, revision one.'
    lifecycle = 'draft; unreviewed; no implementation authority'
    authority_boundary = 'Owner selected the architectural direction. All wire envelopes, schema syntax, API names, limits and representation choices below are draft recommendations, not owner-approved detailed decisions.'
    relationship_to_architecture = 'Companion proposal to Draft Architecture One; does not silently amend its revision-2 snapshot or imply its approval. Its incorporation requires a named later architecture revision.'
    purpose = 'One identity-preserving typed graph contract with two wire encodings and nine target bindings. A decoder restores recorded data; it does not evaluate GARNS, infer missing semantics or consult source files.'
    inspec = InSpec[SharedReferenceSpecification]

class InspectedBaseline(Subject):
    'Bounded source and probe evidence.'
    checkout = '/Volumes/projects/limbo/taut-dev/taut'
    head = 'fcfbe0cfface9241c2b68542973936a166a0c8bc'
    current_support = 'README lists Python, TypeScript, Rust, C++, Swift, Go, Kotlin, JavaScript and Java. Python src/taut/wire/jsoncodec.py supplies an IR-driven CBOR/JSON bridge. Python and Rust low-level CBOR codecs explicitly exclude semantic tags.'
    probe = '../../probes/taut-shared-graph/parity.gyld.py and parity-matrix.json: 13 field-contract tests plus 13 earlier graph tests passed. Rust records alone do not provide a Python API; matching getters were handwritten. Lists/maps, constructors, equality and validation are not automatically identical.'
    limits = 'No full-graph implementation or performance result is established by the small probe. Target-native JSON and shared-reference codecs remain proposed work.'
    inspec = InSpec[SharedReferenceSpecification]

class StandardsEvidence(Subject):
    'Primary standards references and limits.'
    json = 'https://www.rfc-editor.org/rfc/rfc8259 — JSON itself supplies no graph identity.'
    pointer = 'https://www.rfc-editor.org/rfc/rfc6901 — addressing a JSON value is not reconstructing shared objects.'
    jsonld = 'https://www.w3.org/TR/json-ld11/ — node identifiers and linked-data graph representation; not automatic typed object construction.'
    cbor = 'https://www.iana.org/assignments/cbor-tags — registered tags 28 and 29 identify shareable values and shared references. https://www.rfc-editor.org/rfc/rfc8949 specifies base CBOR.'
    qualification = 'Tag registration is not universal implementation support or acceptance of this proposed Taut envelope.'
    inspec = InSpec[SharedReferenceSpecification]
