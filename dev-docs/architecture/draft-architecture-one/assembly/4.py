"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_unit_FreezeContractTests import FreezeContractTests
from draft_unit_GoldenContractTests import GoldenContractTests
from draft_unit_GrowthContractTests import GrowthContractTests
from draft_unit_Identities import Identities
from draft_unit_IdentityContractTests import IdentityContractTests
from draft_unit_Imports import Imports
from draft_unit_IndexContractTests import IndexContractTests
from draft_unit_Indexing import Indexing
from draft_unit_InputContractTests import InputContractTests
from draft_unit_Integrity import Integrity
from draft_unit_Limits import Limits
from draft_unit_Lookup import Lookup
from draft_unit_NamespaceContractTests import NamespaceContractTests
from draft_unit_Namespaces import Namespaces
from draft_unit_NamingReport import NamingReport
from draft_unit_Outcomes import Outcomes
from draft_unit_PackData import PackData
from draft_unit_PackExpansion import PackExpansion
class Index4(Component):
    """Draft root slots."""
    freezecontracttests = use(FreezeContractTests)
    goldencontracttests = use(GoldenContractTests)
    growthcontracttests = use(GrowthContractTests)
    identities = use(Identities)
    identitycontracttests = use(IdentityContractTests)
    imports = use(Imports)
    indexcontracttests = use(IndexContractTests)
    indexing = use(Indexing)
    inputcontracttests = use(InputContractTests)
    integrity = use(Integrity)
    limits = use(Limits)
    lookup = use(Lookup)
    namespacecontracttests = use(NamespaceContractTests)
    namespaces = use(Namespaces)
    namingreport = use(NamingReport)
    outcomes = use(Outcomes)
    packdata = use(PackData)
    packexpansion = use(PackExpansion)
