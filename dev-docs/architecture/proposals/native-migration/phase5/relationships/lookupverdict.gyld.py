"""Focused acceptance for lookup.gyld.py only. The separate ordering verdict.gyld.py remains in force."""
from gyld import Component, model, use


class Disposition(Component):
    status = 'Accepted at GARNS 215a79ff55ab38b7d39ed0aa656e996d3769512b with GWZ 76737143efae13e92c28bae83f158d1f2f3c3196 after Lookup-ReviewCode-4.md and Lookup-ReviewState-4.md reported GO. This accepts the focused static query resource field and inverse lookup correction only.'
    ledger = 'Four peer-blind rounds. Round one at 449cd06 reported two local P2 findings on rowless endpoints and stripped projections. Round two at 7b0d2e6 reported two P2 findings on ambiguous alias and projection spellings, including one architectural classification. Replaced spelling inference with the explicit projection arm. Fresh reviewers at 9bbce3d closed all four and State found one local P2 on unnamed shared inheritance. The final local correction preserved the existing wire contract. Both reviewers independently closed all five findings at 215a79f. No known post-acceptance escapes. See the Lookup-Review reports and Lookup-RemPlan dispositions in this directory.'


class Verification(Component):
    candidate = 'GARNS 215a79ff55ab38b7d39ed0aa656e996d3769512b, GWZ 76737143efae13e92c28bae83f158d1f2f3c3196. Verified all 15 changed code and test paths against the temporary release build copy with the historical causal include. Both graph generator checks passed, Taut 0.11.1.'
    tests = '91 focused tests and 1130 Python unit tests passed. Offline locked release garns_engine and garns_resolver --tests --no-fail-fast passed 569 tests. The intermediate 7b0d2e6 run had 568 passes and one clock failure for constraints with probe 256 to 1024 at 0.0733 to 0.4960 seconds. The same unchanged timing check passed on this candidate. No performance acceptance implied. All 834 reviewed variadic cases replayed, 152 gap rows including 27 superseded.'
    clean = 'Offline release cp310-abi3 macOS arm64 wheel SHA256 4cc1aea2c9bfa38fc4b8ca25ddcf14a3fe173b583066e3f586f39a6a26fff509 installed alone in fresh CPython 3.13.12. 149 tests passed with Lark, garns.frontend, garns.values and garns.resolved_graph.adapter imports blocked. Suite counts overlap.'
    reproduction = 'In the installed wheel, replayed Relationship-External-Replay.md with S imported from shared.garns in both file orders. Declarations alone complete. Adding query q(){select {S.d.Rows.kids}} or query q(p:identity[S.d.Rows]){select {p.kids}} produces E_INVERSE_AMBIGUOUS with both left0.garns and right.garns creation sites. Single match tests check dependency and exact list element identity live and after import.'


class FollowUp(Component):
    limits = 'Use the matching rebuilt extension and generated bindings for the new projection expression arm. Legacy plain reads retain their spelling. A coherent substitution of an entirely different valid graph cannot be authenticated by structural import. See verdict.gyld.py for the separate unresolved external enumeration order issue. No change to the Switch HOLD, prior performance and conformance gates or Phase 6.'
    other = 'Typed resource Rows {identity Text} works for inverse lookup in library and analysis. Its declaration alone still raises E_GRAPH_UNSUPPORTED in build/application.rs, so investigate publication independently. The broader from/show and component contract examples in investigation.gyld.py remain separate. The synthetic Rows.identity pseudo-member still returned E_MEMBER versus Python success. Investigate pseudo-members separately from ordinary row fields.'
    shared = 'Code review reports E_MEMBER on ordinary F.y.Children when Y publicly shares x and X publicly shares p, although inverse discovery succeeds. Investigate transitive ordinary shared-member lookup separately. State observed historical Python recursion on inherited protected access, limiting comparison.'
    historical = 'The retained Python resolver reported E_INVERSE_ROLE for identity parent:Rows {inverse kids} on lookup. Rust follows the previously adopted equivalent relationship spellings in result.gyld.py. Preserve this discrepancy for Switch adjudication rather than changing syntax or historical evidence.'


@model
class RelationshipLookupverdict(Component):
    disposition = use(Disposition)
    verification = use(Verification)
    follow_up = use(FollowUp)

