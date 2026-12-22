"""Review ledger and follow-ups to constantplan.gyld.py."""
from gyld import Component, model, use


class Ledger(Component):
    decision = """Accepted as a plan only at GARNS b4d19404ad252e454b111013e1f83e75b0f13390 and GWZ 1b0090b69faa54e40f8f628629b180d25f2acb1f after ConstantPlan-ReviewConsistency.md and ConstantPlan-ReviewSafety.md both reported GO. One blind round, no blocking findings or known escapes. Two P3 actions. Owner requested existing-rule implementation in parallel with separate graph fixes. No numeric policy, language extension, public interface change or Switch acceptance is implied."""
    numbers = """Consistency P3-1. Before numeric approval, explicitly decide mathematical versus lexical integrality after exponent scaling. Recommend mathematical equivalence. Under the proposed exact-integer Float64 rule reject 9007199254740993, 9007199254740993.0 and 9007199254740993e0 equally. Require 125e-2 to yield exactly 1.25. Bound exponent work before allocation. Record the owner ruling before activation."""
    labels = """Safety P3-1. At the object checkpoint require full static traversal of a.b, reject inaccessible or unknown b and test computed a[i] against static-path admission. Never truncate to a. Keep unsupported shapes explicit. Both P3 actions remain tracked until verified in their respective checkpoints."""


@model
class ConstantPlanVerdict(Component):
    ledger = use(Ledger)
