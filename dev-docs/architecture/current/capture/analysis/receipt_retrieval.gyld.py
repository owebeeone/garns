"""Separate the need for receipts from competing ways to retrieve them."""
from garns_state_types import Alternative, Claim
from garns_state_relations import Answers, Cites, Supports
from garns_state_decisions_open import ReceiptResults
from garns_state_analysis_necessity_basis import NecessityInspection
from garns_state_sources_ArchitectureComparison import ArchitectureComparison

class IndexedReceiptPossibility(Alternative):
    """Keep retained frames and add exact indexes keyed by existing occurrence/parent handles."""
    benefit = 'removes whole-event/proof searches while preserving the current task/result interface'
    cost = 'index storage and insertion invariants; child associations must be recorded at the actual bind operation'
    correctness_risk = 'semantic identity cannot replace occurrence identity; ambiguous matches must not become first-match choices'
    selection_status = 'possibility, not verified implementation'
    answers = Answers[ReceiptResults]
    cites = Cites[NecessityInspection, ArchitectureComparison]

class ReturnedReceiptPossibility(Alternative):
    """Pass an explicit receipt handle through occurrence-sensitive binding/application results."""
    benefit = 'association is explicit at the producing operation; avoids later search and reconstruction'
    cost = 'thread handles through affected result carriers and forwarding paths'
    correctness_risk = 'a shared semantic result must not carry one caller receipt into another occurrence; split meaning from use context'
    selection_status = 'possibility; no global result-type change selected'
    answers = Answers[ReceiptResults]
    cites = Cites[NecessityInspection, ArchitectureComparison]

class ReceiptRetrievalAnalysis(Claim):
    """Prefer explicit occurrence-bound receipt handles where operations already know them; use indexed storage behind handles rather than scanning history."""
    rationale = 'neither returning a handle nor adding an index alone is sufficient: the actual occurrence association is the correctness invariant'
    recommendation_status = 'design direction, with carrier-by-carrier analysis still needed; not an approved refactor'
    excluded = 'adding caller context to canonical scheduler keys or returning a single caller receipt from a shared producer'
    acceptance = 'repeat callers share meaning but not origins; cached defaults/forwarding; both query orders; bounded work and acyclic use links'
    supports = Supports[ReturnedReceiptPossibility, IndexedReceiptPossibility]
    cites = Cites[NecessityInspection, ArchitectureComparison]
