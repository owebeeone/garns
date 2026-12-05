"""contracts/import_integrity_identity_and_compatibility: scoped records; follow typed links for supporting context."""
from garns_state_types import Contract, SourcePassage
from garns_state_relations import Cites, Constrains, PartOf
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection10(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection10Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Import integrity, identity and compatibility'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection10Part1(SourcePassage):
    """
    ## Import integrity, identity and compatibility
    
    Validation covers unused records as well as roots. Require exact discriminators/payloads, 
    categories, all-or-none pairs, canonical referents, real owners/view inverses, complete 
    member/field/domain/index/partition/lookup closure, key path structure, query/local/result 
    links and status propagation. Rows use actual supported declared type/record/intent 
    references, not values or unselected placeholders. Key lists are nonempty/unique and paths 
    traverse explicit field/type links with valid terminal categories; no key, constraint, 
    assignability or visibility evaluation occurs.
    
    For rowless resources, test deletion of key facade+lookup against retained canonical owned-
    member evidence, wrong Record-only owner assumptions, wrong identity-clause origin/type and 
    accidental insertion into Resource.fields. For projections, test deletion of partition+row 
    against retained canonical known domain, wrong public source versus selected target, known 
    absence/private outcome precedence and arbitrary unknown pending suffixes. For one-formal 
    ambiguity, test distinct equal-actual providers and same-provider diamonds, forged 
    context/binding evidence and removal of the required second context. Import proves structural 
    consistency of the supplied checked contract, not source/compiler correctness or malicious 
    deletion of all source facts.
    
    Keep semantic identity keys separate from payload observations. 
    Component/view/edge/contextual-field/projection keys exclude coordinates; legitimate repeated 
    occurrences use stable semantic owner plus relative occurrence identity, not traversal order 
    or entire payload hashes. Blank lines/comments/unrelated declarations update origins without 
    changing existing wire identities. Sharing and permitted reference/field-type cycles remain 
    explicit; owner, referent and pure alias/carrier cycles fail. Expression roots must be 
    complete ordered syntax graphs; failed optional attempts cannot leave malformed reachable or 
    serialized partial expressions.
    
    **Single supported graph format (operator decision).** The current format is the one 
    coordinated v2 described here. Public JSON read/write and generated Rust/Python records 
    support that format only. Remove v1 reader/profile/writer branches, downgrade paths and the 
    explicit legacy-format producer rather than retaining a compatibility route. Reject every 
    other version before linking records with a clear unsupported-version error; do not guess a 
    version from fields or relabel old records. Existing root/library/scalar and selected-world 
    entry APIs retain their semantic outcomes and use this same current representation; no created
     world may be invented merely to serialize a scalar/library root. Semantic behavior and old 
    known failure expectations remain acceptance evidence, even though their old byte 
    representation is intentionally retired.
    
    Migrate all 22 existing `*.resolved.garns.json` snapshots (20 template fixtures plus 
    shared_type and application) to actual current-format production output, preserving source 
    programs, root outcomes, sharing/identity assertions and stable ordering. Snapshot rewrites 
    are explicit and followed by frozen comparisons; changing an expected semantic result requires
     separate contract evidence. Add focused snapshots for newly represented namespaces and 
    occurrences. Do not maintain parallel v1 goldens, migration adapters, or permissive 
    compatibility readers. Negative tests use minimal synthetic unsupported-version envelopes to 
    verify rejection, not a second reader or a second fixture corpus.
    
    Current generated Rust/Python JSON/CBOR roundtrips must preserve the same graph links and 
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection10]
    cites = Cites[TransportContract, TransportAcceptance]

class TransportSection10Part2(SourcePassage):
    """
    meaning. Historical raw generated-buffer compatibility is not a requirement; the 
    [GeneratedCBOR finding](Resolver-Application-GeneratedCBOR-FINDING.md) remains historical 
    evidence rather than a blocker or an invitation to add a compatibility stack. Explicit 
    compiler/schema version rejection remains necessary, but supporting older versions does not. 
    This operator decision supersedes all retained-v1, legacy-producer, downgrade and 
    preserved-v1-golden obligations in the inherited ComponentTransport, LiteralTransport, graph-
    text/schema and prior review documents. Their language semantics, exact-value, privacy, 
    identity, ownership and malformed-input invariants remain in force.
    
    At eventual approved cutover, keep Python resolve_application_sources's user-facing name and 
    use the native v2 capability. from_documents consumes supplied validated CST snapshots; 
    resolve_garns loads once. Missing capability fails explicitly. Nothing here authorizes the 
    flip while implementation/coverage decisions remain open.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection10]
    cites = Cites[TransportContract, TransportAcceptance]

