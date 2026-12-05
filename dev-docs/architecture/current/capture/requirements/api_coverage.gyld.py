"""requirements/api_coverage: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_PublicGraphAbcs import (
    PublicGraphAbcs,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class ApiCoverage6(Requirement):
    """
    | Graph roots/worlds/read/write | Same selected worlds/outcomes, stable ordering, one graph per imported/live artifact; production loaded-CST route without reread/reparse/fallback. | E; existing root/graph records. Explicit documents-v2 snapshot smoke exists; no production flip authorized by this design. |
    """
    api_family = 'Graph roots/worlds/read/write'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage7(Requirement):
    """
    | World.declarations/find | Exact per-world canonical inventory; root-relative initial/member lookup, all base routes, bound/private/recursive suffixes, contextual errors, complete known inputs. | N for status/projection/contextual references; otherwise existing component records. No lexical helper/projection/facade inventory inflation. |
    """
    api_family = 'World.declarations/find'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage8(Requirement):
    """
    | Generic Declaration metadata | `identity`, `kind`, `name`, `path`, `origin`, `arguments`, `bindings`, `alias_target`, `constant_value`, `template_requirements`, `target_scopes`. Scalar actuals currently exposed as bare Values in native views. | E/P; existing Declaration/Constant/binding sequences. No catchall generic success for unsupported kinds. |
    """
    api_family = 'Generic Declaration metadata'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage9(Requirement):
    """
    | Source/View | Generic Declaration class with exact checked row/key/query/private forwarding metadata. | N relation arm + contextual pair; P actual successful query/member facts. |
    """
    api_family = 'Source/View'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage10(Requirement):
    """
    | Governed Target, including rowless extern | Resource class; row_type/fields/identity_paths/constraints/target_name; contextual lookup of row and actual resource-owned fields. | N contextual pair/domain; E existing Resource/Attachment/Field payloads; P real implicit/member facts. Resource.fields may remain empty. |
    """
    api_family = 'Governed Target, including rowless extern'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage11(Requirement):
    """
    | Surface and pending definitions | Distinct projection identity, canonical borrowed members, alias/formal source eligibility, private known outcomes, inspectable terminal and unresolved unknown tail. | N view/status/absent outcome. No fabricated selected specialization or pending edge. |
    """
    api_family = 'Surface and pending definitions'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage12(Requirement):
    """
    | Type/Intent/constrained nominal/Primitive/Enum | `base_type`, `requires`, `fields()`, `identity`, enum-variant lookup, optional/null purpose-specific types. | E existing Type/Field/expression records; P actual facts. Primitive authored base exposure is a contract-based correction to the old adapter's ignored base (Type.base_type promises the declared underlying type), not a claim of exact old getter parity or an incidental operator approval. |
    """
    api_family = 'Type/Intent/constrained nominal/Primitive/Enum'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage13(Requirement):
    """
    | Signature and required context Host | Real Type fields and external method parameters; actual context-slot signature proof; canonical method callee with distinct receiver slots. | E/P existing Type/Callable records. Do not add a callee role overlay based solely on report metadata; old public call callee was canonical. |
    """
    api_family = 'Signature and required context Host'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage14(Requirement):
    """
    | Context/Trait/ValueType/Format | Existing public Type class; actual fields/carrier/constraints/member links. Earlier native producer probes were unsupported; producers are being extended. | E/P, not demonstrated N. Require exact source gates; no generic wrapper substitute. Format declared carrier follows actual API, no codec laws inferred. |
    """
    api_family = 'Context/Trait/ValueType/Format'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage15(Requirement):
    """
    | Record conformance/refinements/rules; use/relationship fields | Preserve actually admitted field/type/reference observations and checked clauses. Current graph plain/header gates reject forms. | E/P until exact route tested. Do not invent missing old public rule APIs; retain/report confirmed old limits separately. |
    """
    api_family = 'Record conformance/refinements/rules; use/relationship fields'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

