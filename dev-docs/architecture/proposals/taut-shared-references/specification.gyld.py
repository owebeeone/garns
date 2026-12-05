from gyld import Component, model, use
from graph_spec_identity import SharedReferenceSpecification
from graph_spec_authority import OwnerDirection, SpecificationStatus, InspectedBaseline, StandardsEvidence
from graph_spec_semantics import ReferenceTypes, GraphOwnership, TraversalAndIdentity
from graph_spec_wire import CborProfile, JsonProfile, JsonLdAlternative, IllustrativeDiamond
from graph_spec_bindings import LanguageContract, TargetRepresentations, ApiAndCollectionDecisions
from graph_spec_integrity import DecodeAndAdmission, ComplexityContract, CompatibilityAndScope
from graph_spec_acceptance import CrossLanguageAcceptance, DeliveryAndReviewGates
@model
class TautSharedReferences(Component):
    specification = use(SharedReferenceSpecification)
    authority_ownerdirection = use(OwnerDirection)
    authority_specificationstatus = use(SpecificationStatus)
    authority_inspectedbaseline = use(InspectedBaseline)
    authority_standardsevidence = use(StandardsEvidence)
    semantics_referencetypes = use(ReferenceTypes)
    semantics_graphownership = use(GraphOwnership)
    semantics_traversalandidentity = use(TraversalAndIdentity)
    wire_cborprofile = use(CborProfile)
    wire_jsonprofile = use(JsonProfile)
    wire_jsonldalternative = use(JsonLdAlternative)
    wire_illustrativediamond = use(IllustrativeDiamond)
    bindings_languagecontract = use(LanguageContract)
    bindings_targetrepresentations = use(TargetRepresentations)
    bindings_apiandcollectiondecisions = use(ApiAndCollectionDecisions)
    integrity_decodeandadmission = use(DecodeAndAdmission)
    integrity_complexitycontract = use(ComplexityContract)
    integrity_compatibilityandscope = use(CompatibilityAndScope)
    acceptance_crosslanguageacceptance = use(CrossLanguageAcceptance)
    acceptance_deliveryandreviewgates = use(DeliveryAndReviewGates)
