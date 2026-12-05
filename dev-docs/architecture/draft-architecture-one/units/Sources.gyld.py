"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_req_InputOnce import InputOnce
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_question_StorageAndBorrowing import StorageAndBorrowing
class Sources(SourceFile):
    'Own source bytes, logical names and source maps; accept supplied parsed documents.'
    proposed_path = 'src/input/sources.rs'
    interface_purpose = 'Own source bytes, logical names and source maps; accept supplied parsed documents.'
    conceptual_inputs = 'file/source requests or caller-owned loaded syntax'
    conceptual_outputs = 'stable source handles and positions'
    owns = 'source store; buffers shared into frozen snapshot'
    lifecycle = 'admission owns mutable buffers/indexes; admitted source/syntax objects freeze before semantic handles escape'
    forbidden_work = 'semantic lookup or allocation-dependent public names'
    acceptance_meaning = 'same logical source names across checkout locations'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    requires = Requires[InputOnce, DeterministicIdentity]
    hasquestion = HasQuestion[StorageAndBorrowing]
