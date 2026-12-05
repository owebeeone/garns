"""Assembly only: additional revision-two subjects."""
from gyld import Component, use
from garns_state_analysis_necessity_basis import NecessityInspection
from garns_state_analysis_necessity_basis import NecessityDirection
from garns_state_analysis_necessity_basis import PythonReferencePattern
from garns_state_analysis_necessity_basis import UnusedScaffoldEvidence
from garns_state_analysis_necessity_basis import TokenParityCorrection
from garns_state_analysis_necessity_basis import NecessityCoverageLimit
from garns_state_analysis_publication_work import IncrementalMetadataPossibility
from garns_state_analysis_publication_work import PublicationWorkAnalysis
from garns_state_analysis_publication_work import CapabilityRetentionAnalysis
from garns_state_analysis_receipt_retrieval import IndexedReceiptPossibility
from garns_state_analysis_receipt_retrieval import ReturnedReceiptPossibility
from garns_state_analysis_receipt_retrieval import ReceiptRetrievalAnalysis
from garns_state_analysis_use_representation import OccurrenceClonePossibility
from garns_state_analysis_use_representation import DirectUsePossibility
from garns_state_analysis_use_representation import UseRepresentationAnalysis

class StateIndex29(Component):
    """Flat root slots; no duplicated source facts."""
    necessityinspection = use(NecessityInspection)
    necessitydirection = use(NecessityDirection)
    pythonreferencepattern = use(PythonReferencePattern)
    unusedscaffoldevidence = use(UnusedScaffoldEvidence)
    tokenparitycorrection = use(TokenParityCorrection)
    necessitycoveragelimit = use(NecessityCoverageLimit)
    incrementalmetadatapossibility = use(IncrementalMetadataPossibility)
    publicationworkanalysis = use(PublicationWorkAnalysis)
    capabilityretentionanalysis = use(CapabilityRetentionAnalysis)
    indexedreceiptpossibility = use(IndexedReceiptPossibility)
    returnedreceiptpossibility = use(ReturnedReceiptPossibility)
    receiptretrievalanalysis = use(ReceiptRetrievalAnalysis)
    occurrenceclonepossibility = use(OccurrenceClonePossibility)
    directusepossibility = use(DirectUsePossibility)
    userepresentationanalysis = use(UseRepresentationAnalysis)
