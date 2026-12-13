"""Evidence after the four owner decisions. This is an intermediate verification, not a gate ruling."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from approval import OwnerApproval, AcceptedResults, UnionScope, AdditionalPerformance
from performance import PerformanceDirection
from review import IntegrationDraft, Replay
from measurement import GrowthRuns

class VerificationTools(Source):
    """Standalone probes use the same locked release libraries as the candidate."""
    replay = 'd5639f1d8ff424d7ed77e2b9593a635ae3a053cb48d01d907cbc9e85bfc32d12'
    intended = 'bf02325290cc99f4cdf29f47ba7b5ed81268977d505b97a707e77fdc272c2496'
    unions = '8f0f74ac3f8b22ed9d6f66c29193f2657afcee4112f56dc0ddea5afb645f307f'
    receipts = '43f2186eabb7449f44aa2643ad200b795ac0e0dcafd4e03cff160f29aeba83c7'
    command = 'In phase4 use python3 -B replay.py LANE FROZEN_EXECUTABLE > ROWS then python3 -B check.py LANE --resolved ROWS. Pass --pairs PLAN MEASURED CONTROLS to verify the original registry, 102 completed growth rows, exact local controls and all bounds. The separate historical --rows, --draft and --work options refer to the earlier hold.'
    notes = 'The raw full replay still reports 27 failures on stderr. The complete comparison must account for all 27 explicitly. Bare differential.py omits the nine new proofs and is unsuitable as a passing gate.'
    differential = '0d6c817fe0cf75ef81140039d50ce9f546fd5dec2b00aa9c1c7fe25fafc27322'

class AfterApproval(Source):
    """Intermediate source digest from the native manifest used by phase4/check.py."""
    candidate = '7b0794121bce9ca9426c6338243835f783eade67a576688df786ba2ab548083b'
    inventory = '1d07e2fdf94eb24d1fbaab9e992b89529b275720e4e6912f46a0a66b3d2999ed'
    disposition = 'All 166 authoritative cases and 959 captures match directly. Closed OW-20 to OW-37 account for 18 more captures. The owner decisions IC-01 to IC-09 account for the last nine. Two independent reviewers confirmed the changes. The intended-change driver checked both engines across 46 asserted passes and 124 observations each. Precisely 56 changed and 68 stayed equal. The 19 earlier ledger entries remain intact.'
    safeguards = 'The replay retains pass-specific expectations, including the two recorded-only cases. The nine proofs compare against both the original capture and the precise alternative. Negative controls rejected changed notes, anchors, successful terms, identity, pass selection, missing warm changes and altered unaffected dependencies.'
    unions = 'T-L114 uses an internal constructor and ordered pack. Fixed the distinction between failure of an individual alternative and dependence on choosing the union by index, member or specialization. The independent reviewer verified all 18 DR-9 probes and 564 focused observations after fixing projection, mandatory siblings and structural patterns. The union evidence probe checks rendering and identity in both shared orders and isolated sessions, cold and warm.'
    tests = 'On the intermediate integrated build, 106 engine and seven declaration tests passed in release. The engine also passed in debug. 28 selected conformance tests passed, including the registration, inventory, structure and frozen tree controls. Four broader historical oracle tests were filtered out of this run. The 140-file earlier regression suite passed independently.'
    registration = 'Unknown specialization headers previously escaped as an unlocated constructor error. Collecting ordered header results preserves name and member faults, the applied-family requirement and precedence of earlier diagnostics. A subsequent review found three further errors with alias-qualified declarations, missing alias targets and private members. This result does not close registration.'

class Followups(Source):
    """Outside-scope observations and transition risks. No new implementation authority."""
    lint = 'Strict Clippy passes on the engine. The stricter joint run flags the existing return type at native/decl/src/declarations/specializations.rs line 65. This file is unchanged from da8c30ea. Ordinary declaration Clippy passes with that warning. Consider a named return type separately. Eight existing warnings in values remain outside scope. Neither warning set blocks these checks.'
    scope = 'The syntax-aware scope check covers changed sources and disabled conditional branches. The rest of the existing repository remains a separate migration. Preserve the existing CRLF declaration files when checking diffs.'
    transition = 'Read-only preflight identified consumers of selected and primary application environments, component definition identity, borrowed constants including typed empty lists, warm route accounting and exact graph diagnostics. Session replay alone cannot certify the Phase 5 graph entry points. Check the two production probes and graph goldens under 5.4.'
    capacity = 'The original Mac was under swap pressure. Verify the same synthetic inputs and release sources on the larger owner machine in an isolated temporary directory. Cross-check complete metric maps on both machines. Avoid using elapsed times from concurrent jobs for the final timing comparison.'

class ValidationBoundary(Policy):
    """Interpret the comparisons in the scope of the approvals."""
    next = 'Keep the registration fixes, new engine comparisons, measured growth checks and independent reviews on the same revision. Do not promote a partial run. The product and frozen resolver remain separate.'
    cites = Cites[OwnerApproval, Design, AfterApproval, Followups, VerificationTools]

@model
class PostApprovalChecks(Component):
    owner = use(OwnerApproval)
    source = use(IntegrationDraft)
    earlier = use(Replay)
    original_schedule = use(PerformanceDirection)
    work = use(GrowthRuns)
    design = use(Design)
    quality = use(Quality)
    intended = use(AcceptedResults)
    extension = use(UnionScope)
    schedule = use(AdditionalPerformance)
    tools = use(VerificationTools)
    checks = use(AfterApproval)
    limits = use(Followups)
    interpretation = use(ValidationBoundary)
