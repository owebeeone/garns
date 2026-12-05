"""Assembly only; proposed content lives in linked Gyld records."""
from gyld import Component, use
from draft_proposal import OwnerBrief
from draft_proposal import OwnerClarification
from draft_proposal import DraftArchitectureOne
from draft_sources import QualitySource
from draft_sources import ApplicationSource
from draft_sources import LanguageSource
from draft_sources import LessonSource
from draft_sources import MeaningSource
from draft_req_AcceptanceBeforeCompletion import AcceptanceBeforeCompletion
from draft_req_BoundedWork import BoundedWork
from draft_req_ConsumerContract import ConsumerContract
from draft_req_DepthAndRecovery import DepthAndRecovery
from draft_req_DeterministicIdentity import DeterministicIdentity
from draft_req_ExactValues import ExactValues
from draft_req_FrozenSharing import FrozenSharing
from draft_req_HonestOutcomes import HonestOutcomes
from draft_req_InputOnce import InputOnce
from draft_req_LanguageContract import LanguageContract
class Index1(Component):
    """Draft root slots."""
    ownerbrief = use(OwnerBrief)
    ownerclarification = use(OwnerClarification)
    draftarchitectureone = use(DraftArchitectureOne)
    qualitysource = use(QualitySource)
    applicationsource = use(ApplicationSource)
    languagesource = use(LanguageSource)
    lessonsource = use(LessonSource)
    meaningsource = use(MeaningSource)
    acceptancebeforecompletion = use(AcceptanceBeforeCompletion)
    boundedwork = use(BoundedWork)
    consumercontract = use(ConsumerContract)
    depthandrecovery = use(DepthAndRecovery)
    deterministicidentity = use(DeterministicIdentity)
    exactvalues = use(ExactValues)
    frozensharing = use(FrozenSharing)
    honestoutcomes = use(HonestOutcomes)
    inputonce = use(InputOnce)
    languagecontract = use(LanguageContract)
