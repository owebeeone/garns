"""Focused outcome for admissions.gyld.py, updating rulesverdict.gyld.py ProductFinding."""
from gyld import Component, model, use


class Verdict(Component):
    accepted = 'Accepted at GARNS a793438f95133c4eb78cec207d9032fce118b6e9 and GWZ 13bdbfb82b9d417b94fe6a1251638f6ab55e4130 after Admissions-ReviewCode.md and Admissions-ReviewState.md reported GO. One peer-blind round, no blocking or P3 findings and no known escapes within these 31 corrections. No wider D-23 or Switch acceptance. No Retirement.'
    changes = 'Before review, probes exposed hard-failure reselection from an unchanged causal row in nine cases, and library reversal of preordered notes. Corrected both. Updated the two live Rust assertions that explicitly required bracket positions for Missing and Box to use the named argument. Historical captures and reviewed tables unchanged. Case 935 now gives two errors at 7.79 and 7.119 in either order with distinct actual declarations, receiving formal and forwarding chain. The separate 934 B E_FAMILY_SIGNATURE remains intact.'
    checks = 'Compared changed Rust sources against the isolated build tree used for predicateverdict. Locked offline release cargo test -p garns_engine -p garns_resolver --tests --no-fail-fast passed 568 tests across 72 targets excluding one nested rerun. CPython 3.13 macOS release wheel SHA256 a23dabfafad55a8f0bf3aec99038a3c6a56e5576891697f78d723765729d9281 installed offline into an isolated environment. 1156 unit and 177 overlapping installed tests passed. The installed set blocks legacy paths as in predicateverdict. Both focused check_admissions tests passed, covering 44 alias projections, combined failing roots, ordered notes, two-hop equal arguments, library, live and JSON graphs.'
    replay = 'admissions.py with release resolver_slice passed 866 scripts under original order classes. Raw full stdout SHA256 4f9c35da959f93b82d4c08d317ccd9f3b2d26f73a5e8a8c9ad993a95e97ab8c0. Of 1152 unmodified scripts 69 differ, exactly the prior 30 plus 31 corrected scripts and eight already reviewed scalar scripts with added notes. Keep 835 reviewed and 31 separately exercised. Diagnostic corrections do not independently establish every sibling result. The other 93 assessment scripts retain their dispositions.'


class FollowUp(Component):
    aliases = 'Separate Code probe reproduced by the lane owner. Substitute V.Flag for true in 914 with module V {public alias Flag=true}. Direct and forwarded errors correctly identify V.Flag but omit the Flag declaration. A scalar value can erase qualified alias identity. Preserve its authored declaration at formation and project through the existing trace before claiming general D-23 coverage. No qualified scalar alias in the required 44 projections depends on this.'
    publication = 'State review isolated Test.Good in 607, 608 and 609 and Test.Surface in 646. E_GRAPH_UNSUPPORTED prevents publishing these successful scheduler terms alongside failing siblings. See resolved_graph/build.rs around 716. Inventory the pending and surface result forms and preserve them through publication and import in the graph parity work. Failing roots remain independently testable. Neither follow-up blocks the named diagnostic corrections. Both matter for broader Switch verification.'


@model
class RelationshipAdmissionsVerdict(Component):
    verdict = use(Verdict)
    follow_up = use(FollowUp)
