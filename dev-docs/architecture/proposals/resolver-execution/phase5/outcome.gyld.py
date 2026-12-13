"""Step 5.4 and the Phase 5 product gate. Native scope only."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from work import TestNames, WorkRestoration, PatternRepair

class ConsumerRun(Source):
    """Repeat the end-to-end validation on the renamed, integrated tree."""
    tree = '77c56bc3c1af80f218ff43e3976d7dace1c70682'
    platform = 'Local Apple Silicon macOS. Rust 1.96.0 release, locked dependencies. Maturin 1.13.3 and a fresh Python 3.13 environment. The release resolver tests ran serially with a five-minute guard per executable.'
    wheel = 'Verified a clean environment before installation, built the native wheel with --locked and checked the installed module and shared library paths. Passed 1036 unit tests including 19 native application graph, 13 resolved graph and three import path tests.'
    rust = 'Two independent reviewers verified the product evidence and rename scope. All 442 product tests passed including both prior clock checks. The repeated resource check in a child process counts once. This total includes the graph and import coverage. A separate run of the nine graph and import suites passed 76 tests. The two production graph probes from gap_probable_defects.rs completed without diagnostics. All 22 golden files and ten parser files are unchanged.'
    comparison = 'Replay after restoring the work checks matched the Phase 5.2 digest. The following commit moved only test files. The full corpus still has 1125 direct matches, 18 adjudicated cases, nine intended changes and zero open outcomes.'
    summary = '48c54faaa78e14be3e8fef0b589eac8cbeb985f715b384cae27ac5d6cd4a33b4'
    tests = 'd8575c16f7cc9e90a5da4ee6453a5cffff815d309c7f53ca57aa910f687164a2'
    sizes = 'Physical Rust lines against design targets. Declarations 3261/3224, kernel 13483/7000, engine 11514/12000, cases 1439/800 and conformance 3983/2000. Resolver 25727 including tests. No crate exceeds twice its target. The conformance margin is 17 lines.'

class ProductExit(Policy):
    """The single product engine is installed in the local redesign lane."""
    result = 'Phase 5 GO. Keep the oracle excluded pending the independent Phase 6 case review. Reproduce the four commit pairs and the native tree from these records. The only Phase 5 paths are in native/engine, native/resolver and native/Cargo.lock.'
    limited = 'No general claim of native application completeness follows. Python production routing, NativeCompletion and SchemaUsability need separate evidence and scope. Omitted work metrics remain documented in WorkRestoration. No grammar, parser, Python source or reference fixture changes.'
    performance = 'The previous registry evidence covers 101 completed pairs, including 32 cost excesses. The 1024-argument shared constructor result is still unknown. Rerun all 102 original pairs under the approved bounds after Phase 6, including the projected control. Phase 5 does not close the performance gate.'
    cites = Cites[ConsumerRun, WorkRestoration, PatternRepair, TestNames, Design, Quality]

@model
class PhaseFiveExit(Component):
    design = use(Design)
    quality = use(Quality)
    work = use(WorkRestoration)
    repair = use(PatternRepair)
    names = use(TestNames)
    validation = use(ConsumerRun)
    gate = use(ProductExit)
