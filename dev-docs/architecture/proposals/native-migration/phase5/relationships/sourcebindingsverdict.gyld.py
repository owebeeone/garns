"""Focused disposition for sourcebindings.gyld.py after combinedruntimeverdict.gyld.py."""
from gyld import Component, model, use


class Ledger(Component):
    candidate = 'GARNS cabf050e9e4206775931bcaaa0c8525c6d0dd0af and GWZ 2d795dc785bdfddeb93e78a99e4da22e9c353218. Baseline 27caf14 and e7387a7. The focused object covers checked existential source graph recovery only. Preserve the historical CombinedRuntime verdict.'
    first = 'SourceBindings-ReviewCode.md and SourceBindings-ReviewState.md on 7b5d04c and 0c5cf9e closed CombinedRuntime Code P2-6 and State P2-2. Both NO-GO. Five P2 findings in three groups. World aliases, inherited intermediate steps and intermediate visibility. SourceBindings-RemPlan.md led to 8047329 and c668f1f. Capture forwarded aliases against the engine member key because lexical path aliases return the target term directly.'
    second = 'Fresh Code and State reviewers for changed engine call graph. SourceBindings-ReviewCode-2.md and SourceBindings-ReviewState-2.md closed all five. Both NO-GO. Four P2 findings in three groups. Intermediate share filtering, equivalent aliases and share labels colliding with direct names. SourceBindings-RemPlan-2.md led to 2fe2535 and 8324775. Keep synthetic sharing separate from direct names, compare forwarded target identity and constrain intermediate creations by their provider.'
    third = 'SourceBindings-ReviewCode-3.md and SourceBindings-ReviewState-3.md closed the four prior findings. Both NO-GO. Two further P2s, detached traversal into an inventoried provider and terminal aliases choosing different resources on one module. Both classified local. Applied the explicit non-architectural third correction in review-loop Step 5 item 6 per SourceBindings-RemPlan-3.md. No further rounds.'
    final = 'NO-GO. SourceBindings-ReviewCode-4.md GO, SourceBindings-ReviewState-4.md NO-GO. Both closed prior counterexamples, including both CombinedRuntime P2s. One new local State P2-1 remains. No acceptance or post-acceptance escapes.'


class Remaining(Component):
    evidence = 'Independently reproduced State 4 P2-1 on the final wheel. With shared inherit a exposing x, exists x.L drops the alias choice between m.Links and m.Others. JSON reimport rejects the intact graph in both visibility orders. Explicit a.x.L succeeds in both. All four semantic reports pass but analysis exits 1 for incomplete coverage on the unused sibling, independently of import.'
    next_step = 'Recommend a focused follow-up on checked_graph_source in runtime/query.rs. Follow the resolved first component even if direct lexical lookup misses it. Require both spellings, reversed visibility, independent alias and resource swaps and fresh review. The review limit is exhausted. No authorization from this recommendation.'


class Checks(Component):
    native = 'Compared all ten native files to the isolated copy. Locked offline release engine and resolver tests passed 599 plus one filtered inner rerun, including 12 source binding tests and 19 runtime parity tests. No failures or ignored tests.'
    installed = 'Isolated offline release wheel on Python 3.13. Unit 1235 and installed 255 passes. The installed subset blocks Lark, Python semantics, values and graph adapter imports. Compared 39 synthetic live and reimported states and rejected both standalone sibling redirects. The focused Rust tests also compare canonical serialization.'
    boundary = 'Uses existing JSON fields. Old existential paths lacking the new binding links require regeneration. Structural checks detect conflicting links and cannot establish authenticity against coordinated rewrites. One opposite-visibility fixture with an unused sibling passes semantic checks but has incomplete reference coverage and analysis exit 1 on both the old and new wheels. Preserve coverage policy. Add an explicit sibling read when testing complete coverage separately.'
    corpus = 'All 13 pairs reproduced the prior diagnostics byte for byte in source-qualified scans across all four candidates. Still 838 check and 584 analyze diagnostics, 2289 pending, 26 failed application assertions. Continue tracking external resource types and callback signatures per combinedruntimeverdict.gyld.py. No Phase 5 acceptance or Phase 6 start.'


@model
class SourceBindingsVerdict(Component):
    ledger = use(Ledger)
    checks = use(Checks)
    remaining = use(Remaining)
