"""Phase 5 | Carrier73"""
from gyld import Component, model, use


class Ledger(Component):
    basis = """Follow-up to delta73.gyld.py and required73verdict.gyld.py at 4690688. Seventeen synthetic probes in the release wheel gave identical check and selected analyze dispositions, zero reported dependent obligations. Evidence only. No new rule approved."""
    cases = """C1 with intent A:Integer requires $>=0 and intent B:A requires $<=5. Defaults 1, -1 and 99 all pass A, all fail B with E_CONSTRAINT. A single layer therefore accepts -1 at checking time, while B rejects even 1. This establishes no runtime validation result. E5 with distinct Text-based A and B and a pure Boolean test function, Text to Text and A to A pass. A to Text, Text to A, A to B and A to Integer fail E_ARGUMENT_KIND. G2 with distinct Integer intents, row-field equality to a parameter succeeds for A versus A and fails E_TYPE for both A versus Integer orders, A versus B and A versus Text."""
    proposal = """Decide whether literal predicates provable at check time must be enforced there and how to retain checks that require runtime data. Resolve each layer in its own environment. Preserve the nominal destination and every requirement. Test the inner and outer boundaries independently, dependent arguments, failed dependencies and runtime-only calls. Separately consider outward use of a validated value as its base for host arguments and comparison. Keep reverse admission and sibling assignment strict. Do not globally erase nominal types. These decisions affect parity, outside the required relationship fix."""


@model
class Carrier73(Component):
    ledger = use(Ledger)
