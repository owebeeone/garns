"""Focused review of inheritedsource.gyld.py following SourceBindings State 4 P2-1."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'Accepted at GARNS 748c71cb71901280117cc7583a40419289445270 and GWZ 7a149c8890db8e94664752294669308ada5caecc after InheritedSource-ReviewCode-2.md and InheritedSource-ReviewState-2.md both reported GO. Focused inherited existential first components only. Two review rounds, one local remediation, one new P2 closed, no known escapes.'
    ledger = 'Baseline 02f9094 and 5363a73. InheritedSource-ReviewState.md GO and InheritedSource-ReviewCode.md NO-GO at c9ada37 and 464dba0. Original inherited terminal alias defect closed on both axes. One further Code P2-1 when two inherited creations share the first spelling. InheritedSource-RemPlan.md led to independent first-component identity checks using existing expression links. No new graph vocabulary, source rewriting or relaxed validation.'
    behavior = 'The original x.L and a.x.L retain a.x.L and select m.Links or m.Others in opposite orders. The unused sibling leaves reference coverage incomplete and analysis exit 1 despite semantic success. Adding a second read for it gives exit 0. The paired creation case retains the selected x for x.L and t.x.L. Require rejection of independent component, resource and terminal alias swaps.'
    evidence = 'Locked offline release engine and resolver 600 passes plus one filtered inner rerun, including 13 source binding and 19 runtime parity tests. Python 3.13 unit 1235 and installed 255 passed, installed subset blocking Python semantic modules and Lark. All 47 isolated live states matched reimport. State reviewer verified all 24 independent redirects failed across eight inherited cases. Native diff clean. Prior verbatim Markdown hard breaks preserved.'


class Followup(Component):
    inventory = 'InheritedSource-ReviewState.md. Creating module A as a in a world and sharing that local instance in the same world can publish an invalid declaration inventory even without queries. Reproduced on the prior combined runtime wheel and this workstream. Compare producer inventory membership and importer uniqueness checks separately.'
    precedence = 'InheritedSource-ReviewCode.md. A file-level alias b as x colliding with inherited x can still fail intact import. Also reproduced on the prior combined runtime wheel. Determine the lexical alias precedence and validation rule separately. Neither this nor the local inventory example exercises selection through a missing lexical declaration in the corrected branch.'
    exit = 'Independent follow-ups remain relevant to overall parity. Both focused candidates match all thirteen prior application check and analysis scans including diagnostic rows, pending counts and exits. Still 838 check and 584 analysis diagnostics, 2289 pending and 26 application assertion failures. No Phase 5 acceptance, Phase 6 or other implementation authority.'


@model
class InheritedSourceVerdict(Component):
    verdict = use(Verdict)
    followup = use(Followup)
