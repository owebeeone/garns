"""decisions/open: scoped records; follow typed links for supporting context."""
from garns_state_types import Question
from garns_state_relations import Cites
from garns_state_sources_ArchitectureComparison import (
    ArchitectureComparison,
)
from garns_state_sources_ArchitectureReview import (
    ArchitectureReview,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class UseEncoding(Question):
    """
    Choose the occurrence representation before implementing its producer: retain accepted occurrence-declaration clones or amend to explicit semantic-reference/use records. The comparison prefers use records; owner adoption is not recorded.
    """
    status = 'open; recommendations are not owner rulings'
    cites = Cites[TransportContract, ArchitectureComparison]

class ReceiptResults(Question):
    """
    Decide whether to adopt returned binding/use receipt handles instead of event/proof scans. Reviewer identifies an incremental path, not an accepted global engine refactor.
    """
    status = 'open; recommendations are not owner rulings'
    cites = Cites[ArchitectureComparison]

class BoundaryOutcomes(Question):
    """
    Specify typed outcomes at publication lookup and checked-result boundaries rather than diagnostic-string inference. Reviewer recommends a bounded change, not converting every scheduler result.
    """
    status = 'open; recommendations are not owner rulings'
    cites = Cites[ArchitectureReview, ArchitectureComparison]

class SurfaceStatus(Question):
    """
    Choose whether projection status always equals underlying status or reflects only eligible pending dependencies. Producer/importer/test currently disagree; the selected rule must preserve actual visibility and source behaviour.
    """
    status = 'open; recommendations are not owner rulings'
    cites = Cites[ArchitectureReview, TransportContract]

class AdmissionBySyntax(Question):
    """
    Adjudicate structural-requirement and identity-clause admission by token comparison. Some family-signature token checks are already language policy; this does not authorise equivalent checks for arbitrary clauses. Revert unsupported widening or establish a precise contract.
    """
    status = 'open; recommendations are not owner rulings'
    cites = Cites[ArchitectureReview, VariadicRules]

class PendingRoots(Question):
    """
    Settle representation and implementation of pending roots/generic dependencies. D-32 already requires them; reviewer option to narrow is a proposed scope amendment needing owner decision, not default permission.
    """
    status = 'open; recommendations are not owner rulings'
    cites = Cites[ArchitectureReview, OperatorDecisions]

class WidenedLibraryShapes(Question):
    """
    Decide each newly accepted library shape against the language and public API, then update old rejection expectations only with evidence. Do not assume old tests or current success are automatically correct.
    """
    status = 'open; recommendations are not owner rulings'
    cites = Cites[ArchitectureReview]

