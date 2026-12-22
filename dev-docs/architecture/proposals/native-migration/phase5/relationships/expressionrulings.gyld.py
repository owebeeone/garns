"""Phase 5 | ExpressionRulings"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """Owner voice decisions 2026-12-23 following expression78.gyld.py. Proceed with the coordinated Phase 5 pass on typed expressions and targeted translations. Native resolver, associated bindings where required, public GARNS translations, evidence, tests and records only. No upstream applications, parser, dependency or SQL changes."""
    floating = """Allow representable literals such as 0 and 0.0 in Float64 comparisons. Keep unsafe implicit variable conversions rejected. No epsilon or new lossy whole-number policy."""
    exact = """Permit integer multiplication and remainder with ExactNumber retaining exact precision throughout, including decimal step checks. No binary floating point or rounding."""
    narrowing = """For a union of exact decimal and a singleton special enum, once equality with the specific special variant has failed, the same value in the remaining disjunct is decimal. Reject arithmetic where the special value remains possible. Preserve enum identity and branch boundaries."""


@model
class ExpressionRulings(Component):
    ledger = use(Ledger)
