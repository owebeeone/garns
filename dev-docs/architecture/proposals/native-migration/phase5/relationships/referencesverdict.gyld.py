"""Decision for references.gyld.py under the Switch report checkpoint."""
from gyld import Component, model, use


class Outcome(Component):
    status = 'Accepted at GARNS c2f91705d89ff1502282384ae0cf3a3bd07e92e9 and GWZ fab8e7aaf37246854e6d1b621b4d2dfee4b1d835 after References-ReviewCode-2.md and References-ReviewState-2.md reported GO. Acceptance covers metadata and grouping of the native relation and callable access edges described in references.gyld.py. No open findings in that review. No blanket report equivalence, phase acceptance or Retirement.'
    review = 'Initial GARNS 6f955dc21f60b71a1616d214932821a2f5912101 and GWZ 1c2dbbbc8e04694c3ca2e5626cf2c82195c89b97 received two peer-blind NO-GO reports. Both identified source location defects, with distinct local causes. Code P2-1 selected the final field instead of its relation prefix. State P2-1 reported the last change handler first. A separate differential exposed missing direct identity argument provenance for removal. All four assertions failed on the first wheel. One merged correction under References-RemPlan.md. Each reviewer verified closure against the replacement installation.'
    evidence = '2026-12-22 macOS arm64 CPython 3.13. Locked offline maturin release build as in admissionsverdict, wheel SHA256 c0d67593b2765aca1c3246a271c7bd9bfd25566bbb6666bd76f9b56a5f660ff3. Compared changed Rust and test files against the build copy. tools/run_tests.py unit passed 1164 tests with read access to Git for the pinned grammar control. 185 overlapping installed tests passed under the blocked legacy paths in admissionsverdict, including test_reference_report, test_graph_publication and the 22 Switch graph goldens. The selected -S subprocess needs the installed extension directory on PYTHONPATH. Earlier isolated harness runs lacked that path or the Git grammar control. Neither required product or infrastructure changes.'
    rust = 'Final locked offline release cargo test -p garns_resolver --tests --no-fail-fast from native passed 446 tests in 53 targets excluding the nested resource-limit rerun. The lane owner checked the final log separately after review.'
    comparison = 'Compare analyze --json with 554569bd using the same absolute synthetic path. For each current edge compare the corresponding historical origin and target fields and bindings, signature and location. Atomic writes match both accesses after grouping. Qualified read, duplicate writes, list[Text] binding, direct removal and the context method with a role owner match the emitted edge fields. Additional native path and diagnostic metadata remain. Repeated analysis also preserved reference digests and returned identical reports on atomic-writes, derived-scalar and foreign-key under tests/backend_fixtures.'


class FollowUp(Component):
    gap = 'The old qualified read of d.Rows includes the receiver d. The direct remove through identity[Rows] includes the parameter and identity type. The worker.accept probe has six edges including intermediate selections, of which native emits the executable method edge. Counts for these probes were respectively 2 versus 1, 3 versus 1 and 6 versus 1. Consumers that enumerate every dependency can miss information. Restore those intermediate references separately while keeping executable access coverage distinct. This blocks claiming full report compatibility.'
    next = 'Verify the additional report sections in switch.gyld.py and the provenance boundaries in references.gyld.py against rule-backed expectations before equal-output timings. The coverage and edge correction does not close those gaps. Preserve prior dispositions on typed resources, aliases, selected generics and graph publication.'


@model
class RelationshipReferencesVerdict(Component):
    outcome = use(Outcome)
    follow_up = use(FollowUp)
