"""A missing work responsibility from the comparison, still proposed rather than authorised."""
from garns_state_types import WorkPackage
from garns_state_relations import Cites, Produces, RequiresDecision, Serves, RequiredCheck
from garns_state_decisions_open import BoundaryOutcomes
from garns_state_architecture_result_boundaries import DemandPolicyDefinition
from garns_state_products_semantic import CheckedSemanticProduct
from garns_state_checks_semantic import SemanticBoundaryCheck
from garns_state_checks_goldens import LanguageParityCheck
from garns_state_purpose_outcomes import NativeCompletion
from garns_state_sources_ArchitectureComparison import ArchitectureComparison

class CheckedResultBoundary(WorkPackage):
    """Specify the per-declaration checked-result boundary and demand/completion policy alongside publication lookup outcomes."""
    status = 'proposed work captured from comparison; no new source implementation authorised'
    boundary = 'typed native checked results and report projection; no universal scheduler result-type replacement'
    effort = 'unknown; no schedule implied'
    produces = Produces[CheckedSemanticProduct]
    requiresdecision = RequiresDecision[BoundaryOutcomes, DemandPolicyDefinition]
    requiredcheck = RequiredCheck[SemanticBoundaryCheck, LanguageParityCheck]
    serves = Serves[NativeCompletion]
    cites = Cites[ArchitectureComparison]
