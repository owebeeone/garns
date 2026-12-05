from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_req_LanguageContract import LanguageContract
from draft_req_BoundedWork import BoundedWork
from draft_req_HonestOutcomes import HonestOutcomes
from draft_unit_PatternRelations import PatternRelations
from draft_unit_Selection import Selection
from draft_unit_FamilySignatures import FamilySignatures
class PatternEvidence(BoundaryContract):
    'deduced captures, mismatch/pending proof and subsumption relation'
    preconditions = 'normalized sequence patterns and formed actuals'
    postconditions = 'deduced captures, mismatch/pending proof and subsumption relation'
    outcome_contract = 'deduced captures, mismatch/pending proof and subsumption relation'
    ownership_contract = 'captures private until successful match; shared pattern/term IDs retained'
    growth_contract = 'matching output-sensitive; ordering candidate-pair exception explicit and measured'
    prohibited = 'independent alternate semantic algorithm in a consuming layer'
    status = 'draft boundary; exact Rust signatures open'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[PatternRelations]
    consumer = Consumer[Selection, FamilySignatures]
    requires = Requires[LanguageContract, BoundedWork, HonestOutcomes]
