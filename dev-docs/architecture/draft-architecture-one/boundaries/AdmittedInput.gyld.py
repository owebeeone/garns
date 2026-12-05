"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_Sources import Sources
from draft_unit_Syntax import Syntax
from draft_unit_Imports import Imports
from draft_unit_Collect import Collect
from draft_req_InputOnce import InputOnce
from draft_req_DepthAndRecovery import DepthAndRecovery
class AdmittedInput(BoundaryContract):
    'one positioned immutable syntax document per file; logical source identity retained'
    preconditions = 'entry/supplied syntax and options are valid'
    postconditions = 'one positioned immutable syntax document per file; logical source identity retained'
    prohibited = 'reparse supplied CST or use working-directory-relative imports'
    outcome_contract = 'admission error or immutable document; no semantic pending result'
    ownership_contract = 'loader owns buffers until source/syntax admission; consumers receive stable source handles'
    growth_contract = 'one parse per loaded file; supplied syntax validation once'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[Sources, Syntax, Imports]
    consumer = Consumer[Collect]
    requires = Requires[InputOnce, DepthAndRecovery]
