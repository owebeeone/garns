"""Bounded review of combinedruntime.gyld.py. No phase acceptance."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'NO-GO at GARNS 0564225395e48116142cabad9c9156d77be9d6ef and GWZ be9c032e5a79df9e7363fffe9c23d3d2c147a2db. Last accepted focused baseline dbb499d and 2de99e5. Phase 5 remains open.'
    ledger = 'CombinedRuntime-ReviewCode.md and CombinedRuntime-ReviewState.md both NO-GO on ba2fdb3 and 211e52c. Seven distinct P2s, blind convergence on query shadowing. CombinedRuntime-RemPlan.md led to e57f8ee and 1e82546. Both -2 reviews NO-GO. Five closed. Object keys and qualified resource identity remained. CombinedRuntime-RemPlan-2.md led to 0564225 and be9c032. Both -3 reviews NO-GO. Object keys closed. Two unresolved P2 cases under source identity. No acceptance waiver or post-acceptance escapes.'
    verification = 'Compared all thirteen changed native files against the isolated copy. Locked release resolver 465 passes plus one filtered inner rerun including 19 focused runtime tests. Python 3.13 unit 1235 and installed 255 passed including graph fixtures with Python semantics and Lark blocked in installed checks. Both remediation rounds preserved all diagnostic rows, totals, pending counts and exits from the initial candidate. Independently replayed sibling provider swaps in both directions and rejected both.'


class Boundary(Component):
    open = 'Independently reproduced Code P2-6 and State P2-2 from CombinedRuntime-ReviewCode-3.md and CombinedRuntime-ReviewState-3.md. Both library and selected reports pass and live graphs serialize. Unmodified import rejects a file-level alias and a qualified shared provider as redirected existential sources. The former loses the alias binding before import. The latter omits shared members when matching qualified steps. No parser or SQL change indicated.'
    decision = 'Two combined remediation rounds exhausted. Code identified a publication contract gap requiring design review. State identified a local lookup omission. Recommend a focused design review of retaining actual checked source bindings through publication and validating those facts on import. Compare retaining existing alias and provider links with adding an explicit binding if needed. Preserve direct-member precedence, reject ambiguous detached paths and prove both unchanged reimports and redirected-edge rejection. No implementation authority from this proposal.'


class Results(Component):
    corpus = 'All 13 applications rerun. Totals fall from 2461 to 1422, including 838 check and 584 analyze. Removed 1057 and added 18 diagnostic rows by source-qualified multiset. The 150 clock defaults, 31 related updates and 250 simple member errors disappear. Remaining counts in the original groups include 16 derived expressions, one predicate, two unsupported query bodies and 29 invalid query expressions. No application passes both gates. All 26 acceptance assertions still fail.'
    changed = 'The 18 added rows are 6 diagnostics inside KubeRiva nested arguments, 9 on Plane relationship null comparisons and 3 on KoBoToolbox multistep navigation. Each replaces an earlier diagnostic on the same statement. Pending obligations grew from 2220 to 2289, including 66 more in Open Science Framework and 3 more in KoBoToolbox. These are outstanding checks. Do not count the reduction as equivalent completed work.'


class Next(Component):
    followup = 'Investigate external resource types and callback signatures before expanding dependent host calls. Open Science Framework has 277 unsupported constant diagnostics on lines containing external resource, 169 check and 108 analyze. This is a lexical grouping. Isolate optional identity comparisons, nested calls, navigation, authority and exact decimal checks with positive and negative controls. Checked graph publication of stored defaults, change handlers and signatures still fails explicitly. Follow-up findings block phase acceptance, not the bounded runtime pass.'


@model
class CombinedRuntimeVerdict(Component):
    verdict = use(Verdict)
    boundary = use(Boundary)
    results = use(Results)
    remaining = use(Next)
