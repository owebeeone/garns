"""Product definitions, not implementation approvals or new public APIs."""
from garns_state_types import Deliverable
from garns_state_relations import Cites, MustMeet, RequiresDefinition, Serves
from garns_state_purpose_outcomes import NativeCompletion
from garns_state_requirements_application import NativeFacts, CompleteVsPassed, Privacy
from garns_state_requirements_quality_r1 import QualityR1
from garns_state_requirements_quality_r3 import QualityR3
from garns_state_architecture_result_boundaries import DemandPolicyDefinition
from garns_state_decisions_open import BoundaryOutcomes, ReceiptResults, UseEncoding
from garns_state_sources_ArchitectureComparison import ArchitectureComparison
from garns_state_sources_GreenfieldProposal import GreenfieldProposal
from garns_state_sources_TransportContract import TransportContract

class CheckedSemanticProduct(Deliverable):
    """Authoritative checked facts consumed by reports and graph publication."""
    consumer = 'native report and publication services'
    responsible_component = 'native checker using the same scheduler Session'
    required_content = 'typed expressions, fields, types, resources, queries, requirements, attachments, obligations and completion outcomes'
    representation = 'native checked-result/fact interface; precise boundary remains a design choice'
    acceptance_meaning = 'selection context retained; no report-text inference or second semantic evaluator'
    definition_status = 'boundary outcome and demand details remain unresolved'
    acceptance_status = 'not established for the current combined source'
    mustmeet = MustMeet[NativeFacts, CompleteVsPassed, Privacy, QualityR3]
    requiresdefinition = RequiresDefinition[BoundaryOutcomes, DemandPolicyDefinition]
    serves = Serves[NativeCompletion]
    cites = Cites[ArchitectureComparison, GreenfieldProposal, TransportContract]

class SourceUseProduct(Deliverable):
    """Shared semantic identities plus distinct nested argument-use observations."""
    consumer = 'graph/public argument, binding and origin views'
    responsible_component = 'native binder and publication producer'
    required_content = 'actual/defaulted/forwarded arguments, formal associations, nested origins and retained binding receipts'
    representation = 'accepted occurrence-declaration encoding unless explicitly amended; receipt retrieval remains open'
    acceptance_meaning = 'equal semantic applications share identity while each use preserves its own nested origins'
    definition_status = 'UseEncoding and ReceiptResults are not owner-adopted amendments'
    acceptance_status = 'nonempty publication unfinished'
    mustmeet = MustMeet[NativeFacts, QualityR1]
    requiresdefinition = RequiresDefinition[UseEncoding, ReceiptResults]
    serves = Serves[NativeCompletion]
    cites = Cites[ArchitectureComparison, GreenfieldProposal, TransportContract]

class LookupOutcomeProduct(Deliverable):
    """Honest lookup outcomes transported without diagnostic-string interpretation."""
    consumer = 'graph lookup views and Python error mapping'
    responsible_component = 'scheduler publication boundary, consumed by publisher'
    required_content = 'found, absent, inaccessible, ambiguous, pending with actual dependencies, and unsupported coverage'
    representation = 'typed publication outcome; no global query-result rewrite selected'
    acceptance_meaning = 'pending and coverage gaps stay distinguishable through live and imported views'
    definition_status = 'boundary taxonomy requires disposition'
    acceptance_status = 'current mapping remains a review finding'
    mustmeet = MustMeet[NativeFacts, CompleteVsPassed, Privacy]
    requiresdefinition = RequiresDefinition[BoundaryOutcomes]
    serves = Serves[NativeCompletion]
    cites = Cites[ArchitectureComparison, TransportContract]
