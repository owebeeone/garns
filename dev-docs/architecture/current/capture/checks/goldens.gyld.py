"""Snapshot comparison is one part of semantic acceptance."""
from garns_state_types import CheckSpecification
from garns_state_relations import Assesses, Cites
from garns_state_products_publication import FrozenGoldenProduct
from garns_state_products_semantic import CheckedSemanticProduct
from garns_state_sources_ArchitectureReview import ArchitectureReview
from garns_state_sources_ResolverPlan import ResolverPlan

class GoldenSemanticsCheck(CheckSpecification):
    """Review actual current-format output against preserved source and independent expectations."""
    suite = 'template_goldens and existing resolved_graph fixtures'
    required_result = '22 snapshots migrated/frozen; roots, errors, identities, sharing, logical source names and order preserved'
    execution_status = 'unmigrated; no new golden generated here'
    assesses = Assesses[FrozenGoldenProduct]
    cites = Cites[ArchitectureReview]

class LanguageParityCheck(CheckSpecification):
    """Preserve the language and public contracts, including individually authorised corrections."""
    required_result = 'native checking/report parity with requirement-based exceptions; no acceptance by token spelling unless expressly specified'
    execution_status = 'coverage incomplete; historical focused suites are not a whole-language pass'
    assesses = Assesses[CheckedSemanticProduct]
    cites = Cites[ResolverPlan, ArchitectureReview]
