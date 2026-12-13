"""Phase 3 tests the architecture before the large parallel assignment."""
from execution_concepts import Package, Gate, Follows, Applies, Cites, Raises
from execution_baseline import Design, PhaseZero, ReviewEvidence
from execution_coordination import Integration, Interfaces, Assurance
from execution_decisions import CostEvidence
from execution_foundation import KernelGate

class ThinEngine(Package):
    """Keep the thin engine on one critical path while the comparison and tests proceed independently."""
    owner = 'A · lead'
    steps = '3.1 3.2 3.3 3.4 3.5 3.6'
    output = 'In order, land Db and runner adapter, reference and member queries, binder and admission, candidate classification, alias projection, then expansion, indexing and Boolean decisions.'
    accept = 'W1 handles empty and nonempty expansions before written arguments. W2 gives the same result for direct and aliased constraints regardless of order. W3 preserves fixed E_MEMBER even after dependent failure. Check genuine candidate rejection as a control.'
    follows = Follows[KernelGate]
    applies = Applies[Interfaces, Integration]
    raises = Raises[CostEvidence]
    cites = Cites[Design, ReviewEvidence]

class RepairComparison(Package):
    """Test the in-place alternative on its own branch without moving the common base."""
    owner = 'B · alternative'
    steps = '3.7'
    output = 'Two-day experiment on resolver-redesign-inplace-probe inside the ten-working-day slice. Evaluate typed request wrappers and runtime depth charging on the old engine.'
    accept = 'Report exact base, changed lines, tests retained, remaining failures and defects discovered. Compare like inputs with the slice. No promotion of experimental edits.'
    follows = Follows[KernelGate]
    cites = Cites[Design]

class SliceEvidence(Package):
    """C assembles cases and D audits costs against pinned inputs during 3.1–3.6."""
    owner = 'C · cases and D · growth, separate outputs'
    steps = 'slice-evidence'
    output = 'C supplies case IDs, order matrix and expected outcomes. D supplies generator list, measured counters and exclusions. A alone edits the adapter and ledger.'
    accept = 'Use all 24 session probes, D-9 rows 1, 4, 6, 9, 13, 14, 16, 19 and the exact §4 Phase 3 admission, alias, regression and handwritten sets. Keep two graph probes for 5.4. Cover peel, forward, x14_projected, rejection_work and chain.'
    follows = Follows[KernelGate]
    applies = Applies[Assurance]
    cites = Cites[PhaseZero, Design]

class SliceGate(Gate):
    """Owner chooses whether the replacement merits wider implementation."""
    owner = 'Owner with lead report'
    steps = 'gate3'
    output = 'Ten-working-day comparison including 3.7, cold and warm results in all required orders, growth, size, lint and remaining gaps.'
    accept = 'All slice cases pass. For n and 4n require correct outcomes and b ≤ 4.5 × max(a,1) per metric except documented pack node_visits at 8× and ordering_pairs under its source bound. Require clean lint. Engine target 3500 lines, stop above 7000.'
    failure = 'Any failed generator, unresolved slice defect or missed gate goes to owner with comparison evidence. A deep in-place repair requires a separately reviewed plan. No automatic expansion to Phase 4.'
    follows = Follows[ThinEngine, RepairComparison, SliceEvidence]
    applies = Applies[Assurance]
    raises = Raises[CostEvidence]
    cites = Cites[Design]
