"""Phase 6 | Ownership checkpoint following ownershiprepair.gyld.py"""
from gyld import Component, model, use


class Verdict(Component):
    approval = """GO for the ownership checkpoint. Ownership-ReviewCode-2.md and Ownership-ReviewState-2.md reviewed GWZ 12ddf4d9b4e26c58684644a4326a42ac7562374f / garns 7f3a8986d14f1740ac1276f4d62ea2b931a0a7f6 and the test-only supplement 223746a4591a98fa6b6627676ff85aafccae1a76 / f23d2b23114137b6413e886d702435497803ce98. The five distinct findings closed and the unchanged selected_audit_subjects regression passes."""
    results = """Offline locked release wheel SHA256 bfb397538b05ba678bd44373bd484c9fbc90e3dc57206a37f277b7cafb097699. Passed 833 release Rust tests across syntax, resolver, engine, decl and values, plus the supplemental inspection permission cache-order test in a debug rerun. Passed 1448 unit tests, 1429 historical tests, 539 installed tests blocking legacy imports and seven public corpus tests including all 26 application expectations."""
    replay = """Compared 1457 paired calls with the empty shape checkpoint. All 13 positive ownership cases complete under repeated strict checks. Nine previously missed errors now match Python and five existing rejections now have matching diagnostic code vectors. No other vectors changed. Both clean 669, equal rejection codes 507, differing rejections 189. Rust alone reports diagnostics on 72, Python alone on 20. The 92 remaining presence differences include earlier dispositions."""
    limits = """Phase 6 stays open. Keep the historical reference. This comparison concerns diagnostics. A type-only selected control can fail coverage for an unused relation while its graph and ownership checks pass. Include an actual read when checking successful coverage. The earlier root.valid() predicate still needs separate unsupported-body triage. This batch establishes world restrictions on references and aliases without claiming full executable parity."""


@model
class OwnershipVerdict(Component):
    result = use(Verdict)
