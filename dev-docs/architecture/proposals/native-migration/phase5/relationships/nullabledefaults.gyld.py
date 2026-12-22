"""Phase 5 | NullableDefaults"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """DRAFT under constantplan.gyld.py steps 5 and 6 following validationinputsverdict.gyld.py, GARNS 38676f7 at GWZ 5d23726. Owner authorized existing-rule corrections for stored defaults in Rust, with synthetic tests and review records. Keep template admission, parser, applications, dependencies, SQL, graph wire format, conversion and precision policy unchanged."""
    contract = """Check absence separately from scalar evaluation. Inspect transparent targets, union arms, formats and applied or open optional constructors. Keep type errors and dependent obligations, including late binding of an unknown outer type. Reject nonnullable fields rather than treating Python 554569b acceptance of null on required Text as a new conversion rule. For nonempty homogeneous list literals with present items under optional elements, supply existing scalar and intent carriers while preserving declaration types. Recover individual item positions on list type failure. Do not synthesize an absent item value."""
    controls = """tests/test_nullable_defaults.py covers absent, present, nested, malformed and unbound cases. Compare all 13 pairs against 1080 previous diagnostics. Expect 9 pending optional failures and four present-list failures gone. Five Text intents (BoundedText255, TextAtMost20) with null retain rejection under E_CONSTRAINT. Prior Python probes also accepted incompatible mixed lists. Do not infer policies from these acceptances. [null] remains unsupported by homogeneous storage. Selected field default graph publication already fails for ordinary optional fields, so no value transport claim. See nullabledefaultsverdict.gyld.py."""


@model
class NullableDefaults(Component):
    ledger = use(Ledger)
