from graph_spec_concepts import Subject, InSpec
from graph_spec_identity import SharedReferenceSpecification

class LanguageContract(Subject):
    'All nine targets implement one typed graph and wire contract.'
    contract = 'Each target must offer typed graph construction, immutable publication/read access, CBOR graph encode/decode and JSON graph encode/decode. Names may follow language idioms; field meaning, identity, range, optionality, validation and error categories must agree.'
    native_codec = 'Direct graph JSON support is part of the proposed target deliverable. A Python JSON/CBOR subprocess bridge is not an accepted production substitute for Rust or other compiled-language JSON support.'
    no_base_class = 'No common application-message base class is required merely to obtain references. Use generated descriptors/adapters and a graph-owned reference abstraction. Existing embedded records retain their previous contract outside graph mode.'
    field_api = 'Message field names stay schema-derived. Reference getters expose typed read-only targets or typed handles with a consistent documented dereference operation. Never promise raw generated APIs match across languages without binding tests.'
    equality = 'Provide explicit same_node identity comparison or equivalent node token within a graph. Equality policy for wrappers must be documented. Avoid recursive structural equality/hash over cyclic graphs; content comparison requires a separately specified bounded algorithm.'
    freeze = 'Graph publication is an explicit lifecycle boundary, distinct from semantic validation. Python loaded records use the planned deep-freeze facility only after validation and link resolution; Rust-backed Python uses frozen owner-retaining views.'
    inspec = InSpec[SharedReferenceSpecification]

class TargetRepresentations(Subject):
    'Candidate language-specific ownership and field exposure.'
    Python = 'Generated records plus graph owner/link resolver; freeze nested fields/containers after fixups. Rust-backed views expose matching field reads and generated enum classes. Mutation forbidden; constructors and exact isinstance compatibility are separate API decisions.'
    Rust = 'Generated payload structs in a private builder-owned store; typed graph-local non-owning handles; frozen owner with borrowed views and owner-retaining Python wrappers. No cloned target payload per dereference; cycles must not create owning Arc cycles.'
    Cpp = 'Graph owner with generated typed non-owning handles/references and const views. Validate graph identity on admission; no raw-offset reflection or owning shared_ptr cycle on every edge.'
    Go = 'Graph owner and unexported immutable storage behind generated read methods. Exported mutable fields or slices/maps would break freeze guarantees. Expose read-only collection views or explicitly bounded copies; document cost.'
    Java = 'Generated typed graph references and read-only interfaces/views; no reflective field lookup. Unmodifiable collections alone are insufficient unless backing collections and target records cannot mutate.'
    Kotlin = 'Generated typed references, private graph storage and read-only access. Kotlin val/List alone does not prove deep immutability; builders and mutable backing aliases must not escape.'
    Swift = 'Graph-owned storage plus typed handles/read-only views; avoid value-type copies that accidentally duplicate node identity and owning class-reference cycles. Specify collection/view lifetime.'
    JavaScript = 'Graph-local node identities with privately owned storage; freeze publication API. Object.freeze alone does not freeze Map/Set mutation; collection facade must enforce the contract.'
    TypeScript = 'Same runtime guarantees as JavaScript; readonly types alone do not prevent runtime mutation. Reuse generated schema metadata without treating compile-time readonly as validation.'
    inspec = InSpec[SharedReferenceSpecification]

class ApiAndCollectionDecisions(Subject):
    'Outstanding API choices exposed by the parity probe.'
    required_reads = 'Field lookup, nested target reads, sequence length/index/iteration/slicing, mapping lookup/get/items/key iteration, enums, nullable/default cases, large integer boundary cases, identity tokens and typed errors.'
    common_policy = 'Choose one read-only Python sequence/mapping contract and deterministic iteration order for Rust-backed and pure Python graphs. Native list/dict concrete type or mutating methods are not parity requirements for a frozen API.'
    construction = 'Private builder construction and public JSON/CBOR loading can be separate from ordinary dataclass constructors. Document defaults and admission equivalently; neither raw Python dataclass construction nor generated Rust Default proves validation.'
    validation = 'Separate wire/schema/link validity, descriptor rules such as oneof and optional application semantic checks. The selected graph-loading API must name which checks run. In particular do not retain contradictory oneof payloads silently in a supposedly validated graph.'
    open = 'Exact freeze method name, Python constructor policy, wrapper equality behavior and container protocol need agreement before API implementation. These do not require another semantic representation.'
    inspec = InSpec[SharedReferenceSpecification]
