"""Resolver 5.1. The product switch is validated independently."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality, Workspace

class ProductAuthority(Source):
    """Explicit owner direction to proceed after moving the final incomplete pair."""
    exit = '8f874e84c4ec851cb29d81803f011b64a27f5aba0ffcc678a846b5af42b289c5'
    previous = 'c16ac26469d2dd77e135c36a4de951961eb4030d bda5dfe308f5029643dde1148443d8c86b9a674c'
    mandate = 'Use the owner continuation in phase4/mandate, the last-pair amendment in phase4/outcome and transition.gyld.py for the boundaries of steps 5.1 to 5.4. One local integration writer. No publication.'
    scope = 'The engine supplies the facade state and product diagnostic details. Change only that implementation, resolver and its Rust tests, the named parity example and the Cargo dependencies and lock for the resolver. Keep the grammar, kernel, query contract, parser, Python sources, dependencies outside these crates, frozen oracle, case data and graph goldens unchanged.'

class FacadeStep(Source):
    """One stored set of semantic identities throughout graph construction."""
    pair = 'f1f3b09f9622ed049f4787a5cda1916b89d72e21 5ab55f380a1681c3e568cd7c29be8038de8b6b0e'
    mechanism = 'A frame owns core and store between requests, allowing the product to add real component and lexical environments. A query temporarily owns them together with the runtime and identity tables. Read selection and primary binding separately. A creation key locates the published component definition, excluding uncompleted requests.'
    values = 'Typed term IDs distinguish empty constants with the same payload. The product keeps a borrowed output view of values formed during entries. Warm hits without new tasks do not increment the entry count.'
    evidence = '434 added Rust lines against the 300 estimate. Strict engine Clippy and 109 release engine tests passed, as did the structure and freeze checks. A scratch product harness using the proposed facade passed one entry and warm-control test, five application and graph tests and two route tests. The checkout still used its old engine at this commit.'

class TransitionChecks(Policy):
    """Apply the documented product switch as one commit only when verified."""
    rule = 'Require the complete differential, all resolver tests, matching graph goldens, both production probes, locked fresh wheel import, full Python unit suite and unchanged parser. Preserve behavioural assertions and use exact closed decisions for any intended differences. Keep outstanding growth controls visible for step 5.3a.'
    cites = Cites[ProductAuthority, FacadeStep, Design, Quality]

@model
class ResolverFacade(Component):
    authority = use(ProductAuthority)
    design = use(Design)
    workspace = use(Workspace)
    quality = use(Quality)
    facade = use(FacadeStep)
    switch = use(TransitionChecks)
