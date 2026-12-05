"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_req_WireIntegrity import WireIntegrity
from draft_req_SingleAuthority import SingleAuthority
from draft_req_UseProvenance import UseProvenance
from draft_question_WireAndIdentity import WireAndIdentity
from draft_question_PackagingAndErrors import PackagingAndErrors
class WireSchema(SourceFile):
    'Describe one portable record vocabulary for the chosen semantic product.'
    proposed_path = 'schema/resolved_graph.taut.py'
    interface_purpose = 'Describe one portable record vocabulary for the chosen semantic product.'
    conceptual_inputs = 'approved semantic distinctions and observation obligations'
    conceptual_outputs = 'generation input for Rust wire records/codecs'
    owns = 'build-time schema; not a Python semantic runtime'
    lifecycle = 'build-time/generated immutable data definitions; no semantic-session ownership'
    forbidden_work = 'selecting language meaning, a second compatibility schema or runtime dynamic messages'
    acceptance_meaning = 'schema represents each required boundary result; exact shapes remain unsettled'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    requires = Requires[WireIntegrity, SingleAuthority, UseProvenance]
    hasquestion = HasQuestion[WireAndIdentity, PackagingAndErrors]
    dependency_policy = 'Taut is an explicit build-time generation dependency proposed for records/codecs; wire semantics come from this new model, not copied old record shapes; version pin remains to select'
