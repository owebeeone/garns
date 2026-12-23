"""Phase 6 | Constant admission checkpoint and follow-up to panic.gyld.py Questions"""
from gyld import Component, model, use


class Decision(Component):
    verdict = """Panic-ReviewCode.md and Panic-ReviewState.md both GO with zero findings for GARNS 16000cf40a6cf7915a19fca83a80b35d17525662 and GWZ 353edade12c280090060e0e8da86f8cb314c29dd. Accept this repair and triage only. Phase 6 remains open under ../plan.gyld.py Retirement. Preserve Python implementations and test oracles."""
    authority = """Follow-up investigation after the two reviews. No fresh language decision needed to pursue parity on IDs 51 and 8. The baseline deliberately constructs a structural record for an empty object literal in type position in garns/frontend/templates.py resolve_type, covered by test_frontend_native_templates. Preserve that contextual rule without making arbitrary runtime objects types. In garns/frontend/collections.py check_read and test_collections, a live question reading a source or view requires a positive bound and rejects composite selections. Preserve these restrictions for parity. Allowing composites with proven bounds would be a separate language extension requiring owner approval. These are recommendations based on historical behavior, not new language rulings."""
    probes = """In a question selecting source S, both compilers accept S bounded 5. Rust accepts S alone, S bounded 0 and first_of with either one or both branches bounded. Python rejects all four. A fully bounded union is rejected in both, Rust reports unsupported. Additional probes are outside the 268 count. Within the 81 declaration body differences, 17 read recipes, 15 mutate recipes, 16 profiles and 13 trait cases account for 61. A generic trait alone passes. Adding a fixed trait specialization triggers unchecked declaration body even without an alias consuming it. Bare generic recipes and profiles reproduce that message without specialization. See native/resolver/src/resolved_graph/build/library.rs."""
    priority = """Start with silent conformance and completion failures such as IDs 76 and 99, then isolate body support from dispatch. Check ID 15 transport before revising old negative tests. Keep the separate private audit gap in entry.gyld.py open. No change to the remaining 268 cases in this checkpoint."""


@model
class RetirementPanicVerdict(Component):
    decision = use(Decision)
