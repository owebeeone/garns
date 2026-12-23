"""Phase 5 | Switch exit after the applied alias redesign"""
from gyld import Component, model, use


class Decision(Component):
    status = """Phase 5 Switch accepted at GARNS b4fc0870ca455a987ea510a7d71455871ac71a58 and GWZ 2d00c2b8757f164268b77bf51a2778f3ed1737ed. SwitchExit-ReviewCode-14.md and SwitchExit-ReviewState-14.md independently reported GO on the same candidate. No outstanding P0 through P2. This supersedes the earlier Switch hold for that candidate only. The review grants no Phase 6 authority. No deletion, push or merge."""
    closure = """See switchexitaliasidentity.gyld.py, switchexitaliasclosure.gyld.py and SwitchExit-RemPlan-13.md. Both axes reproduced the unused record and plain alias gaps at c38af12. Each axis closed all three of its own findings after correction. All five alias criteria and A through C pass under the owner's Python sharing ruling. Direct and indirect cyclic arguments fail before access. Guarded recursive types survive. Both design addenda are addressed. A graph reader verifies structure, without reconstructing source intent. Member bindings alone cannot prove application status."""
    verification = """D and E under SwitchExit-RemPlan-9.md. Follow switchexit.gyld.py and ../../plan.gyld.py Switch and Review. Matched all tracked native Rust, TOML and lock files and tests/test_switch_fields.py to the isolated build. Used maturin build --release --offline --locked for Python 3.13 and cargo test --locked --offline --release --tests --no-fail-fast across garns_syntax, garns_resolver, garns_engine, garns_values and garns_decl. Passed 733 native, 57 focused switch and nullable, 1429 tools/run_tests.py unit, 394 installed, 499 blocked-route tests including the golden coverage. Counts overlap. Missing and stale installations returned 2 with actionable errors on all three commands. The 76-case matrix, 153 positive and 144 negative probes retained prior outcomes."""
    applications = """Both public application acceptance tests passed for all 13 applications. Two scans produced zero compiler diagnostics and pending obligations across 26 reports. Normalized reports matched c38af12 exactly. The separate reference coverage result remains exit 1 on selected analysis as before. All 13 published graphs completed exact JSON reimport independently with Python frontend available and blocked. No new application exclusions. Retain performancefollowup.gyld.py for deferred resolver and cross-platform measurements. This pass did not remeasure performance or exercise live database drivers."""


@model
class SwitchExitAliasClosureVerdict(Component):
    decision = use(Decision)
