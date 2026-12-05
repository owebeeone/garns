"""Separate semantic, use-provenance and publication obligations."""
from garns_state_types import CheckSpecification
from garns_state_relations import Assesses, Cites
from garns_state_products_semantic import CheckedSemanticProduct, SourceUseProduct
from garns_state_products_publication import BoundedPublicationProduct, PublishedSnapshotProduct, IdentityRoleProduct
from garns_state_sources_ArchitectureReview import ArchitectureReview
from garns_state_sources_ArchitectureComparison import ArchitectureComparison
from garns_state_sources_OperatorDecisions import OperatorDecisions
from garns_state_sources_EnumHintFinding import EnumHintFinding

class PublicationGrowthCheck(CheckSpecification):
    """Measure publication separately from resolution at the approved work bounds."""
    required_result = 'indexed/incremental publication; no unexplained growing rescans or per-use evidence expansion'
    execution_status = 'no publisher growth pass established'
    assesses = Assesses[BoundedPublicationProduct]
    cites = Cites[ArchitectureReview]

class UseProvenanceCheck(CheckSpecification):
    """Check nested per-use origins and bounded, acyclic receipt retrieval."""
    required_result = 'repeated nested Box uses share meaning, retain individual origins and formal slots, and cannot form use-link cycles'
    execution_status = 'native proof results do not establish graph publication/import acceptance'
    assesses = Assesses[SourceUseProduct]
    cites = Cites[ArchitectureReview, ArchitectureComparison]

class PendingTransportCheck(CheckSpecification):
    """Preserve the pending-root requirement rather than silently narrow it."""
    required_result = 'pending applications, symbolic bindings/inputs, origins and dependent declarations survive publication/import'
    execution_status = 'unfinished; namespace pending alone is insufficient'
    assesses = Assesses[CheckedSemanticProduct, PublishedSnapshotProduct]
    cites = Cites[OperatorDecisions, ArchitectureReview]

class SemanticBoundaryCheck(CheckSpecification):
    """Check selection context, typed outcomes and owner-aware fields at their real boundaries."""
    required_result = 'selected inheritance/shared contexts checked correctly; pending versus unsupported preserved; role owner differs from carrier'
    execution_status = 'open findings; reviewer recommendations are not adopted fixes'
    assesses = Assesses[CheckedSemanticProduct, IdentityRoleProduct]
    cites = Cites[ArchitectureReview, ArchitectureComparison]

class TypedViewContextCheck(CheckSpecification):
    """Test the saved narrow View policy and helper defining-context preservation."""
    required_result = 'direct/helper/alias-shadow controls; ordinary Query and explicit argument/default hints retain their own behavior'
    execution_status = 'required current-source verification; no new pass asserted'
    assesses = Assesses[CheckedSemanticProduct]
    cites = Cites[EnumHintFinding]
