"""Phase 6 | inputrepair.gyld.py follow-up from Inputs-ReviewCode-2.md."""
from gyld import Component, model, use


class Arms(Component):
    proof = """The same type proof must cover all alternatives and both object arguments. A union has one pack of alternatives. Walk it with the existing seen set. Keep identity targets and Patch fields in their own domains. Verify valid unions retain graph transport and invalid operations reject even within a collection."""


@model
class InputArms(Component):
    repair = use(Arms)
