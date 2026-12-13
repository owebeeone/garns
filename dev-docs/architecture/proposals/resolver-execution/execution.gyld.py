"""Resolver redesign execution proposal, revision one. Read ExecutionScope and StartingPoint first.

Follow Mandate through ModelGate for the first assignments. Follows records closure
dependencies. Gates are future decisions. No work or phase approval is implied.

Read the subjects in this directory in this sequence.
  baseline       Scope, proposed starting revision and evidence limits
  decisions      Owner questions and agreement with the root capture
  coordination   Exclusive files, integration, interfaces and review
  foundation     Decision map, parallel model checks and kernel extraction
  slice          Replacement versus in-place experiment
  expansion      Six specialists after the owner accepts the slice
  transition     One product switch, consumer checks and oracle retirement

Run verify.py --schedule to see owners and dependencies in integration order.
Evidence IDs in baseline.gyld.py identify exact source bytes via evidence.json.
"""
from gyld import Component, model, use
from execution_baseline import (
    Commission,
    Workspace,
    CapturedState,
    Quality,
    Design,
    PhaseZero,
    ReviewEvidence,
    ExecutionScope,
    StartingPoint,
)
from execution_decisions import (
    Staffing,
    DependenceUnit,
    Diagnostics,
    DepthCharge,
    CostEvidence,
    Equivalence,
    Reconciliation,
    SetupFinding,
)
from execution_coordination import (
    Integration,
    Interfaces,
    Assurance,
)
from execution_foundation import (
    Mandate,
    RuleDecisions,
    Algebra,
    Derivations,
    Catalogue,
    Coverage,
    ModelGate,
    Foundation,
    Runtime,
    Terms,
    Matching,
    Binding,
    KernelGate,
)
from execution_slice import (
    ThinEngine,
    RepairComparison,
    SliceEvidence,
    SliceGate,
)
from execution_expansion import (
    AreaContract,
    Signatures,
    Patterns,
    Requirements,
    Values,
    Packs,
    Applications,
    CrossCutting,
    EngineGate,
)
from execution_transition import (
    Facade,
    Switch,
    ProductGate,
    CaseReview,
    Retirement,
)

@model
class ResolverExecution(Component):
    """Coordination proposal for the owner, future implementers and reviewers."""
    commission = use(Commission)
    workspace = use(Workspace)
    capturedstate = use(CapturedState)
    quality = use(Quality)
    design = use(Design)
    phasezero = use(PhaseZero)
    reviewevidence = use(ReviewEvidence)
    executionscope = use(ExecutionScope)
    startingpoint = use(StartingPoint)
    staffing = use(Staffing)
    dependenceunit = use(DependenceUnit)
    diagnostics = use(Diagnostics)
    depthcharge = use(DepthCharge)
    costevidence = use(CostEvidence)
    equivalence = use(Equivalence)
    reconciliation = use(Reconciliation)
    setupfinding = use(SetupFinding)
    integration = use(Integration)
    interfaces = use(Interfaces)
    assurance = use(Assurance)
    mandate = use(Mandate)
    ruledecisions = use(RuleDecisions)
    algebra = use(Algebra)
    derivations = use(Derivations)
    catalogue = use(Catalogue)
    coverage = use(Coverage)
    modelgate = use(ModelGate)
    foundation = use(Foundation)
    runtime = use(Runtime)
    terms = use(Terms)
    matching = use(Matching)
    binding = use(Binding)
    kernelgate = use(KernelGate)
    thinengine = use(ThinEngine)
    repaircomparison = use(RepairComparison)
    sliceevidence = use(SliceEvidence)
    slicegate = use(SliceGate)
    areacontract = use(AreaContract)
    signatures = use(Signatures)
    patterns = use(Patterns)
    requirements = use(Requirements)
    values = use(Values)
    packs = use(Packs)
    applications = use(Applications)
    crosscutting = use(CrossCutting)
    enginegate = use(EngineGate)
    facade = use(Facade)
    switch = use(Switch)
    productgate = use(ProductGate)
    casereview = use(CaseReview)
    retirement = use(Retirement)
