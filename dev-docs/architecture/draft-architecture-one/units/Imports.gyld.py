"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Sources import Sources
from draft_unit_Syntax import Syntax
from draft_unit_Diagnostics import Diagnostics
from draft_req_InputOnce import InputOnce
from draft_req_BoundedWork import BoundedWork
class Imports(SourceFile):
    'Load/deduplicate import closure and link file names at the loading boundary.'
    proposed_path = 'src/input/imports.rs'
    interface_purpose = 'Load/deduplicate import closure and link file names at the loading boundary.'
    conceptual_inputs = 'entry sources, decoded import strings, loader capability'
    conceptual_outputs = 'one admitted document per file plus import graph'
    owns = 'load-session file identity and cycle state'
    lifecycle = 'admission owns mutable buffers/indexes; admitted source/syntax objects freeze before semantic handles escape'
    forbidden_work = 'native-path syntax changes or special server-path behavior'
    acceptance_meaning = 'same file imported twice parsed once; backslash import error before lookup'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Sources, Syntax, Diagnostics]
    requires = Requires[InputOnce, BoundedWork]
