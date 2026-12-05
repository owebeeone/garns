"""Known source-backed details omitted from the original current-state subjects."""
from garns_state_types import Finding, Observation
from garns_state_relations import Cites, Affects
from garns_state_sources_EnumHintFinding import EnumHintFinding
from garns_state_sources_GreenfieldProposal import GreenfieldProposal
from garns_state_products_semantic import CheckedSemanticProduct
from garns_state_products_consumers import PythonConsumerProduct

class TypedViewEnumContext(Finding):
    """The saved finding reports direct View enum-hint/reference-lowering inconsistency and helper rebinding under lexical shadowing."""
    evidence_status = 'reported synthetic reference probes; not rerun by this capture'
    authority_status = 'source reports lane-owner authorization; no independent project-owner ruling inferred'
    native_policy = 'disable only implicit comparison hints for direct typed View expressions; retain helper defining-context references'
    exclusions = 'explicit argument/default hints and ordinary Query behavior unchanged; Python reference remains read-only'
    impact = 'native policy/parity must be tested explicitly; the reference defect does not block the native route'
    acceptance_status = 'current integrated direct/helper/alias-shadow tests not established by this capture'
    affects = Affects[CheckedSemanticProduct]
    cites = Cites[EnumHintFinding]

class ReportedGetterIntegration(Observation):
    """The saved greenfield distance analysis lists Python list and raw-string getter integration among unfinished items."""
    method = 'attributed saved assessment, not fresh source verification'
    impact = 'include actual public value observations in native acceptance; do not assert a new confirmed defect from this note alone'
    status = 'current combined-tree verification remains unknown'
    affects = Affects[PythonConsumerProduct]
    cites = Cites[GreenfieldProposal]
