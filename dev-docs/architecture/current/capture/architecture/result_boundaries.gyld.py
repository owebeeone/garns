"""Comparison recommendations retained without promoting them to owner rulings."""
from garns_state_types import Question, Finding, Claim
from garns_state_relations import Cites
from garns_state_sources_ArchitectureComparison import ArchitectureComparison
from garns_state_sources_GreenfieldProposal import GreenfieldProposal

class DemandPolicyDefinition(Question):
    """Specify check, selected analysis and publication closure/completion policies explicitly."""
    status = 'unresolved definition detail; not permission to eagerly evaluate every generic'
    known_basis = 'different drivers exist; public observation mappings and closure obligations require an explicit account'
    cites = Cites[ArchitectureComparison, GreenfieldProposal]

class ConsumerShapedFacts(Finding):
    """RelationFact.evidence and dependent_obligations retain JSON within otherwise typed checked facts."""
    classification = 'reviewer-identified boundary concern, not proof the entire checker is unsuitable'
    suggested_action = 'decide typed checked-result/report projection boundary; avoid a global engine rewrite by implication'
    implementation_status = 'not repaired by capture'
    cites = Cites[ArchitectureComparison]

class AnonymousRowPlacement(Claim):
    """Greenfield separates anonymous semantic rows from authored declarations; current code uses real synthetic Core symbols."""
    disposition = 'architectural trade-off, not a demonstrated defect or selected refactor'
    consequence = 'uniform namespace mechanisms versus Core mutation during checking; preserve row identity and actual field facts either way'
    cites = Cites[ArchitectureComparison, GreenfieldProposal]

class OwnerFieldDualUse(Finding):
    """The comparison identifies identity_owner serving identity dependency and physical ownership, then being rewritten for base-body creations."""
    classification = 'reported model concern; imported result is validated, no current defect established by this observation'
    suggested_action = 'retain the distinction in detailed design; do not authorise a field migration merely from this capture'
    cites = Cites[ArchitectureComparison]
