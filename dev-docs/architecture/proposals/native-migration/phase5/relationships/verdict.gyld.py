"""Disposition of result.gyld.py and the relationship finding in ../switch_checkpoint.gyld.py."""
from gyld import Component, model, use


class Disposition(Component):
    status = 'NO-GO for focused relationship publication at the Verification tuple. Relationship-ReviewCode-4.md GO and Relationship-ReviewState-4.md NO-GO. One confirmed local P2 remains. No acceptance, no post-acceptance escapes recorded. Retain the previous Switch HOLD.'
    rounds = 'Four peer-blind review pairs by round, with replacement pairs after rounds one and two for compatibility and wire changes. See Relationship-ReviewCode and Relationship-ReviewState reports and the three Relationship-RemPlan records. Round one at 224b063 had four P2 reports on three defects involving aliases and keyword names. Round two at 195f92b closed those and added three reports on two defects involving target scope and shared identity types. Both axes closed these in round three at 9611ac3. Round three Code found one local ordering P2. The exceptional third local correction resolved the world case. Round four State reproduced the same cause outside world inventories.'
    blocker = 'Accept round four State P2-1 as blocking. Relationship-External-Replay.md reproduced on the installed wheel. Two external providers have identical field paths and origins and neither gets a world inventory position. Arena order breaks the tie and can change on import. The shared target survives but inverse_fields changes from [0, 1] to [1, 0]. This violates Switch ordering fidelity.'
    next = 'Stop at the review-loop correction cap for owner disposition. Recommend a separately scoped correction giving external fields stable order from graph facts preserved across transport, with the external replay as a regression alongside the world case and a fresh dual review. No waiver or wider implementation authority inferred.'


class Verification(Component):
    revision = 'GARNS 5362ab8d8bb4e36330917b25da40e9fc056697d7 with GWZ 9ad71ee2118dc3378c5e80febbedc82549ec63a9. Compared all 19 changed product, generator and test paths byte for byte against the temporary build copy, with the historical causal contract available at its compile-time include path. Both graph generator checks passed with Taut 0.11.1.'
    suites = 'Offline locked release cargo test for garns_engine and garns_resolver --tests --no-fail-fast passed 569 tests. tools/run_tests.py unit passed 1121. The focused graph suite passed 82. The variadic replay passed all 834 reviewed cases. These overlapping suites do not disposition the 152 gap rows.'
    installation = 'Offline maturin release wheel cp310-abi3 macOS arm64 SHA256 be79d17c7f52e2c3ce02f6effc1cc8046a4208376405a563c94a8db874f4e552 installed alone on fresh CPython 3.13.12. 140 tests passed with Lark, garns.frontend, garns.values and garns.resolved_graph.adapter imports blocked. Graph binding API 4 requires rebuilding older extensions.'
    checkpoint = 'Replayed ../switch_checkpoint.gyld.py Findings in the installed wheel for both a world and a component. Text produced zero checked relationships. Plain identity[Rows] and identity[Rows] inverse children deletion cascade each produced one. All six completed without diagnostics and round-tripped equal JSON. tests/test_graph_publication.py checks the actual targets, type sharing, properties and inverse fields in both views, including cycles, shared providers and separate instances.'


class FollowUp(Component):
    independent_alias = 'Round three State observation reproduced. Add unused alias Parent=identity[Rows] to the Text control. Analysis completes and publication raises E_GRAPH_UNSUPPORTED for contextual declaration kind, also with identity parent:Rows. The parent:Parent control completes. Investigate standalone alias publication before Switch acceptance. The Text failure is independent of relationship edges.'
    analysis = 'Both the baseline and candidate analysis rejected parent:optional identity[Rows] inverse children deletion cascade with E_CONSTANT_RUNTIME and a ChildData[public component P:ParentData.Surface] parameter used as identity[P.Parents] via ChildData[a] with E_CONSTRAINT. These examples do not reach checked publication. Investigate language validity and diagnostics separately. Trailing optional and relationship block optional are covered here.'
    limits = 'This contract publishes metadata. It does not execute deletion or inverse queries. Import validates consistency within the graph, not correspondence to unavailable source. The focused checkpoint does not settle the remaining Switch criteria in ../switch_checkpoint.gyld.py, including full route and output evidence, scheduler dispositions, performance comparison and independent whole-phase review. Phase 6 remains on hold.'


@model
class RelationshipVerdict(Component):
    disposition = use(Disposition)
    verification = use(Verification)
    follow_up = use(FollowUp)
