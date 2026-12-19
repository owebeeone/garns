"""Focused literal checkpoint. Read result.gyld.py and ../verdict.gyld.py."""
from gyld import Component, model, use


class Disposition(Component):
    status = 'Accepted at GWZ f6abb6cf2e2a22243fbba4519fe9918dbb98f642 and GARNS 45adf432ce35710580279e29073a9d7814c6b1d5 after Literal-ReviewCode.md and Literal-ReviewState.md independently reported GO. This accepts only the scoped Rust importer correction and tests. Both reviewers verified the prior Code P2-4 and State P2-6 reproductions closed.'
    ledger = 'One peer-blind Code and State round for this owner-authorized follow-up. No P0 through P3 findings in scope, zero remediation rounds and no known release escapes. No change to the historical publication verdict. Overall Switch remains on hold for the separate conformance, variadic, parity and performance gaps in ../verdict.gyld.py. No Phase 6 authority.'


class Evidence(Component):
    contract = 'The string syntax arm now requires a linked text value unconditionally outside raw binding heads. If present, the result type must agree with the scalar category. Empty text, quotation escapes and normalized Unicode retain their exact expected SQL in live, restored and optional-type-omitted controls. Corruption checks cover strings, integers and both Booleans. No language evaluation or source authenticity claim.'
    native = '43 release Rust tests passed across application_graph, resolved_graph, resolved_graph_rules_probe, resolved_graph_direct_rules_probe and resolved_graph_oneof, offline and locked. Rustfmt and changed-source whitespace checks passed. The four historical consumer suites passed all 53 tests live and with graph reimport. Replaying the 31 cases produced the committed ../cases.tsv unchanged.'
    wheel = 'Release macOS arm64 abi3 wheel SHA256 4b626f25e982b17d86126bfc94796a71c6a067e31bc42a3c680b93abda7b2ad3. Fresh CPython 3.13 install passed 120 tests blocking Lark, frontend, values and legacy graph adapter imports, including 22 pinned cases. Repeated the isolated 27 methods covering all 31 rows as described in ../verdict.gyld.py Verification in both modes. All passed.'
    unit = 'Full Python unit run passed 1101 tests with the release extension and historical fixture dependencies. Five CLI assertions initially failed to locate the development extension during a concurrent wheel build. The CLI suite passed separately and the full run passed after the build. A separate wheel rerun required the installed extension on PYTHONPATH for test_native_selected because its -S subprocess excludes site packages.'


class FollowUp(Component):
    producer = 'The Code reviewer found that a raw tab inside a quoted string can reach live SQL generation without a literal edge. See native/resolver/src/resolved_graph/build/publication.rs lines 365 to 370. A failed decode leaves structural syntax, so lowering fails before reimport. Investigate native validation or correct decoding under the language contract, including escaped-tab controls. This producer issue lies outside the authorized importer fix and does not block its acceptance. No producer changes made.'


@model
class LiteralVerdict(Component):
    disposition = use(Disposition)
    evidence = use(Evidence)
    follow_up = use(FollowUp)
