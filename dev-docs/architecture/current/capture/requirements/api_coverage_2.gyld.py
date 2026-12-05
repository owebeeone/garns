"""requirements/api_coverage: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_PublicGraphAbcs import (
    PublicGraphAbcs,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class ApiCoverage16(Requirement):
    """
    | Callable Predicate/Policy/Derived/Function/Host/Method/Operation/Query/Question | `parameters`, `body`, `implementation_kind`; Expression `children`, `syntax`, `syntax_kind`, `result_type`, `callee`, `arguments`, `referenced_declaration`, visitor dispatch and no-value body. | E/P existing Callable/Expression/Field records. Signature/host functions have no invented GARNS body; external-kind correction is explicit. |
    """
    api_family = 'Callable Predicate/Policy/Derived/Function/Host/Method/Operation/Query/Question'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage17(Requirement):
    """
    | Recipe/Profile/Workflow/Coordination/Task | Preserve only actually admitted old declarations/semantics and their actual public classes. | E/P or L per source probe; no new workflow/task execution or blanket native-admission bypass. Recipe needs real callable facts. |
    """
    api_family = 'Recipe/Profile/Workflow/Coordination/Task'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage18(Requirement):
    """
    | Concept/ConceptApplication | `condition`, `constant_value`, `concept`, `arguments`, canonical public `identity`, per-use nested `.arguments`/`.bindings`/`.origin`, and visitor dispatch. | N semantic_reference with existing payloads; E/P actual witness/provenance wiring. Settled occurrence contract above; source proof remains mandatory. |
    """
    api_family = 'Concept/ConceptApplication'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage19(Requirement):
    """
    | Template requirements | family/all then selected/local role, expression and clause origin in checking order; current native getter empty. | E/P; existing RequirementRecord and declaration sequence; actual RequirementFact producer available. |
    """
    api_family = 'Template requirements'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage20(Requirement):
    """
    | Creation target_scopes / Resource target_name | Exact actual module references, owner paths/origins, outer-to-inner scopes; creation attachment path currently rejected/getter empty. | E/P; existing TargetAttachmentRecord. No backend/placement interpretation. |
    """
    api_family = 'Creation target_scopes / Resource target_name'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage21(Requirement):
    """
    | Field defaults/policies and locals | `declared_type`, `default_expression`, `default_expressions`, `policy_expressions`, Name.referenced_declaration, local `identity`/`name`/`kind`; ordered roots, parameter default max one/no policies, no fake formal. | N for the two proposed nullable routine-sequence links above, E/P for their producers and existing local Field descriptors. Facades delegate, do not copy roots. |
    """
    api_family = 'Field defaults/policies and locals'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage22(Requirement):
    """
    | Query aliases/implicit fields/anonymous projected rows/joins | Expression `result_type`, `children`, `syntax`, Name.referenced_declaration, actual row `fields()`/Field.declared_type and binder identity. | E/P; existing Type/Field/expression records plus occurrence references as specified above. Query execution/report JSON is not a wire substitute. |
    """
    api_family = 'Query aliases/implicit fields/anonymous projected rows/joins'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage23(Requirement):
    """
    | Catalogue/Store/Replica/Projection/RepresentationCatalogue and renaming-related declarations | Actual old generic Declaration class where applicable, complete real native checking, named namespace/member routes if actually supported. | E/P or L per kind. Only demonstrated RepresentationCatalogue terminal route exists; Source/View and ContextAlias are not generic fallback cases. |
    """
    api_family = 'Catalogue/Store/Replica/Projection/RepresentationCatalogue and renaming-related declarations'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage24(Requirement):
    """
    | ContextAlias/identity-carrier/IdentityRole | Exact `identity`, selected `referenced_declaration`/lookup target, and forwarding/owner context; no descriptor chosen by name. | P/E; mandatory owner-aware semantic term/fact and serialization invariant above. No recovery by serializer guessing. |
    """
    api_family = 'ContextAlias/identity-carrier/IdentityRole'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

class ApiCoverage25(Requirement):
    """
    | Literal and scalar values | Decimal/bool/text/null payloads, observed optional result refs, raw literal versus typed constant APIs, semantic value versus occurrence identity. | E/P; accepted value arms, nullable result link and declaration records. No decimal/null template constants or float conversion. |
    """
    api_family = 'Literal and scalar values'
    status = 'required observation and N/E/P/L/U coverage classification; work in flight is not acceptance'
    cites = Cites[TransportContract, PublicGraphAbcs]

