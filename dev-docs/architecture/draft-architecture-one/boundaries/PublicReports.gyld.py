"""Draft producer/consumer contract; exact typed signatures are not yet selected."""
from draft_concepts import BoundaryContract, InProposal, Producer, Consumer, Requires
from draft_proposal import DraftArchitectureOne
from draft_unit_Outcomes import Outcomes
from draft_unit_Snapshot import Snapshot
from draft_unit_UsageReport import UsageReport
from draft_unit_NamingReport import NamingReport
from draft_unit_Diagnostics import Diagnostics
from draft_unit_Reports import Reports
from draft_unit_PythonBinding import PythonBinding
from draft_req_ConsumerContract import ConsumerContract
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_DeterministicIdentity import DeterministicIdentity
class PublicReports(BoundaryContract):
    'stable reports/diagnostics without changing meaning; unsupported remains explicit'
    preconditions = 'typed facts and exact completion state available'
    postconditions = 'stable reports/diagnostics without changing meaning; unsupported remains explicit'
    prohibited = 'classify semantic outcomes by message text or ignore unresolved obligations'
    outcome_contract = 'required report fields, positioned codes/order, passed versus complete exact'
    ownership_contract = 'adapters own report output only; no semantic Session available'
    growth_contract = 'aggregate retained facts once; do not rescan full graph per report row'
    status = 'draft contract; no execution, conformance or approval asserted'
    inproposal = InProposal[DraftArchitectureOne]
    producer = Producer[Outcomes, Snapshot, UsageReport, NamingReport, Diagnostics]
    consumer = Consumer[Reports, PythonBinding]
    requires = Requires[ConsumerContract, HonestOutcomes, DeterministicIdentity]
