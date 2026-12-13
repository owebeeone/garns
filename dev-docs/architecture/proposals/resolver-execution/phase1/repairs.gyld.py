"""Second review input and measurements. The original gate remains attached to its candidate."""
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from candidates import CandidateOne
from round1 import FirstReviews, NestedFailure, PendingEvidence

class CandidateTwo(Source):
    """Two local follow-up commits on resolver-redesign, in order after CandidateOne.coverage."""
    pending = 'a2f440f75ca78e08a134934a852976dec1d633af a0db83c5af3f0b2447026344b6126041a0e71dbd'
    groups = 'c9df5af8631cd10c5341de561ffc2be97a88058d 7dc330b87b6b6100d27b544499f88e48a27de07a'
    authority = 'Same approved scope and proposal, December rulings and PhaseOneMandate as CandidateOne. Local worker changes reviewed and integrated by the lead. No edits to the comparison corpus, historical ledger, production engine or dependencies.'
    size = 'Including tests, 1.2a now has 1947 Rust lines against 450, 1.2b 989 against 350, 1.2c 492 against 150 and 1.3 984 against 350. The two fixes added 92 and 1312 Rust lines respectively before removals.'
    totals = 'Kernel 3428 of 7000. Engine 984 of 12000. Cases 1439 of 800. Conformance 3124 of 2000. Decl absent. No crate exceeded double its target. Physical Rust counts exclude Python and tabular evidence.'
    reason = 'The initial flat failure representation failed a linear-input workload. Sharing needs persistent indices, ordered reconstruction and explicit sparse projection. The added tests cover these cases. Reconcile storage before reusing this design in a runtime.'
    timing = 'First review candidate 22:37 AEDT. Pending validation and evidence repair 22:44. Second candidate 22:51. No cross-agent speedup claim.'

class ModelRepairs(Policy):
    """Local model corrections without changing the causal rule or growth criterion."""
    boolean = 'R15 still determines the Boolean value. Validate siblings of an unknown value under D-17. A fixed failure surfaces immediately. PendingValidation carries caller-dependent reasons until the owning check. All soft leaves a pending answer. A hard condition wins. Known short circuits remain lazy.'
    lookup = 'The rule index now qualifies T-L020 by boundary and fixed lengths. It links rows/argument_probes. R15 names the D-17 validation duty. Removed duplicate DR-8 output from the selector.'
    representation = 'Group equal condition kinds by dependency, retain authored positions, and drop exact duplicates only on conjunction. Project affected groups simultaneously. Reuse unaffected branches and existing input summaries. Validate exact equality on zip key collisions.'
    visibility = 'Meter the first ordered materialisation used in growth checks. Keep symbolic observers for inspection. Cache whether any condition is a limit so the catalogue can check lifetime without rendering a growing prefix.'
    caveat = 'The engine must still supply correct paths, binding uses, ownership, boundaries, diagnostic origins and query labels. Repeatedly rendering every intermediate list would itself demand quadratic output. Use the shared representation for semantic operations.'
    cites = Cites[FirstReviews, PendingEvidence, NestedFailure, CandidateOne, CandidateTwo, Design, Quality]

class RegressionChecks(Source):
    """CandidateTwo.groups. The same workload thresholds applied before and after repair."""
    suite = '15 laws, 34 chain tests, 14 growth tests and nine catalogue tests passed in both debug and release. All 70 counter pairs matched across builds. All 16 Rust files parsed including inactive text. Strict scoped Clippy, formatting and 10 structure tests passed.'
    booleans = 'From native run python3 -B conformance/phase1/pending.py --oracle <replay>. Twelve synthetic scripts verified pending flags, error kinds or the Text fallback cold and warm. Model laws check all three operators, short circuiting, both projections of the same cause and a mixed hard sibling.'
    growth = 'Thirteen positive rows satisfied the 4.5 times bound on every field with correct answers. The maximum ratio was 565241 divided by 137575, about 4.109, for coalescing pairs. The scan control returned correct answers but projection misses grew 62504 to 897162, about 14.354 times.'
    nested = 'The original shared witness now gives 113129 to 457028 visits for 256 to 1024. The growing ambient witness gives 517559 to 2089676 for 1024 to 4096. The committed examples also include ordered materialisation.'
    additional = 'An intermediate index still needed 26116 to 131043 unions for two ambient roots in opposite halves at sizes 64 and 256. Reusing a previously computed union on insertion reduced that to 12190 and 49446. Removal invalidates the summary.'
    external = 'Lead scratch tests compared ordered conditions, equality and four ownership sets after 20480 seeded operations against a0db83c. No differences. An independent small-set reference passed 18640 conditions and 17280 classifications. Temporary supplements only. The committed regressions are the reproducible checks.'
