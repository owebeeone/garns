"""Phase 5 | Keyless resource template dispatch"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """The owner's later instruction approved the keyless resource prefix and template matching after keyless.gyld.py. This replaces the body-marker proposal for syntax. This record concerns native target admission and specialization only."""
    matching = """An unconstrained target accepts ordinary and keyless declarations. A resource constraint accepts a keyed target. A keyless resource constraint accepts only a target with that explicit prefix. Check the declaration after resolving aliases and retain its binding environment. Row structure and the absence of an identity clause cannot establish keylessness. The intrinsic identity family accepts only keyed targets. A constraint marker itself cannot provide a target."""
    selection = """Use the existing constraint mismatch path. A mismatched captured target rejects that candidate. A direct mismatch is a hard error. Opposite target constraints distinguish otherwise equal partial patterns at registration. Overlapping viable cases retain normal ambiguity checks and invalid constraints retain hard diagnostics."""
    evidence = """native/resolver/tests/keyless_dispatch.rs covers opposite partials in both orders, direct aliases, bound module members, nested and forwarded identities, an explicitly keyless open formal, fallback, overlap and invalid constraints. A selected world checks both specializations with distinct result types and defaults in library check and analyze. Native source IDs remain stable by appending the two-token intrinsic after collected declarations. The template JSON golden and resolved graph tests check existing graph identities. This evidence concerns resolver behavior only."""


@model
class KeylessDispatch(Component):
    ledger = use(Ledger)
