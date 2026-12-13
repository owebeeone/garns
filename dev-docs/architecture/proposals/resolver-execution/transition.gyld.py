"""One product transition. Preserve the independent evidence beyond the switch."""
from execution_concepts import Package, Gate, Follows, Applies, Cites
from execution_baseline import Design, PhaseZero, ExecutionScope
from execution_coordination import Assurance, Integration
from execution_decisions import Reconciliation
from execution_expansion import EngineGate

class Facade(Package):
    """Preserve product-facing types, methods, identities and audit behaviour."""
    owner = 'Lead'
    steps = '5.1'
    output = 'Single resolver templates facade over the engine as listed in §2.9.'
    accept = 'Check every Session and Store consumer, route audit and warm entry accounting. Leave the parser and Python tests unchanged.'
    follows = Follows[EngineGate]
    applies = Applies[ExecutionScope]
    cites = Cites[Design]

class Switch(Package):
    """Prepare the whole replacement and verify the candidate before committing."""
    owner = 'Lead with separate validation workers'
    steps = '5.2 5.4'
    output = 'One reversible change switches the facade, deletes old engine and duplicate originals, retires named parity files and adapts affected Rust test instrumentation while retaining behaviour assertions.'
    accept = 'Before the single commit, run cargo test -p garns_resolver and all-case differential. Verify graph goldens, both graph-entry probes, locked wheel in a clean environment, actual native import path, Python unit suite and unchanged parser. Rerun 5.4 on final integrated state.'
    failure = 'Leave a failing candidate uncommitted. If rollback is later authorised, revert the one integrated change through the workspace process. No dual engine selector.'
    follows = Follows[Facade]
    applies = Applies[Integration, Assurance]
    cites = Cites[Design]

class ProductGate(Gate):
    """Restore cost assertions and rerun the consumer checks."""
    owner = 'Lead'
    steps = '5.3a 5.3b gate5'
    output = 'Restore remaining work assertions through Db::metrics(), then rename lane-specific test files by content. Report final 5.4 evidence and uncovered consumer requirements.'
    accept = 'Close on one product engine, preserved behaviour and validated consumer surface. Report omitted counter coverage. Treat Python production routing as a separately scoped outstanding obligation.'
    follows = Follows[Switch]
    applies = Applies[Assurance, Reconciliation]

class CaseReview(Package):
    """Trace the retained corpus to independent language rules."""
    owner = 'Independent reviewer'
    steps = '6.1'
    output = 'Reviewed case-to-rule mappings with explicit unassigned gaps.'
    accept = 'Only promote cases with evidence. Preserve the frozen oracle if any case cannot be reviewed.'
    follows = Follows[ProductGate]
    cites = Cites[Design]

class Retirement(Gate):
    """Remove the isolated oracle only after the corpus can stand alone."""
    owner = 'Lead'
    steps = '6.2'
    output = 'Retain the cases. Remove native/oracle and its workspace exclusion only in the authorised retirement step.'
    accept = 'Require completed 6.1 and zero unresolved ledger entries. Otherwise keep the oracle excluded, preserve its pins and report outstanding rulings.'
    follows = Follows[CaseReview]
    applies = Applies[Assurance]
    cites = Cites[Design]
