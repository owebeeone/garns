"""Counterexamples and controls between the second and third reviews."""
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from repairs import CandidateTwo
from round2 import SecondReviews

class ThirdControls(Source):
    """Local GWZ and GARNS pairs immediately after CandidateTwo.groups."""
    pending = 'b7b20b65761aca2b90c94cae456e376c7ba2f12e 7e76477525b2b29ac28348fab16bbbb03f21da18'
    witnesses = '6b2415f4bf144add9d75521217ba6e03bb4e3651 ba8939318060cbd88d17516e6cb31facf6012dce'
    change = 'The first commit adds 33 Rust lines before removals. Keep validation active after a dependent failure. The second adds 66 Rust lines of laws. All 18 laws passed in both profiles before changing storage.'
    replay = 'From native run python3 -B conformance/phase1/pending.py --oracle <replay> and python3 -B conformance/phase1/r7.py --oracle <replay>. Use the frozen binary and environment of the first review. No case files or ledger entries changed.'
    boolean = '13 scripts ran cold and warm, including the four-operand disagreement in FourOperands. Compare the pending flag, error kind or fallback target. This is a historical observation only.'
    index = '21 scripts ran cold and warm. At depths 1, 3 and 5 forward an index through aliases, also testing addition of a shared or distinct parameter. At zero the specialization gives Integer. An index or added value of two makes an access invalid and gives the Text fallback.'
    scope = 'These scripts exercise the source shape on the old engine at small depths. The cost tests construct causes directly at larger sizes. They do not time, implement or prove a replacement resolver.'

class AdversarialGrowth(Source):
    """Before repair. Both the worker and lead reproduced the same 120 counter pairs."""
    origin = 'Use the expanded kernel/tests/growth.rs and growth/zip.rs on the preceding standalone kernel. Worker used 7dc330b and lead used ba89393. Of 24 tests the original 14 passed and ten new tests failed on work only. All ten preserved the expected answers.'
    workload = 'All ten quadruple the input from 64 to 256. One group has many callers. Another grows through aliases with a common changing input plus a different inherited input at each step. Observe one final ordered group and the classification.'
    reuse = 'Empty, unrelated and explicit identity sites reproduce the unchanged projection problem. Even an empty site cost 92245 to 1695806 visits. Identity of the shared member of a growing conjunction is a fourth case.'
    sharing = 'Vary the shared index with an inherited shape, or a shared member with a different inherited element. With the ordered read charged, the index case cost 724732 to 10988477 visits.'
    expansion = 'At each alias pass the index plus a parameter to the inner alias. The newly added sibling reads the outer index. Visits with a shared parameter grew from 736368 to 11120616. With distinct parameters they grew from 1005734 to 14931491.'
    zip = 'Start with mismatched lengths on a moving shape and one ambient shape. Append a plain shape condition at each layer, or a new mismatch on two shapes. Visits grew from 753588 to 11179058 and 772859 to 11455936 respectively.'

class ProjectionChecks(Policy):
    """A faster representation must preserve all seven operations."""
    timing = 'Track all five fields through the first ordered read and classification. Keep the 4.5 times test even on zero work. Check full answer sets at both sizes. Expanding every set into atoms for expected value assertions is a separate test observer.'
    composition = 'A Shape use can pass through a Value that later maps to Shape. An ordinary cause keeps that dependence. A zip must discard it at the first site. A closed mismatch is still a zip until a barrier makes it an ordinary fixed condition.'
    equality = 'Use a case with a prepend, a collapse, a conjunction and a second collapse. Preserve authored order and every condition created by the last projection. Only the next conjunction can remove those new exact duplicates.'
    cites = Cites[Design, Quality, CandidateTwo, SecondReviews, ThirdControls, AdversarialGrowth]
