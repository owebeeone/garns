"""Phase 5 | Second SwitchExit publication remediation"""
from gyld import Component, model, use


class Disposition(Component):
    prior = """NO-GO on GARNS 08626c6f1432369cc47b3a97daf9bd48969e89b2 and GWZ e7aa2756d7e5ccdd134d8a401b4f57f979f3949f. SwitchExit-ReviewCode-2.md and SwitchExit-ReviewState-2.md replayed and closed the seven original counterexamples. Both identified additional local counterexamples under the same Switch contract. See SwitchExit-RemPlan-2.md for the disposition of each. All 13 public graphs completed and reimported with equal JSON twice, including with Python semantics blocked. Both application corpus tests passed across 13 entries. All 26 normalized reports matched the prior release. Passed 719 Rust, 1378 unit, 388 installed and 448 blocked-route tests. Six missing or incompatible extension probes exited 2 with installation guidance. Revalidated the existing work and order receipts from switchexitverdict.gyld.py against their digests."""
    current = """DRAFT second remediation under the same owner directive and scope as switchexitrepair.gyld.py. Use checked modifiers and use-field facts, publish evaluated guard requirements with the bound row, and reuse record_reference and provider validation for source and view rows. Validate bracketed identity arguments structurally, without manufacturing paths. Preserve admitted integer observations in Float64 conditionals and verify representability on import. This supersedes the static-path and binary64 zero-only limitations of that draft. Contextual exact-union literals beyond zero and arbitrary expressions as identity arguments are not established by this repair. The original checker remains responsible for semantic admission. Parser, dependencies, Python product, applications, SQL and Phase 6 remain outside this patch."""
    review = """Replay all seven second-round examples and malformed or rejected controls in tests/test_switch_fields.py, tests/test_composed.py and native/resolver/tests/selected_record_publication.rs. Require both reviewers to verify closure independently. Verify the clean release, blocked routes and 13 public graph round trips on the committed product. Existing performance disposition stands. No acceptance is implied before the merged verdict."""


@model
class SwitchExitRepairTwo(Component):
    disposition = use(Disposition)
