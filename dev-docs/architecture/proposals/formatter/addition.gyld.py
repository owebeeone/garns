"""Formatter follow-up | Shared addition resolution"""
from gyld import Component, model


@model
class Addition(Component):
    scope = """Owner requested shared operator resolution and rerunning the
formatted application checks after native-verdict.gyld.py identified the
Open edX runtime mismatch. Applies to the Rust values and resolver crates
and synthetic regression tests. No application edits, grammar change,
operator retirement, dependency change or Phase 6 acceptance decision."""
    rule = """Choose the operation from the operand types. Text + Text and
Text ++ Text concatenate. Numeric + keeps the existing arithmetic rules.
No implicit conversion between text and numbers. Only fold known constants.
Keep the dependency of T + "ABC" for a constant Text parameter T until the
binding supplies its value. A runtime operand requires runtime evaluation
and cannot supply a constant argument. Check every operator in a flat sum
so that a text subtraction cannot slip through."""
    evidence = """tests/test_constant_concat.py checks separate instantiated
target names and rejection of runtime input during selected analysis.
tests/test_expression_rules.py exercises runtime text, arithmetic, invalid
chains and graph reimport. Fresh installed release wheel, isolated copies
of the same 250 inputs as native-verdict.gyld.py, second formatting pass
identical. Both application checks in corpus_tests/test_public_applications.py
pass across all 13 applications on originals and formatted copies, including
the formerly failing Open edX rule."""
    follow_up = """Separate constraint proof limitation. In an intent over
Text requiring length($) <= 6, a stored default "fooABC" succeeds while
"foo" + "ABC" and the equivalent ++ expression yield E_CONSTRAINT in both
modes. The proof in analysis/defaults/arms.rs recognizes a string literal.
Investigate proving bounds from evaluated text with negative controls for
overflow. This does not block the formatted applications or require any
change to operand selection."""
