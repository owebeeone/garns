"""GARNS use-of-Gyld capture, revision 1.

Authoritative authored account for this phase-one capture practice under OwnerAdoption.
Sources are evidence, not competing accounts to silently edit. No actual GARNS inventory
is asserted. Read CapturePurpose, OwnerAdoption and CaptureLimitations first.
"""
from gyld import Component, model, use
from garns_concepts import (
    SourceArtifact,
    Outcome,
    WorkPackage,
    Deliverable,
    Requirement,
    ConceptDefinition,
    CaptureDimension,
    Refinement,
    Question,
    Alternative,
    Ruling,
    CheckSpecification,
    Scenario,
    Finding,
    Cites,
    Serves,
    Produces,
    MustMeet,
    RequiresDefinition,
    UsesConcept,
    Refines,
    Offers,
    Decides,
    Selects,
    Adopts,
    Illustrates,
    Constrains,
)

class OriginalProposal(SourceArtifact):
    'Original reviewed proposal; historical source, not current capture policy.'
    path = '/Volumes/projects/limbo/gyld-wz/dev-docs/GarnsDecisionSupportCapture-PROPOSAL.md'
    sha256 = '71831297f782521f782bcfe8e0832288bb0f6829d630f2d838f3ea8ca98a52c3'
    byte_count = 18708
    source_kind = 'external document; reference only'

class FirstReview(SourceArtifact):
    'Independent review of the original 122-line proposal; recommendations are not adoption by themselves.'
    path = '/Volumes/projects/limbo/gyld-wz/dev-docs/GarnsDecisionSupportCapture-PROPOSAL-REVIEW-F51.md'
    sha256 = 'cc11dda795d81d61eb8aa9b3aa77fe557e325ecfa6c933b47a3e16c453a2b58b'
    byte_count = 21173
    source_kind = 'external document; reference only'

class FinalProposal(SourceArtifact):
    'Revised proposal, including definition readiness. Its separate-pilot wording is superseded by the owner clarification captured below.'
    path = '/Volumes/projects/limbo/gyld-wz/dev-docs/GarnsDecisionSupportCapture-FINAL-PROPOSAL.md'
    sha256 = '2014ec5c0a791c4766f4f7632589d33b4cb4bbba778b2eed71b576b8aa7de6fa'
    byte_count = 26444
    source_kind = 'external document; reference only'

class ReasoningDocument(SourceArtifact):
    'Companion reasoning: Gyld-authoritative capture including narrative; document generation as projection. Its bounded-scenario wording is interpreted under the owner clarification.'
    path = '/Volumes/projects/limbo/gyld-wz/dev-docs/GarnsDecisionSupportCapture-REASONING.md'
    sha256 = '76d71f03f61f6013e7645b8ce649de0afc6f630877b147cf14606b6d34de8833'
    byte_count = 20375
    source_kind = 'external document; reference only'

class ReviewerFollowup(SourceArtifact):
    'Owner supplied the reviewer’s follow-up comments in this conversation. They support definition readiness as an authoring protocol, content pins, evidence refresh, deferring scope automation, unknown fixtures and a clearer concept mapping. This is an attributed summary, not a verbatim or content-pinned transcript.'
    source_kind = 'owner-supplied reviewer comments'
    pin_status = 'original conversation not independently exported'
    date = '2026-11-03'

class OwnerDirection(SourceArtifact):
    'The owner explicitly authorised capturing the Gyld concepts for GARNS, rationale documents, governing requirements and adopted reviewer additions. The owner clarified that real GARNS development is the trial, and limited this delivery to the first phase before actual GARNS situation/requirements capture.'
    source_kind = 'owner instruction in this conversation'
    date = '2026-11-03'

class GyldFoundations(SourceArtifact):
    'Existing class-based capture, source pins, immutable snapshots, typed relations, query inspection and evaluation are foundations. Authored concepts and rule specifications do not add kernel types or execute new checks.'
    path = '/Volumes/projects/limbo/gyld-wz/gyld'
    inspection_basis = 'local authoring/query/evaluation source and example vocabulary; no new tool implementation'
    cites = Cites[ReasoningDocument, FirstReview]

class CapturePurpose(Outcome):
    'Make consequential choices, missing prerequisites and unsupported completion claims visible before committing further GARNS effort. Preserve rationale so later agents do not repeatedly reconstruct it from prose. Effectiveness remains to be observed, not asserted.'
    cites = Cites[FinalProposal, ReasoningDocument, OwnerDirection]

class PhaseOne(WorkPackage):
    'Capture the practice itself: why Gyld is being used, what must be captured, how concepts help decisions, provenance, adoption and limitations. Do not capture the full GARNS semantic architecture, current code state, backlog or retrospective requirements in this phase.'
    status = 'this delivery'
    excluded = 'production changes; Gyld core changes; automation implementation; broader GARNS capture; commits and pushes'
    produces = Produces[CaptureDeliverable]
    cites = Cites[OwnerDirection]

class CaptureDeliverable(Deliverable):
    'An inspectable, inert Gyld declaration with typed links and explanatory narrative, source content pins, annotations, a mechanically validated snapshot and a reproducible validation command. Success means faithful capture and structural validity, not proof that warnings prevent failure.'
    consumer = 'owner and independent reviewer'
    representation = 'gyld.authoring.v1 declarations and supplied annotations'
    serves = Serves[CapturePurpose]
    mustmeet = MustMeet[AuthoritativeCapture, PreserveNarrative, ExplicitPrerequisites, QualifiedEvidence, Provenance, PreserveReviews, ScopeBoundary, NoSidePilot, HonestMechanics]
    requiresdefinition = RequiresDefinition[VocabularyQuestion]

class AuthoritativeCapture(Requirement):
    'Gyld SHALL hold the adopted authored account of this capture practice, including decision-relevant rationale. Generated documents SHALL be views, not independently edited competing authorities. Existing source proposals/reviews remain preserved evidence.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[ReasoningDocument]

class PreserveNarrative(Requirement):
    'The capture SHALL retain why, alternatives, assumptions and consequences alongside explicit typed links. Facts needed by a mechanical check SHALL not exist only in free narrative.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[ReasoningDocument]

class ExplicitPrerequisites(Requirement):
    'A deliverable SHALL identify consumer, purpose, required semantic content, representation/interface and acceptance meaning, plus material unanswered definition questions. Definition, implementation and completion prerequisites SHALL remain distinct.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[FinalProposal]

class QualifiedEvidence(Requirement):
    'Requirements, target assertions, observations and derived conclusions SHALL be distinct. Evidence SHALL state claim, scope, source identity, context and limitations. Unknown SHALL not become pass, false or zero.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[FinalProposal]

class Provenance(Requirement):
    'Adopted additions SHALL retain their reviewer or owner source. A reviewer recommendation SHALL not itself be recorded as an owner ruling.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[OwnerDirection]

class PreserveReviews(Requirement):
    'Reviewed content SHALL remain identifiable and unchanged. Later changes SHALL use a new revision or superseding ruling rather than redirect an old review to changed material.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[ReasoningDocument]

class ScopeBoundary(Requirement):
    'This phase SHALL capture only the use-of-Gyld practice and its requirements, rationale, vocabulary and adoption. Actual GARNS situation, full requirements and retrospective capture are a subsequent phase requiring continuation.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[OwnerDirection]

class NoSidePilot(Requirement):
    'The ongoing GARNS development SHALL be the trial. No separate miniature pilot or prior proof-of-utility project is required. Observe usefulness and limitations during the real work.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[OwnerDirection]

class HonestMechanics(Requirement):
    'Structural capture validation SHALL not be represented as requirement satisfaction, semantic completeness or executable early-warning support. Missing required tool capability SHALL remain explicit.'
    normative_force = 'shall'
    adoption = 'owner-authorised capture practice; conformance requires evidence'
    cites = Cites[ReasoningDocument]

class PurposeConcept(ConceptDefinition):
    'Consumers, outcomes, scenarios, constraints, failure cases and authority. Makes success and applicability explicit.'
    label = 'Purpose'
    proposal_id = 'C01'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class RequirementConcept(ConceptDefinition):
    'Obligations and acceptance with source, context and conflicts; not a mutable satisfaction flag.'
    label = 'Requirement and constraint'
    proposal_id = 'C02'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class MeaningConcept(ConceptDefinition):
    'Entity distinctions, permitted relationships and counterexamples, linked to a responsible contract rather than a duplicated authority field.'
    label = 'Semantic meaning and invariant'
    proposal_id = 'C03'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class ContractConcept(ConceptDefinition):
    'Authority, state owner, inputs/outputs, preconditions and completion/failure semantics. Allocation alone cannot establish valid invocation.'
    label = 'Responsibility and contract'
    proposal_id = 'C04'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class DecisionConcept(ConceptDefinition):
    'Questions, alternatives, assumptions, rationale, consequences, authority, status and reopening conditions.'
    label = 'Decision space'
    proposal_id = 'C05'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class EvidenceConcept(ConceptDefinition):
    'Scoped observations and evidence; separate statement, inspected source, exclusions and projection into an evaluator gate.'
    label = 'Claims and observations'
    proposal_id = 'C06'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class FindingConcept(ConceptDefinition):
    'Author observations, hypotheses and risks; derive missing-allocation/evidence results rather than duplicate status facts.'
    label = 'Findings and uncertainty'
    proposal_id = 'C07'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class DeliverableConcept(ConceptDefinition):
    'Required information/representation, consumer, definition questions, actual prerequisites, authorised boundary, work ownership and acceptance.'
    label = 'Deliverable and work'
    proposal_id = 'C08'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class ImpactConcept(ConceptDefinition):
    'Affected contracts, consumers and evidence, with known/estimated/unknown effort. Recheck actual decision premises, not every obstacle.'
    label = 'Change impact and effort'
    proposal_id = 'C09'
    definition_status = 'adopted capture vocabulary; not a kernel primitive'
    cites = Cites[FinalProposal, ReasoningDocument]

class PurposeDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Purpose'
    usesconcept = UsesConcept[PurposeConcept, RequirementConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class DeliverableDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Deliverables'
    usesconcept = UsesConcept[DeliverableConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class MeaningDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Semantic meaning'
    usesconcept = UsesConcept[MeaningConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class ArchitectureDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Architecture'
    usesconcept = UsesConcept[ContractConcept, MeaningConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class DecisionDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Decisions'
    usesconcept = UsesConcept[DecisionConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class ObservationDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Observations'
    usesconcept = UsesConcept[EvidenceConcept, FindingConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class AssuranceDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Assurance'
    usesconcept = UsesConcept[RequirementConcept, EvidenceConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class DeliveryDimension(CaptureDimension):
    'A view over shared concepts, not a second ontology or a mandatory separate file.'
    label = 'Delivery'
    usesconcept = UsesConcept[DeliverableConcept, ImpactConcept, FindingConcept]
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class DefinitionProtocol(Refinement):
    'Ask the definition questions when requesting the deliverable; the thin check tests recorded answers/questions, not semantic adequacy. This builds on the owner’s golden example and the author’s R00; the reviewer sharpened the protocol/check distinction.'
    label = 'Definition readiness'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[FinalProposal, ReviewerFollowup, OwnerDirection]
    refines = Refines[ExplicitPrerequisites]

class SharedAuthority(Refinement):
    'Link invariants to their responsible contract rather than duplicate owner fields.'
    label = 'Single authority relationship'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[FirstReview]
    refines = Refines[ContractConcept, MeaningConcept]

class DerivedGaps(Refinement):
    'Compute missing allocation/evidence from source records; retain authored findings for observations, hypotheses and risks.'
    label = 'Derived readiness gaps'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[FirstReview]
    refines = Refines[FindingConcept]

class ContractPreconditions(Refinement):
    'Correct responsibility allocation alone does not ensure an operation is invoked with the context it requires.'
    label = 'Capture invocation preconditions'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[FirstReview, FinalProposal]
    refines = Refines[ContractConcept]

class VocabularyNotKernel(Refinement):
    'Distinguish authored concept definitions and example hosts from built-in kernel semantics and general runnable checks.'
    label = 'Authored vocabulary distinction'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[FirstReview]
    refines = Refines[HonestMechanics]

class PinnedRegister(Refinement):
    'Use content-pinned referenced documents/passages as appropriate. A changed pin triggers reassessment, not automatic proof that a semantic premise is false. Measure re-pinning burden.'
    label = 'Content-pinned sources'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[FirstReview, ReviewerFollowup]
    refines = Refines[QualifiedEvidence, PreserveReviews]

class RefreshEvidence(Refinement):
    'Prefer rerunning relevant checks at an identified source snapshot when cheaper and more trustworthy than an impact argument. The reported sub-minute Rust suites do not establish the cost of wheel builds or end-to-end acceptance.'
    label = 'Refresh bounded evidence'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[ReviewerFollowup]
    refines = Refines[QualifiedEvidence, ImpactConcept]

class DeferScopeAutomation(Refinement):
    'Scope expansion remains a required human decision-brief check until proposed changes and authorised boundaries have sufficient structured representation.'
    label = 'Scope checklist before automation'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[ReviewerFollowup]
    refines = Refines[ScopeBoundary]

class UnknownFixtures(Refinement):
    'Definition protocol: defined deliverable with unknown consumer reports unknown, not established rejection. Boundary checks: an incomplete responsibility model cannot establish conformance.'
    label = 'Explicit unknown and completeness cases'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[ReviewerFollowup]
    refines = Refines[QualifiedEvidence, HonestMechanics]

class LayerMapping(Refinement):
    'Relate the eight dimensions to the nine concept groups explicitly, without requiring readers to infer the join.'
    label = 'Map capture views to concepts'
    status = 'adopted into this capture practice; automation not asserted'
    cites = Cites[ReviewerFollowup]
    refines = Refines[PurposeDimension, DeliverableDimension, MeaningDimension, ArchitectureDimension, DecisionDimension, ObservationDimension, AssuranceDimension, DeliveryDimension]

class AdoptPracticeQuestion(Question):
    'Should this capture contract and reviewer refinements govern how we capture the use of Gyld for GARNS?'
    status = 'answered by owner'
    offers = Offers[AdoptPractice]
    cites = Cites[OwnerDirection]

class AdoptPractice(Alternative):
    'Adopt the final proposal with the attributed reviewer refinements and owner corrections encoded here. Ongoing GARNS work is the trial; preserve source evidence; no implicit authority to expand scope.'
    cites = Cites[FinalProposal, ReasoningDocument, FirstReview, ReviewerFollowup, OwnerDirection]

class OwnerAdoption(Ruling):
    'The owner explicitly instructed capture of the concepts, rationale and governing requirements, including reviewer-origin additions, and said that we are adopting them. This records adoption of capture practices, not independent validation or implementation of proposed automation.'
    principal = 'project owner'
    date = '2026-11-03'
    status = 'adopted practice'
    decides = Decides[AdoptPracticeQuestion]
    selects = Selects[AdoptPractice]
    adopts = Adopts[DefinitionProtocol, SharedAuthority, DerivedGaps, ContractPreconditions, VocabularyNotKernel, PinnedRegister, RefreshEvidence, DeferScopeAutomation, UnknownFixtures, LayerMapping]
    mustmeet = MustMeet[AuthoritativeCapture, PreserveNarrative, ExplicitPrerequisites, QualifiedEvidence, Provenance, PreserveReviews, ScopeBoundary, NoSidePilot, HonestMechanics]
    cites = Cites[OwnerDirection]

class VocabularyQuestion(Question):
    'Can the needed concepts, narratives and explicit relations be represented and structurally validated through the existing restricted Gyld authoring route?'
    status = 'requires structural validation evidence; no semantic completeness inference'
    cites = Cites[GyldFoundations]
    usesconcept = UsesConcept[PurposeConcept, RequirementConcept, MeaningConcept, ContractConcept, DecisionConcept, EvidenceConcept, FindingConcept, DeliverableConcept, ImpactConcept]

class WarningsQuestion(Question):
    'Which defined warning specifications can actually be executed with existing hosts, and which need separately scoped implementation?'
    status = 'open; not resolved by this phase'
    cites = Cites[GyldFoundations, ReasoningDocument]

class R00Definition(CheckSpecification):
    'For each requested deliverable, ask purpose/consumer, semantic content, representation and acceptance meaning. Record unanswered material questions. Missing required definition warns that dependent construction is not ready; an unknown consumer produces unknown readiness. Limited exploratory outputs with explicit claims are valid.'
    rule_id = 'R00'
    execution_status = 'authoring protocol with proposed thin check'
    coverage_status = 'specified, not run'
    refines = Refines[DefinitionProtocol]
    cites = Cites[FinalProposal, ReviewerFollowup]

class R01Readiness(CheckSpecification):
    'Against a declared coverage scope, identify required obligations missing an owner, package or applicable acceptance evidence. No complete-scope claim means unknown coverage.'
    rule_id = 'R01'
    execution_status = 'rule specification, not executed'
    coverage_status = 'specified, not run'
    refines = Refines[DerivedGaps]
    cites = Cites[FinalProposal, ReviewerFollowup]

class R02Evidence(CheckSpecification):
    'Compare the exact readiness claim with the evidence scope, context and pins. Scheduler growth evidence does not establish publication growth or consumer acceptance. Do not infer coverage from similar names.'
    rule_id = 'R02'
    execution_status = 'rule specification, not executed'
    coverage_status = 'specified, not run'
    refines = Refines[RefreshEvidence]
    cites = Cites[FinalProposal, ReviewerFollowup]

class R03Prerequisites(CheckSpecification):
    'Identify unresolved actual prerequisite decisions and conflicting declared write ownership. Do not invent dependencies between unfinished tasks or block independent preparation behind stable contracts.'
    rule_id = 'R03'
    execution_status = 'rule specification, not executed'
    coverage_status = 'specified, not run'
    refines = Refines[ContractPreconditions]
    cites = Cites[FinalProposal, ReviewerFollowup]

class R04Scope(CheckSpecification):
    'Compare proposed effects with the owner-authorised boundary. Do not describe this as a runnable graph rule until changes/boundaries have adequate structured records.'
    rule_id = 'R04'
    execution_status = 'manual decision-brief checklist; automation deferred'
    coverage_status = 'specified, not run'
    refines = Refines[DeferScopeAutomation]
    cites = Cites[FinalProposal, ReviewerFollowup]

class R05Premises(CheckSpecification):
    'Reopen when evidence challenges decision rationale or a stated reopening condition. A migration implementation defect alone does not refute a one-format decision.'
    rule_id = 'R05'
    execution_status = 'rule specification, not executed'
    coverage_status = 'specified, not run'
    refines = Refines[PinnedRegister]
    cites = Cites[FinalProposal, ReviewerFollowup]

class R06Boundary(CheckSpecification):
    'Look for contradictory authority, dependency assertions or invocations violating recorded preconditions. Unknown code correspondence or incomplete responsibility coverage cannot establish conformance.'
    rule_id = 'R06'
    execution_status = 'rule specification, not executed'
    coverage_status = 'specified, not run'
    refines = Refines[UnknownFixtures]
    cites = Cites[FinalProposal, ReviewerFollowup]

class GoldenExample(Scenario):
    'Retrospective illustration, not a current GARNS inventory: requesting graph goldens implied defining the semantic product, information preserved, representation and assertions. The earlier representation existed while the required semantic product was insufficiently defined. Asking those questions could expose definition work without predicting later defects.'
    evidence_status = 'logical illustration; prevention effectiveness unmeasured'
    illustrates = Illustrates[R00Definition, ExplicitPrerequisites]
    cites = Cites[FinalProposal, ReviewerFollowup]

class DecisionBrief(Deliverable):
    'For a substantial proposed change, expose the affected outcome, options, assumptions, evidence/unknowns, contract effects, authorised scope and smallest discriminating next action. Scope expansion is a human check. Do not silently repair or weaken requirements.'
    status = 'practice specification, not generated output recipe'
    mustmeet = MustMeet[ScopeBoundary, QualifiedEvidence]
    usesconcept = UsesConcept[PurposeConcept, DecisionConcept, EvidenceConcept, ImpactConcept]
    cites = Cites[FinalProposal, ReviewerFollowup]

class CaptureLimitations(Finding):
    'A valid graph cannot discover every omitted requirement or judge all semantic adequacy. These first-phase records do not assert actual GARNS readiness, execute warning rules, supply document-generation recipes, or prove saved declarations are the best vocabulary.'
    classification = 'known limitations'
    cites = Cites[ReasoningDocument, FirstReview]
    constrains = Constrains[CapturePurpose, CaptureDeliverable]

class OutcomeType(ConceptDefinition):
    'Desired consumer result and a scoped path with inputs, failure cases and context.'
    label = 'Outcome and Scenario'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, FirstReview]

class OutputContractType(ConceptDefinition):
    'Purpose, required content/representation, consumers and unresolved definition questions; independent contract only when separately referenced/versioned.'
    label = 'Deliverable and OutputContract'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class PreconditionType(ConceptDefinition):
    'Qualified obligations on operation invocation or permitted relationships, linked to the responsible contract and counterexamples.'
    label = 'Precondition and Invariant'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, FirstReview]

class AssumptionType(ConceptDefinition):
    'A contextual proposition with basis, uncertainty and consequences if false; link decisions and claims that rely on it.'
    label = 'Assumption'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument]

class RationaleType(ConceptDefinition):
    'Keep narrative; separate entities only for independent references, conditions or reuse. Do not turn every sentence into a node.'
    label = 'Rationale and Consequence'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument]

class ClaimType(ConceptDefinition):
    'Keep exact assertion distinct from evidence and evaluator gates; any gate mapping must preserve the claim meaning.'
    label = 'Claim and AcceptanceCondition'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, FirstReview]

class ObservationType(ConceptDefinition):
    'Authored observations retain inspected scope, exclusions, content pins and limitations; evaluator evidence is a scoped projection.'
    label = 'EvidenceObservation and SourceArtifact'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, FirstReview]

class WorkPackageType(ConceptDefinition):
    'Produces, DependsOnDecision, RequiresDefinition, RequiresCapability and ChangesContract distinguish actual prerequisite kinds.'
    label = 'WorkPackage and prerequisite relations'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, FirstReview]

class FindingType(ConceptDefinition):
    'Authored defect, hypothesis or risk; derive missing evidence/allocation rather than author competing conclusions.'
    label = 'Finding'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, FirstReview]

class ImpactAssessmentType(ConceptDefinition):
    'Qualified account of affected facts/scopes and context; known/unknown costs remain explicit. Prefer cheap relevant reruns to unjustified semantic impact claims.'
    label = 'ImpactAssessment'
    status = 'adopted concept meaning; exact separate class/property/relation encoding remains open'
    cites = Cites[ReasoningDocument, ReviewerFollowup]

class AdoptVocabularyQuestion(Question):
    'Adopt these vocabulary meanings for the GARNS capture without claiming all candidate names are approved kernel APIs?'
    status = 'answered by owner instruction'
    offers = Offers[AdoptVocabularyAlternative]
    cites = Cites[OwnerDirection]

class AdoptVocabularyAlternative(Alternative):
    'Use the stated meanings as capture guidance. Choose class/property/relation form through the actual authoring route; retain explicit capability gaps instead of weakening meaning.'
    cites = Cites[ReasoningDocument, OwnerDirection]

class VocabularyAdoption(Ruling):
    'The owner instructed capture and adoption of the proposed concepts and reviewer-origin additions. Adopt their meanings for this practice; do not imply that every candidate is a separate runtime or kernel type.'
    principal = 'project owner'
    date = '2026-11-03'
    decides = Decides[AdoptVocabularyQuestion]
    selects = Selects[AdoptVocabularyAlternative]
    usesconcept = UsesConcept[OutcomeType, OutputContractType, PreconditionType, AssumptionType, RationaleType, ClaimType, ObservationType, WorkPackageType, FindingType, ImpactAssessmentType]
    cites = Cites[OwnerDirection, ReasoningDocument, FirstReview, ReviewerFollowup]

@model
class GarnsCapturePractice(Component):
    """Phase-one practice, rationale, requirements, provenance and adoption."""
    originalproposal = use(OriginalProposal)
    firstreview = use(FirstReview)
    finalproposal = use(FinalProposal)
    reasoningdocument = use(ReasoningDocument)
    reviewerfollowup = use(ReviewerFollowup)
    ownerdirection = use(OwnerDirection)
    gyldfoundations = use(GyldFoundations)
    capturepurpose = use(CapturePurpose)
    phaseone = use(PhaseOne)
    capturedeliverable = use(CaptureDeliverable)
    authoritativecapture = use(AuthoritativeCapture)
    preservenarrative = use(PreserveNarrative)
    explicitprerequisites = use(ExplicitPrerequisites)
    qualifiedevidence = use(QualifiedEvidence)
    provenance = use(Provenance)
    preservereviews = use(PreserveReviews)
    scopeboundary = use(ScopeBoundary)
    nosidepilot = use(NoSidePilot)
    honestmechanics = use(HonestMechanics)
    purposeconcept = use(PurposeConcept)
    requirementconcept = use(RequirementConcept)
    meaningconcept = use(MeaningConcept)
    contractconcept = use(ContractConcept)
    decisionconcept = use(DecisionConcept)
    evidenceconcept = use(EvidenceConcept)
    findingconcept = use(FindingConcept)
    deliverableconcept = use(DeliverableConcept)
    impactconcept = use(ImpactConcept)
    purposedimension = use(PurposeDimension)
    deliverabledimension = use(DeliverableDimension)
    meaningdimension = use(MeaningDimension)
    architecturedimension = use(ArchitectureDimension)
    decisiondimension = use(DecisionDimension)
    observationdimension = use(ObservationDimension)
    assurancedimension = use(AssuranceDimension)
    deliverydimension = use(DeliveryDimension)
    definitionprotocol = use(DefinitionProtocol)
    sharedauthority = use(SharedAuthority)
    derivedgaps = use(DerivedGaps)
    contractpreconditions = use(ContractPreconditions)
    vocabularynotkernel = use(VocabularyNotKernel)
    pinnedregister = use(PinnedRegister)
    refreshevidence = use(RefreshEvidence)
    deferscopeautomation = use(DeferScopeAutomation)
    unknownfixtures = use(UnknownFixtures)
    layermapping = use(LayerMapping)
    adoptpracticequestion = use(AdoptPracticeQuestion)
    adoptpractice = use(AdoptPractice)
    owneradoption = use(OwnerAdoption)
    vocabularyquestion = use(VocabularyQuestion)
    warningsquestion = use(WarningsQuestion)
    r00definition = use(R00Definition)
    r01readiness = use(R01Readiness)
    r02evidence = use(R02Evidence)
    r03prerequisites = use(R03Prerequisites)
    r04scope = use(R04Scope)
    r05premises = use(R05Premises)
    r06boundary = use(R06Boundary)
    goldenexample = use(GoldenExample)
    decisionbrief = use(DecisionBrief)
    capturelimitations = use(CaptureLimitations)
    outcometype = use(OutcomeType)
    outputcontracttype = use(OutputContractType)
    preconditiontype = use(PreconditionType)
    assumptiontype = use(AssumptionType)
    rationaletype = use(RationaleType)
    claimtype = use(ClaimType)
    observationtype = use(ObservationType)
    workpackagetype = use(WorkPackageType)
    findingtype = use(FindingType)
    impactassessmenttype = use(ImpactAssessmentType)
    adoptvocabularyquestion = use(AdoptVocabularyQuestion)
    adoptvocabularyalternative = use(AdoptVocabularyAlternative)
    vocabularyadoption = use(VocabularyAdoption)
