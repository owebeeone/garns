"""Phase 5 | NullableDefaultsVerdict"""
from gyld import Component, model, use


class Ledger(Component):
    decision = """Accepted nullabledefaults.gyld.py at GARNS adad0a5a7549847a58a0b7c7a16e3f5d884f7a9a and GWZ 0e48a0134fdf892a31c528fad1bfd01abd1e19fd after NullableDefaults-ReviewCode-2.md and NullableDefaults-ReviewState-2.md independently reported GO. Two blind rounds. No open findings or known review escapes on this scope."""
    history = """At 8df8814 both axes reported NO-GO. NullableDefaults-ReviewCode.md P2-1 showed a pending first item hid an invalid second one. NullableDefaults-ReviewState.md P2-1 showed alias wrappers blocked admission. NullableDefaults-RemPlan.md combined them. Both reviewers reproduced the fixes, including both item orders, transparent list wrappers and negative positions."""
    verification = """Verified all changed native and test inputs against the isolated release build. Locked offline engine, decl, values and resolver passed 623 across 78 binaries including 22 graph fixtures. Python 3.13 installed suite passed 270 with retired imports blocked. Unit passed 1250. One first-round flat parser timing ratio of 10.13 exceeded 8 during concurrent tests. Unmodified suite passed separately on both candidates. Both public application readers still report 26 assertion failures."""
    results = """Full comparison with validationinputsverdict.gyld.py removes 9 pending optional failures and 4 present-list errors. Five nonnullable Text intents now fail at the default with E_CONSTRAINT. Only declaration identity fields otherwise changed. 1067 diagnostics, 2289 pending and all 26 exits nonzero. Repeated scans agree. An absent element inside a list still lacks a constant representation. Selected field-default graph publication fails on ordinary optional controls too. Neither is authorized for a new representation here. See constantbalance.gyld.py for remaining decisions."""


@model
class NullableDefaultsVerdict(Component):
    ledger = use(Ledger)
