"""Native migration planning checkpoint. Read alongside plan.gyld.py."""
from gyld import Component, model, use


class Decision(Component):
    status = 'Accepted at GWZ b9bb6cff4921a97ebb9d630d06edf3f2a487add1 and GARNS c6e9ec20e5f79b9603b59e606af0aad3268be0d1 after Migration-ReviewConsistency.md and Migration-ReviewSafety.md reported GO. Acceptance covers plan.gyld.py only. No implementation authorization.'
    review = '19 December 2026. One blind dual round, zero remediation rounds. No P0, P1 or P2. One P3 discovered during plan review by Consistency. No shared finding. No escaped defects observed at this checkpoint. Both axes identified the Python analysis route and the need for end-to-end measurements.'
    checks = 'Gyld structural capture with in-memory declaration keys yielded nine plan occurrences. Counted 22 native/resolver/tests/data resolved.garns.json fixtures and verified byte equality with corresponding native/oracle copies at the reviewed revision. This does not establish semantic parity, independent expectations or performance. No product gates run.'


class ParserDisposition(Component):
    finding = 'Consistency P3-1 remains open for Inventory. Confirmed garns/parser.py make_parser(grammar), parse_text(parser), parse_document(engine) and GARNS_PARSER_ENGINE can select Python parsing. Literal preservation conflicts with the owner mandate.'
    action = 'Inventory these routes explicitly. Seek owner disposition before Switch for custom grammars, supplied parsers and explicit Python selection. Test agreed results with Python parsing blocked. Do not silently ignore arguments or retain fallback. This does not block planning.'


@model
class MigrationVerdict(Component):
    decision = use(Decision)
    followup = use(ParserDisposition)
