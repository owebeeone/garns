"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_req_OwnerSeparation import OwnerSeparation
from draft_req_RustOnlyEvaluation import RustOnlyEvaluation
from draft_req_SingleAuthority import SingleAuthority
from draft_req_UseProvenance import UseProvenance
from draft_req_WireIntegrity import WireIntegrity
from draft_question_DemandProfiles import DemandProfiles
from draft_question_DepthMechanism import DepthMechanism
from draft_question_LanguageCoverage import LanguageCoverage
from draft_question_NamespaceObservation import NamespaceObservation
from draft_question_PackagingAndErrors import PackagingAndErrors
from draft_question_StorageAndBorrowing import StorageAndBorrowing
from draft_question_UseAndBindingInterface import UseAndBindingInterface
from draft_question_WireAndIdentity import WireAndIdentity
from draft_unit_Binding import Binding
from draft_unit_BindingContractTests import BindingContractTests
from draft_unit_CausalAdmission import CausalAdmission
from draft_unit_CausalContractTests import CausalContractTests
from draft_unit_CheckQueries import CheckQueries
class Index2(Component):
    """Draft root slots."""
    ownerseparation = use(OwnerSeparation)
    rustonlyevaluation = use(RustOnlyEvaluation)
    singleauthority = use(SingleAuthority)
    useprovenance = use(UseProvenance)
    wireintegrity = use(WireIntegrity)
    demandprofiles = use(DemandProfiles)
    depthmechanism = use(DepthMechanism)
    languagecoverage = use(LanguageCoverage)
    namespaceobservation = use(NamespaceObservation)
    packaginganderrors = use(PackagingAndErrors)
    storageandborrowing = use(StorageAndBorrowing)
    useandbindinginterface = use(UseAndBindingInterface)
    wireandidentity = use(WireAndIdentity)
    binding = use(Binding)
    bindingcontracttests = use(BindingContractTests)
    causaladmission = use(CausalAdmission)
    causalcontracttests = use(CausalContractTests)
    checkqueries = use(CheckQueries)
