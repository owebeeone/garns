"""Phase 5 | Switch exit decision, first consolidated review after route reconciliation"""
from gyld import Component, model, use


class Decision(Component):
    verdict = """NO-GO at GARNS 1b8c331886a9f1efcc69a89668baf5ff8f561d57 and GWZ 8885fd2155e2d644852a3498ec9372a6f46a4e36. See switchexit.gyld.py, SwitchExit-ReviewCode.md, SwitchExit-ReviewState.md and SwitchExit-RemPlan.md. One review round and no remediation applied. Phase 4 remains the last accepted phase. No product edits, release or Phase 6 retirement authorized by this review."""
    findings = """Seven P2 reports covering five distinct blockers in checked graph publication. Both reviewers reproduced ordinary field modifier rejection and concrete generic record rejection. Code additionally found documented members. State additionally found cross-scope record ownership and typed identity. No P0, P1 or P3 reports. The generic case requires particular scrutiny of bound identity separation. Scope any correction to preserving actual checked observations. Do not infer a new public default-value API from field access parity."""
    verification = """Earlier query and self-relationship controls now round-trip. The installed 442-case route exercise and six installation failure traps are detailed in switchexit.gyld.py. Final resolver replay passed 102 work pairs and 1224 order checks, combining 100 direct generators with both partitioned supports cases. Validated work digest 49b0b2d69355436f588a581f01fc2f69558b4f09031a5b715a78f8a44afc5307 and combined order digest 24bf4e194123a88151d1f73454ce36b24cc3f5f8e218144209cd76058d0779ca. These passes do not resolve graph consumer failures."""
    impact = """Additional lane-owner observation outside the two reviewers' finding counts. With the same committed examples/public-applications/coverage.json entries and main.garns files call garns.resolved_graph.resolve_garns on each absolute entry. The isolated wheel fails all 13 before returning a graph. Plane and Documenso reach the contextual declaration rejection in native/resolver/src/resolved_graph/build.rs. The other 11 reach the selected component declaration rejection in build/application.rs. Phase 4 Python c1e0141 returns a graph for 12. CAPE uses subsequent keyless syntax and fails Python parsing, so no historical regression claimed there. This measures graph acquisition only. All 26 check/analyze subchecks still pass. Reduce the two rejection paths separately and verify the 12 parity cases, with CAPE tracked separately. Their overlap with the five review defects remains unknown. No production deployment escape established."""


@model
class SwitchExitVerdict(Component):
    decision = use(Decision)
