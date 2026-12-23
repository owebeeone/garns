"""GARNS | Text addition decision raised during formatter planning"""
from gyld import Component, model, use


@model
class TextAddition(Component):
    ruling = """The owner chose + for text concatenation instead of requiring a
distinct operator. Teach Text + Text in the style guide and examples. Preserve
numeric addition and reject mixed text and number operands without coercion.
This revises the spelling direction in ../native-migration/phase5/relationships/textconcat.gyld.py.
The earlier record remains evidence of the implementation at that time."""
    evidence = """At d81e445 native/values/src/evaluate.rs already accepts both
spellings for constant text. The grammar assigns them different precedence.
Two tracked Open edX files use ++ in stored defaults and a record rule.
Constant evaluation alone does not prove all expression paths accept +."""
    compatibility = """Owner follow-up. Keep the existing ++ syntax and behavior
through Phases 5 and 6. Emit only + for text concatenation in generated GARNS
and formatter output. No removal date is approved. Preserve original source
when reporting diagnostics or reproducing historical evidence."""
    transition = """Implement the formatter rule in plan.gyld.py and inventory
GARNS source generators. Test both spellings in constant and runtime contexts
before switching output. Compare normalization, mixed-operand errors, operator
grouping and selected bindings. Regenerate affected examples on copies and
compare check and analyze results against the baseline. Keep generation evidence
in sync with approved source updates. No change to either phase's exit gates."""
