"""Phase 6 | Diagnostic triage against triadclosure.gyld.py"""
from gyld import Component, model, use


class Findings(Component):
    authority = """The owner asked for separate assessments of acceptance and rejection differences. These recommendations do not change language policy or authorize retirement. Line numbers refer to the 1457-call historical replay of 679c3983. The two inventories were checked against both diagnostic vectors and complete case membership."""
    acceptance = """Recommend retaining all 18 native outcomes under the prior rules cited in triad.gyld.py and triadverdict.gyld.py. Thirteen reject independent errors or runtime values in constant slots. Three pass cleanly, including the two previously approved cases and preserved field rule. At default depth 92.5 and 100.1 return no errors but retain one pending obligation each and strict exit 3. Add permanent controls for 59.1, 59.2, 61.2, 82.1 and the low-budget limit for 92.5 before replacing historical oracles."""
    rejection = """Of 141 calls across 62 tests where both compilers rejected with different codes or multiplicities, recommend keeping 40, revising 74 and investigating 27. These counts measure calls and include diagnostic precision, origin and repetition. They are not counts of semantic defects. The largest revision group is 15 read-only collection diagnostics. Twenty review cases concern list siblings. Test independent fixes of each input error before judging the extra messages."""
    selected = """Line 1228, tests/test_renamer_syntax.py test_multiple_distinct_selected_renamers_are_ambiguous. The stored fixture produces two backend errors in Rust. Adding one valid PostgreSQL 18 store leaves E_RENAMER_AMBIGUOUS in Python but Rust accepts and emits two proposals in either import order. This changes acceptance in a repaired control and must be resolved before replacing that oracle. Preserve the historical distinction between repeated aliases to one symbol and distinct selected symbols. Compare garns/frontend/semantics.py and historical RenamerParserSyntax.md lines 142–143 as evidence. Require positive single-symbol and negative two-symbol tests with a valid backend. No resolver change made in this investigation."""


@model
class TriadTriage(Component):
    findings = use(Findings)
