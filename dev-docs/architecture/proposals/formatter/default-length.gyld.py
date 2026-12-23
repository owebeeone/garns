"""Shared addition follow-up | Length-constrained default values"""
from gyld import Component, model


@model
class DefaultLength(Component):
    scope = """The owner requested the fix for addition.gyld.py follow_up,
including dependent constants. This concerns stored text defaults in the
Rust resolver. Grammar, operator spelling and application sources stay
unchanged."""
    decision = """Measure the evaluated text in the active environment.
Use the existing Unicode scalar count after constant normalization for
direct Text and supported text formats. Logical length alone cannot prove
a format byte limit. An unbound value parameter or a concatenation using
one keeps a library obligation. Check the bound result separately for each
instance, including when multiple instances share a declaration."""
    evidence = """See tests/test_default_arms.py for exact limits, overflows,
optional aliases, normalization across the join, format restrictions and
multiple bindings. At length <= 6, both "fooABC" and "foo" + "ABC" pass.
Both the seven-character literal and the concatenated equivalent fail.
The original and formatted application checks pass for all 13 examples."""
    boundary = """Runtime values have no compile-time length proof. In a
synthetic record with x:Text, the checker accepts x + "ABC" as a runtime
default under a six-character bound. This does not establish whether the
write enforces that bound. Verify runtime enforcement separately before
relying on it. It does not block the constant-default fix."""
