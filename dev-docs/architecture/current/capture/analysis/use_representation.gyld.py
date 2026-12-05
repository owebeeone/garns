"""Compare possibilities before offering a representation recommendation."""
from garns_state_types import Alternative, Claim
from garns_state_relations import Answers, Cites, Supports
from garns_state_decisions_open import UseEncoding
from garns_state_analysis_necessity_basis import NecessityInspection, NecessityDirection
from garns_state_sources_ArchitectureComparison import ArchitectureComparison
from garns_state_sources_TransportContract import TransportContract

class OccurrenceClonePossibility(Alternative):
    """Keep canonical declarations plus duplicate declaration-shaped occurrence records."""
    benefit = 'existing importer equivalence checks and accepted wire shape can be retained'
    cost = 'metadata duplicated per use; importer must prove copies equivalent; missing producer still must be built'
    correctness_risk = 'copy drift, wrong origins/bindings, extra identity and ownership cases'
    complexity_limit = 'duplication scales with uses times copied payload; quadratic growth is not established solely by the existence of clones'
    selection_status = 'accepted contract baseline; no new adoption by this analysis'
    answers = Answers[UseEncoding]
    cites = Cites[TransportContract, NecessityInspection]

class DirectUsePossibility(Alternative):
    """Canonical semantic records plus compact use records holding reference, origin and child/formal-use associations."""
    benefit = 'one semantic payload; per-use provenance explicit; no full declaration-copy equivalence proof'
    cost = 'coordinated schema/import/view amendment; use edges still require category, cycle and argument-association validation'
    correctness_risk = 'a valid canonical link alone must not accept incompatible actual arguments or the wrong source use'
    compatibility = 'thin public views can expose the existing Declaration API without making each use a new semantic declaration'
    selection_status = 'possibility analysed; not owner selected'
    answers = Answers[UseEncoding]
    cites = Cites[ArchitectureComparison, NecessityInspection]

class UseRepresentationAnalysis(Claim):
    """Prefer direct use records: both options preserve observations, but direct references remove duplicated semantic payload and its equivalence obligation."""
    rationale = 'the clone producer is absent, so changing now avoids implementing a producer solely to preserve duplicated representation'
    recommendation_status = 'reasoned recommendation, not owner ruling or implementation authority'
    required_definition = 'exact use identity, formal/actual associations, contextual role links and pending observations'
    acceptance = 'repeated nested Box uses; equal actuals in distinct slots; defaults/forwarding; malformed canonical/use mismatches; live/import identity'
    limitation = 'no measured line saving or current-source acceptance pass; retain contextual-field validation, not just canonical links'
    supports = Supports[DirectUsePossibility]
    cites = Cites[NecessityInspection, NecessityDirection, ArchitectureComparison]
