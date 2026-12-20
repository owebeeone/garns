"""Focused decision under result.gyld.py. See ../../switch_checkpoint.gyld.py for the separate phase gate."""
from gyld import Component, model, use


class Disposition(Component):
    status = 'Accepted at GARNS e29867a27380f5cfab9e9e2d5cd284c20a0407f9 and GWZ fdb3b12d67e191412b607401b11496785d5cb5ab after Lexical-ReviewCode-3.md and Lexical-ReviewState-3.md independently reported GO. This closes the inherited nested selection blocker in ../verdict.gyld.py only. The Switch exit is still on hold.'
    baseline = 'GARNS 30670ce38d348b83ce4e3c87f2e1f0a25ea7d539 at GWZ b9a8273c9812b766743d1a7a034fe12743dc98d0. Three peer-blind review rounds, two merged corrections. Fresh pairs replayed prior reports because projection call paths changed. Four P2 reports on two local defects during review. All closed. No P0, P1, P3 or known release escapes in scope.'
    first = '38fed17 at eb8be92. Both axes verified original Code P2-6 and State P2-5 closed by sharing the binding merge with ordinary selection. Lexical-ReviewCode.md and Lexical-ReviewState.md both reported P2-1 on inheritance from an enclosing module formal. See Lexical-RemPlan.md.'
    second = '48c8618 at 623160e. Relative input paths closed P2-1. Both -2 reports found P2-2 when the actual is itself a nested module. See Lexical-RemPlan-2.md. The final correction projects lexical parents relative to the actual, preserving nearer bindings and handling signature failures.'
    final = 'Both -3 reports verified all six inherited and direct pairs independently. Original caller columns are 220 and 246, and 224 and 248. The regression tests in tests/test_switch_goldens.py check primary code and position and ordered owners and forwarding notes in both root orders, live and reimported, and distinct library diagnostics. The new cases each failed before their correction.'


class Verification(Component):
    tests = '31 focused Python tests passed in test_switch_goldens and test_library_check. Full tools/run_tests.py unit passed 1110. Offline locked release cargo test -p garns_engine -p garns_resolver --tests --no-fail-fast passed 568. native/conformance/phase6/variadic.py --replay passed 834 reviewed cases. The temporary build matched the changed Rust and test sources and supplied the historical causal contract per Phase 1 Reproduction.archive. No pin or threshold changes.'
    wheel = 'Clean offline CPython 3.13.12 macOS arm64 abi3 wheel SHA256 8d002bf65cb0919ec5a42cafb8a2e57c6fbb9f58e4857fd94a87e44cc12eda46. Passed 129 tests with Lark, frontend, values and legacy adapter imports blocked in the test process. Test modules under tests/ were test_switch_goldens, test_native_switch, test_switch_review, test_graph_publication, test_concepts_graph, test_native_application_graph, test_native_selected, test_library_check, test_pack_syntax, test_native_parser and test_native_reopen.'
    follow_up = 'Both reviewers observed E_ARGUMENT_KIND during whole-library checking with a variadic nested K. In the K regression prefix change K to K[...Vs] and .K to .K[] and omit Test. Confirmed column 207 on both the prior review4 extension and this candidate. The original K control has no diagnostic. Investigate the library admission rule for empty application on an unbound base separately. No evidence of lost caller origins or a new regression here.'


@model
class LexicalVerdict(Component):
    disposition = use(Disposition)
    verification = use(Verification)
