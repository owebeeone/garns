"""Start here after reading the scope. Proposed assignments, no step started."""
from execution_concepts import Package, Gate, Follows, Applies, Cites, Raises
from execution_baseline import Design, PhaseZero, ExecutionScope, StartingPoint
from execution_decisions import Reconciliation, Staffing, DependenceUnit, Diagnostics, DepthCharge, CostEvidence, Equivalence
from execution_coordination import Integration, Interfaces, Assurance

class Mandate(Gate):
    """Owner decides whether to start Phase 1 and appoint the proposed roles."""
    owner = 'Owner'
    steps = 'entry'
    output = 'Written scope, phase authority, staffing choice and verified starting versions.'
    accept = 'Check the approved baseline against current GWZ status. Resolve any drift before relying on historical evidence. Planning alone leaves this gate open.'
    applies = Applies[ExecutionScope, StartingPoint, Integration]
    raises = Raises[Staffing]
    cites = Cites[PhaseZero, Design]

class RuleDecisions(Package):
    """Lead maps each decision to cases and obtains the two outstanding rulings."""
    owner = 'A · lead'
    steps = '1.1'
    output = 'Decision-to-case map for the model, query author and evidence reviewers.'
    accept = 'Record DR-2 and DR-8 rulings with examples. Carry the accepted DR-10–13 outcomes forward and identify any changed premise.'
    follows = Follows[Mandate]
    applies = Applies[Reconciliation]
    raises = Raises[DependenceUnit, Diagnostics]

class Algebra(Package):
    """Establish the common vocabulary before separate authors encode incompatible assumptions."""
    owner = 'A · lead'
    steps = '1.2a'
    output = 'Standalone kernel model of InputPath, Facet, Facets<Dep>, conditions and seven §2.5 operations.'
    accept = 'Law tests pass. Publish the exact model revision and projection examples for B and D.'
    follows = Follows[RuleDecisions]
    applies = Applies[Interfaces]

class Derivations(Package):
    """Exercise the proposed classifier independently of the engine."""
    owner = 'D · adversarial tests'
    steps = '1.2b 1.2c'
    output = 'Separate chain fixtures and cost tests for the model, including every §2.7 row and zip mask.'
    accept = 'State producer atoms, projected facts and boundary outcomes. Apply §3.7 bounds. Prove the deliberately quadratic control fails the bound. Model success leaves engine derivation untested.'
    follows = Follows[Algebra]
    cites = Cites[Design]

class Catalogue(Package):
    """B can start mapping variants early and compile the contract once A publishes the model."""
    owner = 'B · queries'
    steps = '1.3'
    output = 'Compiling type skeleton and exhaustive table of Operation, Source and Output variants for the kernel and engine authors.'
    accept = 'Each maps once. Cover key, outcome, lifetime, label, retire_on_cycle and cost. Cite completed_outcome_is_free. Record the declaration metric choice or carry it explicitly to 3.1.'
    follows = Follows[Algebra]
    applies = Applies[Interfaces]
    raises = Raises[DepthCharge, CostEvidence]

class Coverage(Package):
    """C inventories sources independently while A constructs the model."""
    owner = 'C · coverage'
    steps = '1.4 1.5'
    output = 'Separate inventory of 15 unsupported exits, §3.11 rule index and captured file to Phase 4 assignment table. Deliver to B, D and the lead.'
    accept = 'Classify each exit. Link each rule to source and cases or a gap. Assign every captured file, preserving provenance. Keep depth, alias normalisation and public obligations visible.'
    follows = Follows[RuleDecisions]
    applies = Applies[Reconciliation]
    raises = Raises[DepthCharge, Equivalence]

class ModelGate(Gate):
    """Check all four outputs together before extracting kernel code."""
    owner = 'A · lead'
    steps = 'gate1'
    output = 'Integrated Phase 1 model and evidence for the owner.'
    accept = 'Confirm catalogue and rule coverage, passing chains and cost tests. If any §2.7 row cannot be reproduced, return to DR-1 and DR-2. Record remaining later decisions explicitly.'
    follows = Follows[Derivations, Catalogue, Coverage]
    applies = Applies[Assurance]

class Foundation(Package):
    """Keep extraction and re-exports under one writer."""
    owner = 'A · lead'
    steps = '2.1 2.2'
    output = 'Move declarations, CST, interners and stack into decl with exactly the 14 planned visibility widenings. Re-export, then copy packs and persistent sets into kernel and add the shared types.'
    accept = 'Main workspace and oracle still build and pass. Preserve old engine copies until cutover. Freeze the kernel parent and Work interface for concurrent edits.'
    follows = Follows[ModelGate]
    applies = Applies[Interfaces, Integration]

class Runtime(Package):
    """Implement the session runtime separately from term representation."""
    owner = 'B · queries'
    steps = '2.3'
    output = 'Kernel runtime modules and tests. Report required Work edits to A.'
    accept = 'Exercise eviction, free completed requests, depth accounting, labelled stalled components and metrics.'
    follows = Follows[Foundation]
    applies = Applies[Interfaces]

class Terms(Package):
    """Stabilise canonical identities before matching and binding consume them."""
    owner = 'A · lead'
    steps = '2.4'
    output = 'Kernel model.rs terms, environments and instance_count with store tests.'
    accept = 'Verify identity, environment projection and the §2.9 surface used by product consumers.'
    follows = Follows[Foundation]
    cites = Cites[Design]

class Matching(Package):
    """Port matching policy without adding another evaluator."""
    owner = 'C · matching'
    steps = '2.5'
    output = 'Kernel matching.rs and matcher recorder tests.'
    accept = 'Preserve ranking and recorded matching behaviour against the same term revision as binding.'
    follows = Follows[Terms]
    cites = Cites[Design]

class Binding(Package):
    """Build the resumable schedule independently of matcher files."""
    owner = 'D · binding'
    steps = '2.6'
    output = 'Kernel binding.rs and binder.rs with schedule tests for the engine driver.'
    accept = 'Check supplied, captured, defaulted and empty segments in input order. Keep admission in one path.'
    follows = Follows[Terms]
    applies = Applies[Interfaces]

class KernelGate(Gate):
    """Integrate runtime and model, then matching and binding against that exact pair."""
    owner = 'A · lead'
    steps = 'gate2'
    output = 'Standalone decl and kernel builds, test results, clean structural lint and size report.'
    accept = 'Verify carried runtime 21, stall graph 4, packs 8, stack 2, declaration paths 5, matcher recorder 5 and moved store tests. Resolve omissions before advancing.'
    follows = Follows[Runtime, Matching, Binding]
    applies = Applies[Assurance]
