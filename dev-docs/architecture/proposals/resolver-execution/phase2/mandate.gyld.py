"""Kernel gate authority and the interpretation of the six steps."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality, CapturedState, Workspace

class Direction(Source):
    """Attributed owner conversation, December 12, 2026."""
    instruction = 'The owner replied “Proceed” to the Phase 1 report recommending Phase 2. Continue the authorised parallel approach through the kernel gate. Return results before Phase 3.'
    start = '86f3d2a6e457653f24316ca1788df862bd9492bd 7d5ab1086967a80d0225b195cb1ec4b6a832f158'
    evidence = 'phase1/outcome.gyld.py, PhaseOneOutcome digest 5aa2e1b3b13b4b4a872dc45f38d3fbd7ea25d1d7902504c689625c6a26317c53. Both independent reviews accepted that pair. The earlier mandate is unchanged.'
    decisions = 'Use the December rulings in their stated scopes. Account for completed hits separately from the initial root. Keep the 65536 planned default and the existing CLI untouched. Preserve distinct authored terms and their canonical comparison identities.'

class Scope(Policy):
    """Only steps 2.1 through 2.6 of foundation.gyld.py and the kernel gate."""
    deliver = 'Two standalone native crates with local GWZ step commits on resolver-redesign, carried and adversarial tests, size and lint results and a separate review of the exact integrated pair.'
    changes = 'GARNS native/decl, native/kernel, native/Cargo.toml and lock, resolver Cargo dependency, resolver module extraction and re-exports only. Root workspace architecture index and linked Phase 2 Gyld records and checks.'
    preserved = 'All other resolver code, engine catalogue, oracle, ledger, cases, harness, syntax, parser, grammar, values, Python, prototypes, applications, examples, external dependencies, Gyld tooling and other products stay reference-only. Synthetic tests. No merge, push, tag, product cutover or Phase 3 work.'
    integration = 'One writer for the integration checkout and module roots. Parallel work is isolated by GWZ local clone or private scratch drafts with file-only handoff. No shared working directory between authors. Read acceptance evidence against the integrated revision.'
    ownership = 'Lead owns 2.1, 2.2, 2.4 and all registration. Faults support supplies typed tables and tests. Runtime supplies execution.rs and execution modules. Matcher supplies matching.rs, matching modules and recorder tests. Binder supplies binder.rs, binding.rs and schedule tests. Store test author supplies environments.rs and templates.rs. Independent reviewers own no code.'
    cites = Cites[Direction, Workspace, Design, Quality, CapturedState]

class Interfaces(Policy):
    """Phase 2 choices for the standalone implementation."""
    identity = 'Carry persistent recipe operations onto the proven 67-bit trie in dependence::Db. Dep is the only set handle. The 35-bit source store has no bound-root prefix and no memo for overlapping pairs. Importing it unchanged would split identities or lose the Phase 1 bounds. Keep the canonical union cache, inherited roots and simultaneous substitution.'
    metrics = 'Use the five dependence counters plus matcher steps including normalization, ordering pairs, environment steps, bindings, pack elements, instances and frames. Store metrics include allocation, lookup and iteration counts for sets and work from both pack stores. No conversion between independent recipe stores. Runtime metrics stay separate until engine Db in 3.1.'
    ordering = 'Both matching and binding need signature comparison. Move signature data, validation, token spelling proofs and the contravariant comparison with terms in 2.4. This avoids a circular build dependency on substitution and keeps a single comparison path. Both packages take that revision.'
    store = 'Each category, including a Surface or Alias, is known when its child has already been interned. Read it directly. Compare shared signature graphs with an explicit stack and a local visited set over both signatures and depth, resuming in formal order. Rechecking at another depth still observes the limit.'
    faults = 'Combine the two limit spellings into one typed Limit as in §2.8. Include the hard written runtime pack element fault from Phase 1. Keep admission context, operand sign and empty-list detail explicit. Rendering, request keys, registration, concept policy and product compatibility belong to later work.'
    cites = Cites[Direction, Design, Quality]

@model
class PhaseTwoMandate(Component):
    direction = use(Direction)
    workspace = use(Workspace)
    design = use(Design)
    quality = use(Quality)
    state = use(CapturedState)
    scope = use(Scope)
    interfaces = use(Interfaces)
