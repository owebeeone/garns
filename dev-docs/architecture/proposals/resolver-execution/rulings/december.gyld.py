"""December 12 decisions on two questions in the pinned resolver execution proposal."""
from gyld import Component, Relation, OneOrMore, role, model, use
from execution_concepts import Record, Question, Source, Cites
from execution_baseline import CapturedState, Design, Quality, PhaseZero
from execution_decisions import DependenceUnit, Diagnostics

class Decision(Record):
    """A scoped resolution. Authority for each choice is attributed below."""

class Resolves(Relation):
    targets = role(Question, cardinality=OneOrMore)

class OwnerReview(Source):
    """Attributed voice review on 2026-12-12. No independently exported transcript."""
    proposal_snapshot = '46b8e9a2838478ced68105974b58240d5d2dc3fb39c0e3241d4a18cd374154cc'
    direction = 'The owner confirmed DR-2, accepted the diagnostic recommendation and delegated the detailed comparison and public presentation choices.'
    audience = 'The owner expects LLMs to be the most frequent tool users.'
    limit = 'Resolves only these questions. Phase 1 authorisation, staffing, integration method and implementation remain separate.'

class DependencyAtom(Decision):
    """DR-2. Track the precise input and the property that mattered."""
    status = 'owner reconfirmed'
    unit = '(InputPath, Facet)'
    facets = 'Value, Kind, Type, Validity, Shape, Member'
    reason = 'An element path distinguishes pack members. Shape distinguishes a length dependency from a value change. A candidate input cannot erase a length contradiction between fixed packs.'
    evidence_due = 'Steps 1.2a–c still need the laws, projection and classification examples, zip masks and cost checks.'
    resolves = Resolves[DependenceUnit]
    cites = Cites[OwnerReview, CapturedState, Design]

class DiagnosticCompatibility(Decision):
    """DR-8. Use one compatibility rule across resolver comparison and public diagnostics."""
    status = 'owner accepted the recommendation, details chosen under delegated judgement'
    contract = 'Preserve code, file, line, column and ordered related locations, including multiplicity. Preserve diagnostic emission order and deterministic output.'
    wording = 'Record and display meaningful messages. Allow wording improvements between versions. Exclude exact wording from equality. Keep the existing public fields and call shapes.'
    scope = 'Amend only R6 exact message wording for this redesign. R5 determinism still applies within a version. No permission to hide, move, reorder or reclassify errors.'
    consumer = 'LLMs should use structured codes and locations for matching and navigation. Give concise, actionable explanations in the message. Avoid requiring consumers to parse prose.'
    rationale = 'A moved source anchor changes where users navigate. Clearer prose should not break otherwise equivalent results. Retaining note order preserves the existing comparison and avoids an extra normalisation rule.'
    basis = 'Revision four §3.3 and §2.11. At af2e6a4324f7d8d5a6394a643b5a5f6085ef6337 native/cases/src/compare.rs same_diagnostic compares ordered related positions and ignores message text. This observation covers the comparator only.'
    evidence_due = 'At 1.1 map affected cases. At 4.19 and 5.4 check wording-only variation, changed codes, moved or reordered locations and stable public output. Retain raw differences and apply the existing review procedure.'
    resolves = Resolves[Diagnostics]
    cites = Cites[OwnerReview, Design, Quality]

@model
class DecemberReview(Component):
    """Read these decisions with the original questions. The proposal remains unapproved."""
    review = use(OwnerReview)
    state = use(CapturedState)
    design = use(Design)
    quality = use(Quality)
    exit_evidence = use(PhaseZero)
    unit_question = use(DependenceUnit)
    diagnostics_question = use(Diagnostics)
    dependence = use(DependencyAtom)
    diagnostics = use(DiagnosticCompatibility)
