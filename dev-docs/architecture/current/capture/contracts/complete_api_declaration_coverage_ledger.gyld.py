"""contracts/complete_api_declaration_coverage_ledger: scoped records; follow typed links for supporting context."""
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

class TransportSection9(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection9Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Complete API/declaration coverage ledger'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection9Part1(SourcePassage):
    """
    ## Complete API/declaration coverage ledger
    
    Classification: **N** proposed new shape above; **E** existing wire/API route unwired or 
    incorrect; **P** native producer/admission loss or missing retained facts; **L** confirmed old
     limitation/no authority to invent a feature; **U** explicitly unproven old-admission/behavior
     requiring an acceptance probe, not an unspecified wire choice. This is a coverage obligation,
     not a claim that every row is implemented. Producer work in flight is not acceptance.
    
    | API/declaration family | Required observation and current gap | Classification / 
    representation decision |
    | --- | --- | --- |
    | Graph roots/worlds/read/write | Same selected worlds/outcomes, stable ordering, one graph 
    per imported/live artifact; production loaded-CST route without reread/reparse/fallback. | E; 
    existing root/graph records. Explicit documents-v2 snapshot smoke exists; no production flip 
    authorized by this design. |
    | World.declarations/find | Exact per-world canonical inventory; root-relative initial/member 
    lookup, all base routes, bound/private/recursive suffixes, contextual errors, complete known 
    inputs. | N for status/projection/contextual references; otherwise existing component records.
     No lexical helper/projection/facade inventory inflation. |
    | Generic Declaration metadata | `identity`, `kind`, `name`, `path`, `origin`, `arguments`, 
    `bindings`, `alias_target`, `constant_value`, `template_requirements`, `target_scopes`. Scalar
     actuals currently exposed as bare Values in native views. | E/P; existing 
    Declaration/Constant/binding sequences. No catchall generic success for unsupported kinds. |
    | Source/View | Generic Declaration class with exact checked row/key/query/private forwarding 
    metadata. | N relation arm + contextual pair; P actual successful query/member facts. |
    | Governed Target, including rowless extern | Resource class; 
    row_type/fields/identity_paths/constraints/target_name; contextual lookup of row and actual 
    resource-owned fields. | N contextual pair/domain; E existing Resource/Attachment/Field 
    payloads; P real implicit/member facts. Resource.fields may remain empty. |
    | Surface and pending definitions | Distinct projection identity, canonical borrowed members, 
    alias/formal source eligibility, private known outcomes, inspectable terminal and unresolved 
    unknown tail. | N view/status/absent outcome. No fabricated selected specialization or pending
     edge. |
    | Type/Intent/constrained nominal/Primitive/Enum | `base_type`, `requires`, `fields()`, 
    `identity`, enum-variant lookup, optional/null purpose-specific types. | E existing 
    Type/Field/expression records; P actual facts. Primitive authored base exposure is a contract-
    based correction to the old adapter's ignored base (Type.base_type promises the declared 
    underlying type), not a claim of exact old getter parity or an incidental operator approval. |
    | Signature and required context Host | Real Type fields and external method parameters; 
    actual context-slot signature proof; canonical method callee with distinct receiver slots. | 
    E/P existing Type/Callable records. Do not add a callee role overlay based solely on report 
    metadata; old public call callee was canonical. |
    | Context/Trait/ValueType/Format | Existing public Type class; actual 
    fields/carrier/constraints/member links. Earlier native producer probes were unsupported; 
    producers are being extended. | E/P, not demonstrated N. Require exact source gates; no 
    generic wrapper substitute. Format declared carrier follows actual API, no codec laws 
    inferred. |
    | Record conformance/refinements/rules; use/relationship fields | Preserve actually admitted 
    field/type/reference observations and checked clauses. Current graph plain/header gates reject
     forms. | E/P until exact route tested. Do not invent missing old public rule APIs; 
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection9]
    cites = Cites[TransportContract, TransportAcceptance]

