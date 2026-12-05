"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_unit_PatternRelations import PatternRelations
from draft_unit_PortableIdentity import PortableIdentity
from draft_unit_ProgramBuilder import ProgramBuilder
from draft_unit_PublicApi import PublicApi
from draft_unit_PythonBinding import PythonBinding
from draft_unit_PythonContractTests import PythonContractTests
from draft_unit_QueryEngine import QueryEngine
from draft_unit_QueryProtocol import QueryProtocol
from draft_unit_ReadViews import ReadViews
from draft_unit_References import References
from draft_unit_Reports import Reports
from draft_unit_ResourceContractTests import ResourceContractTests
from draft_unit_SchemaContractTests import SchemaContractTests
from draft_unit_Selection import Selection
from draft_unit_Snapshot import Snapshot
from draft_unit_Sources import Sources
from draft_unit_Syntax import Syntax
from draft_unit_TransportContractTests import TransportContractTests
class Index5(Component):
    """Draft root slots."""
    patternrelations = use(PatternRelations)
    portableidentity = use(PortableIdentity)
    programbuilder = use(ProgramBuilder)
    publicapi = use(PublicApi)
    pythonbinding = use(PythonBinding)
    pythoncontracttests = use(PythonContractTests)
    queryengine = use(QueryEngine)
    queryprotocol = use(QueryProtocol)
    readviews = use(ReadViews)
    references = use(References)
    reports = use(Reports)
    resourcecontracttests = use(ResourceContractTests)
    schemacontracttests = use(SchemaContractTests)
    selection = use(Selection)
    snapshot = use(Snapshot)
    sources = use(Sources)
    syntax = use(Syntax)
    transportcontracttests = use(TransportContractTests)
