"""Phase 5 | NumericDefaults"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """On 22 December 2026 the owner approved the recommendation after seeing the comparisons in constantbalance.gyld.py. For stored field defaults retain arbitrary precision Integer, admit exact integers and decimal literals for ExactNumber without binary conversion and allow nearest binary64 rounding of fractions for Float64. Reject overflow and nonzero underflow to zero. The owner subsequently deferred whether whole numbers that lose precision should ever be allowed to round. Retain rejection of those inputs as a conservative interim guard. No epsilon, tolerance or final precision-loss ruling. Keep integer to Boolean and Boolean to Text rejected. No new identity conversion, arithmetic, remainder, runtime predicate, union preference, ++ or object policy was requested."""
    scope = """DRAFT implementation checkpoint after GARNS 511f737 GWZ 00aed47 under constantplan.gyld.py steps 3 and 4. Change only GARNS Rust stored default validation, synthetic tests, evidence and managed pins. Unchanged parser, data model, graph schema, Python integration, applications, SQL and dependencies. No release, push or retirement. Keep aliases, guards, value parameters and ordinary expressions on their existing paths."""
    precision = """Interim interpretation of integer exactness under constantplanverdict.gyld.py P3-1 uses mathematical integrality after exponent scaling. Preserve signed zero, finite subnormals and original spelling. Do not allocate zeros proportional to an exponent. For 9007199254740993, the .0 and e0 spellings have the same rejection as bare digits. Test 125e-2, ties, extremes, a huge exact coefficient, negation, optional, format, intent and generic targets."""
    boundary = """Constant in native/values/src/value.rs has Integer, Boolean, Text and List only. Stored field modifiers are already unsupported for graph publication in resolved_graph/build.rs, including ordinary Integer controls. Preserve precise source as the existing checked document token and sign. Use a transient decimal view for validation and test the binary value independently. No new persisted representation or interning. Extending constant identity, bindings, serialization and Python readers still requires the separate representation review."""
    evidence = """From the unchanged 1067 diagnostics expect 65 decimal rows and 54 integer numeric mismatches removed. Compare both modes and keep the twelve unrelated scalar mismatches, runtime numeric rules and other residuals separate. Repeat installed tests with legacy paths blocked, locked Rust, unit and 13 public application pairs. See numericdefaultsverdict.gyld.py."""


@model
class NumericDefaults(Component):
    ledger = use(Ledger)
