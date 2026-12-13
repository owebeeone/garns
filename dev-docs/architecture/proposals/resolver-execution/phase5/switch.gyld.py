"""Evidence for the single local product change. Cost coverage follows separately."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from facade import ProductAuthority, FacadeStep

class SwitchStep(Source):
    """The product uses one engine after the facade commit."""
    pair = '817f7cc4ac50a32ff68c62bf1207c41d238972b8 a9f2cd33dfc14092764202eae711db47ad763735'
    digest = 'e741c6c4a4203a0521e1c16be4cb62a21c39f15599bdb1783016159e4a0d52c6'
    scope = 'One local GWZ commit. 886 added and 38020 removed Rust lines across 146 paths. The facade supplies templates, and the kernel supplies the packs. Deleted the old product engine and parity tooling. Kept the separate excluded oracle and all captured cases.'
    review = 'Independent semantic and safety reviews preceded the last inventory test edit. The old producer audit read deleted files. Preserve its typed destinations and verify all five lists of variants against both c9255ad5 and the facade commit through the Phase 5 checker.'
    product = 'Preserve structured diagnostic details and actual argument names for graph output. Share repeated children within constant results and test pointer identity. Preserve the approved cycle and depth outcomes in the product tests. The 102 growth pairs remain in conformance. Small product samples need separate cost coverage review at 5.3a.'

class SwitchEvidence(Source):
    """Observed results before committing, with unchanged acceptance bounds."""
    comparison = '1d07e2fdf94eb24d1fbaab9e992b89529b275720e4e6912f46a0a66b3d2999ed'
    cases = '1125 direct, 18 reviewed and nine intended differences. No open cases. All 109 release engine tests and 13 structure checks passed.'
    consumers = '76 Rust graph and import tests and both production graph probes passed. Graph goldens and parser unchanged. Built a locked wheel, verified its native import in a clean environment and passed 1036 Python unit tests.'
    iterations = 'An earlier build failed graph diagnostics and one Python test. A competing build interfered with a later probe compilation. Rebuilt on stable inputs. Two elapsed-time tests failed during concurrent validation. Both then passed within the isolated full run of 442 resolver tests plus a child run of the resource-limit test at unchanged bounds.'

class SwitchBoundary(Policy):
    """Preserve the switch as a single rollback unit."""
    rule = 'If separately authorised, revert this one switch through GWZ. Complete 5.3a, 5.3b and final 5.4 before declaring Phase 5 complete. The remaining performance work follows Phase 6.'
    cites = Cites[ProductAuthority, FacadeStep, SwitchStep, SwitchEvidence]

@model
class ResolverSwitch(Component):
    mandate = use(ProductAuthority)
    facade = use(FacadeStep)
    change = use(SwitchStep)
    evidence = use(SwitchEvidence)
    boundary = use(SwitchBoundary)
