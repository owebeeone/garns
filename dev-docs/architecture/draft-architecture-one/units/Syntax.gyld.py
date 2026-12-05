"""Proposed source-file interface responsibility; no Rust file is created."""
from draft_concepts import SourceFile, AcceptanceCase, InProposal, Uses, Requires, HasQuestion
from draft_proposal import DraftArchitectureOne
from draft_unit_Sources import Sources
from draft_unit_Diagnostics import Diagnostics
from draft_req_InputOnce import InputOnce
from draft_req_DepthAndRecovery import DepthAndRecovery
from draft_question_PackagingAndErrors import PackagingAndErrors
from draft_concepts import OwnsRules
from draft_rule_RuleD1 import RuleD1

class Syntax(SourceFile):
    'Parse or validate supplied canonical syntax and expose immutable syntax handles.'
    proposed_path = 'src/input/syntax.rs'
    interface_purpose = 'Adapt the existing native Rust parser and canonical CST contract; validate supplied syntax without reparsing.'
    conceptual_inputs = 'source handles or positioned supplied CST'
    conceptual_outputs = 'syntax graph, tokens/spans or positioned syntax failures'
    owns = 'syntax arena; immutable once document admitted'
    lifecycle = 'admission owns mutable buffers/indexes; admitted source/syntax objects freeze before semantic handles escape'
    forbidden_work = 'a replacement language grammar or a semantic resolver'
    acceptance_meaning = 'supplied syntax accepted without parse; malformed/depth-invalid syntax rejected'
    complexity_contract = 'indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions'
    interface_detail = 'purpose and conceptual data flow only; exact signatures and layouts remain open'
    status = 'draft file boundary; no implementation or passing test claimed'
    inproposal = InProposal[DraftArchitectureOne]
    uses = Uses[Sources, Diagnostics]
    requires = Requires[InputOnce, DepthAndRecovery]
    hasquestion = HasQuestion[PackagingAndErrors]
    dependency_policy = 'native parser/CST is an explicit external input dependency, not reuse of the abandoned semantic implementation; no new grammar/parser project'
    owns_rules = OwnsRules[RuleD1]
    public_parse_result = 'publish a read-only Rust-owned parsed-document handle; Python wrapper retains its owner rather than materializing mutable dict/list trees'
    supplied_document_policy = 'foreign mutable CST input is an explicit validated snapshot-import route; do not retain caller mutation capability or silently reread source'
