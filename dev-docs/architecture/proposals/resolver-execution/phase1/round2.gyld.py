"""Independent re-review of CandidateTwo.groups on December 12."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from candidates import CandidateOne
from round1 import FirstReviews, NestedFailure, PendingEvidence
from repairs import CandidateTwo, ModelRepairs, RegressionChecks
from baseline_runs import NativeChecks, Conformance, Repetition

class SecondReviews(Source):
    """Both reviewers returned NO-GO on 7dc330b. Keep those findings scoped to this pair."""
    closed = 'The original alias chain and pending error now reproduce correctly. The T-L020 qualification and duplicate DR-8 output are fixed. Both reviewers passed 72 Rust tests, the four script checks and the source verification.'
    semantic = 'R7 reads the index Value and the list Shape. Forward one index, introducing a different ambient list per layer. Every cause then changes on every projection. Work at 64 to 256 layers grew from 724473 to 10987450 node visits. The frozen resolver exercised this source shape at depths 1, 3 and 5.'
    safety = 'The same growth occurs for one forwarded Member with distinct ambient elements. Even a group of n faults unaffected by n unrelated sites received n different identities. A final conjunction visited 94166 to 1728270 nodes at 64 to 256. Also found a pending-first R15 validation omission.'
    impact = 'The measured inputs grow linearly. Reconstructing an output of size n once cannot justify the extra scans. No mandated derivation or owner decision changes. Keep the gate closed while the representation and validation loop are corrected.'
    reproduction = 'Review scratch variants.rs SHA-256 542b289023b34dddd6c78f8d7b69a6fe2ff514c843f46dd837fd7861e5b16cfd and pending.rs SHA-256 1b1e6469fe9c5bafaf04c21edb79332c512ee1b3afaf4f455590f0e08942b328.'

class FourOperands(Policy):
    """A nonfixed failure starts mandatory validation even after a pending value."""
    example = 'Consider flag and probe and false and invalid. The flag is pending. The probe has an owned failure and the last operand has a fixed missing member. Reversing the first two operands must not make the last fault disappear. Check or with true too.'
    rule = 'Section 2.5 R15, mandatory operands at lines 321–329, and the causal contract line 7. Preserve the first unresolved value separately from validating all remaining mandatory siblings. A deciding value before any failure can still short circuit.'
    evidence = 'At 7dc330b, pending before the failed probe lost the later hard condition. First fix in b7b20b6 / 7e76477. Both orders retain the two conditions in the model, and the owner set selects the first unsatisfied one.'
    follow_up = 'conformance/phase1/pending.py records the historical pending result for the four-term conjunction and the Text fallback on rebinding. The old resolver disagrees with the mandatory validation rule. Keep the observation distinct from the expected answer. Add authoritative evidence and review the difference at engine comparison. No new entry is closed here.'
    cites = Cites[Design, Quality, SecondReviews, CandidateTwo]

@model
class SecondGate(Component):
    design = use(Design)
    quality = use(Quality)
    original = use(CandidateOne)
    prior = use(FirstReviews)
    nested = use(NestedFailure)
    pending = use(PendingEvidence)
    candidate = use(CandidateTwo)
    repairs = use(ModelRepairs)
    checks = use(RegressionChecks)
    resolver = use(NativeChecks)
    replay = use(Conformance)
    repeats = use(Repetition)
    verdict = use(SecondReviews)
    boolean = use(FourOperands)
