"""Phase 1 of the resolver redesign. Read with the original proposal and the later owner rulings."""
from gyld import Component, model, use
from execution_concepts import Policy, Source, Cites
from execution_baseline import Commission, Workspace, Design, PhaseZero, Quality, CapturedState
from execution_decisions import Staffing
from december import Decision, Resolves

class Direction(Source):
    """Attributed owner conversation on December 12, 2026. No independent transcript."""
    proposal = '46b8e9a2838478ced68105974b58240d5d2dc3fb39c0e3241d4a18cd374154cc'
    direction = 'The owner confirmed the maximum useful parallel staffing proposal and directed the team to proceed through the Phase 1 review. Return results before Phase 2.'
    mechanism = 'The owner proposed full GWZ local clones on one branch. The lead chose reviewed content handoff and one integration writer under Coordination.Integration.'
    limits = 'No permission for the next phase, account changes, remote publication, branch merges, tags, or changes to the production resolver.'

class Dispatch(Decision):
    """A later instruction resolves the staffing and start questions for this phase only."""
    baseline = 'Clean delivery pair in PhaseZero on resolver-redesign. Six full local GWZ lanes checked against both pins. Owner approval supersedes the single implementer provision of §7 in this phase.'
    lead = 'The lead integrates in garns-wz-resolver-redesign, owns 1.1, shared Cargo files, crate roots and the gate. Each worker hands off only its assigned files. Builds use private targets.'
    lanes = 'Under garns/native, phase1-algebra owns kernel/src/dependence and law tests. Chains and growth each own their kernel test tree. Catalogue owns engine/src/catalogue and engine tests. Exits and coverage each own their conformance/phase1 evidence directory.'
    parallel = 'Twelve workers plus lead. Six writers, four read-only investigations of decision selectors, chain derivations, growth and query identity, and two independent reviewers. Preparatory work may overlap. Integrate in dependency order and rerun against the selected model.'
    gate = 'Execute every §2.7 row and zip mask, the model laws and §3.7 growth controls. Check catalogue, coverage, scope and frozen evidence. Failure to reproduce a row returns to DR-1 and DR-2.'
    resolves = Resolves[Staffing]
    cites = Cites[Direction, Workspace, Design, PhaseZero]

class Boundary(Policy):
    """Steps 1.1 to 1.5 are the full implementation authority."""
    delivery = 'Standalone dependence model and tests, typed catalogue, decision map, unsupported exit ledger, rule and assignment tables, checks, local step commits and review results.'
    scope = 'Integration changes limited to native/kernel, native/engine, native/conformance/phase1, native/Cargo.toml and native/Cargo.lock in GARNS. Record decisions, evidence and follow-ups in the main workspace architecture capture.'
    preserved = 'Existing native resolver, cases, oracle, discrepancy ledger, application and parser, grammar, syntax, values, prototypes, Python, fixtures, external dependencies, Gyld tooling and all other products remain reference-only. Synthetic examples only.'
    rule = 'Apply December DependencyAtom, DiagnosticCompatibility, MachineGuidance, DepthPolicy and AliasEquivalence in their stated scopes. Rule evidence lives under conformance/phase1. Run decisions/check.py --list for the exact witnesses.'
    cites = Cites[Direction, Design, CapturedState, Quality]

class PendingGuard(Policy):
    """Correct a stale citation without changing the historical design input."""
    conflict = 'Revision four §2.5 line 335 cites D-20 option 2a. RustResolver-DecisionRequests.md line 274 records the owner choosing 2b. QualityR3Part1 and Part2 retain that obligation.'
    effect = 'A guard that can still change the winner keeps selection pending. Recheck after binding. A dominated unknown guard alone cannot delay a decisive result.'
    application = 'Follow the later ruling in the 1.5 index. Retain opposite-guard and dominated-guard controls for selection. No production behaviour changed.'
    cites = Cites[Design, Quality]

@model
class PhaseOneMandate(Component):
    direction = use(Direction)
    commission = use(Commission)
    workspace = use(Workspace)
    design = use(Design)
    state = use(CapturedState)
    quality = use(Quality)
    history = use(PhaseZero)
    question = use(Staffing)
    staffing = use(Dispatch)
    boundary = use(Boundary)
    guards = use(PendingGuard)
