"""GARNS resolver Phase 1. The linked reviews preserve the evidence for each earlier revision."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from candidates import CandidateOne
from baseline_runs import NativeChecks, Conformance, Repetition
from round5 import CandidateFive, FifthReviews

class FinalCandidate(Source):
    """Review target on resolver-redesign. The GWZ revision comes first."""
    pair = '86f3d2a6e457653f24316ca1788df862bd9492bd 7d5ab1086967a80d0225b195cb1ec4b6a832f158'
    authority = 'Owner instruction in phase1/mandate.gyld.py, with its identity in CandidateOne. Phase 1 only. Main workspace holds the authoritative Gyld subjects. Use the integrated resolver-redesign checkout for tests. The six local work lanes retain partial changes and older tests.'
    history = 'Local work began about 22:25 AEDT on December 12. The lead integrated seven steps and eight review corrections, ending at 23:20. No serial baseline or speedup claim. No push, merge, tag or Phase 2 work.'
    delta = 'The last step adds 193 and removes 30 Rust lines. Memoise each pair of caller partitions within the current conjunction. The same pairing can occur in distinct input subtrees and zip slots. Keys use local numeric identities. Three regression tests exercise both cases.'
    boundary = '38 member files changed since af2e6a4. Only kernel, engine, conformance/phase1 and the two local Cargo files changed in native. GWZ maintained the workspace state. All production sources, historical case inputs, oracle and discrepancy ledger remain unchanged.'
    steps = 'Current physical Rust lines including tests. Step 1.2a has 1995 against 450, 1.2b has 989 against 350, 1.2c has 1344 against 150 and 1.3 has 984 against 350. The other steps use non-Rust evidence with no estimate. The large overruns reflect storage, typed inventory, explicit derivations and adversarial cost cases.'
    crates = 'Kernel 4328 of 7000. Engine 984 of 12000. Cases 1439 of 800. Conformance 3124 of 2000. Decl absent as planned. No crate breached twice its target.'

class GateEvidence(Source):
    """Commands in measurements.gyld.py, regressions.gyld.py and composition.gyld.py."""
    tests = '102 passed in each of debug and release. 19 laws, 34 chain derivations including every §2.7 row and zip mask, 40 growth tests and nine catalogue tests. Scoped formatting and strict Clippy passed, as did ten structure and two freeze tests.'
    scope = 'The external syntax check parsed 21 Rust files including inactive branches. It rejected three synthetic conditional attribute and macro counterexamples. No broader migration or new dependency.'
    cost = 'All 200 counter pairs matched between builds. All five counters met the bound in 39 positive workloads. The largest ratio was 9984 over 2432, about 4.105 times. The intentionally quadratic scan kept the right answer and exceeded the bound with 62504 to 897162 projection misses.'
    pairs = 'At 64 and 256 calls, the two symbol layouts gave 183641 to 725947 and 214245 to 836247 node visits. The two alternating zip inputs gave 117175 to 455863. The original split and zip probes also stayed within bounds through 1024 calls.'
    impact = 'For R7 at 256 layers an ordered read now costs 343759 visits instead of 10988477. Rechecking one inherited fault at 256 boundaries costs 198499 instead of 9108451. Some simpler cases cost more in absolute work. These are model counters. No end-to-end improvement is inferred.'
    evidence = 'All five evidence scripts passed. 13 decision entries, 17 typed query families, 37 original variants, 18 nested forms, 104 rules, 15 unsupported sites with 12 reached, all 42 source files assigned. The 31 gap rows include 15 rules without direct scripts.'
    replay = 'Two earlier 42-test harness runs on unchanged inputs reproduced 986 captures and 204 generated cases. The three 1273-file capture sets have the digest in Repetition. Of 166 authoritative scripts 165 have independent expectations. The 19 historical disagreements remain explained failures. Preserve the distinct four-operand Boolean observation outside that ledger.'
    supplements = 'External checks agreed on 20480 seeded comparisons, 32000 operations with intermediate reads delayed, 18640 conditions in a separate reference, 12636 projected views across 1000 groups and 512 partition comparisons covering 72433 ordered rows. Classifying and dropping 65536 mandatory conditions succeeded on a 128 KiB stack.'

class IndependentReview(Source):
    """December 12, 2026. Two independent read-only reviews of FinalCandidate.pair."""
    semantic = 'GO. All prior blockers closed. Split-tree probe 213561, 833643 and 3268125 visits at 64, 256 and 1024. All 6500 reference comparisons and 2585 projected sibling views passed. First occurrence, separate shape handling and the original decision scope were preserved.'
    safety = 'GO. All prior blockers closed. Alternating zip probe 117175, 455863 and 1810615 visits at the same sizes. All 16000 independent operations and 512 comparisons covering 72433 rows passed. The pair cache is symmetric and local to its ordinary or shape index.'
    common = 'Both reviewers verified the exact pair, owner mandate, authorised scope, earlier blockers, 102 tests and five evidence scripts. Neither identified another material Phase 1 issue. Previous NO-GO reviews remain bound to their own revisions.'

class Disposition(Policy):
    """Phase 1 accepted by the integration lead for the standalone model. Await the owner before Phase 2."""
    ledger = 'Phase 1 | 86f3d2a6 / 7d5ab108 | GO | 19 laws, 34 derivations, 39 positive growth cases, quadratic control rejected, nine catalogue checks | semantic GO, safety GO'
    decision = 'Retain the input path and six facets. No derivation failed. Classify once for each owning boundary, preserving the chosen fault independently of the causes passed to the next caller. Keep the frozen resolver available for comparison.'
    limitation = 'The model receives producer paths, uses and ownership as inputs. It has not derived them from real programs. Production variadic support is unchanged. Work bounds apply to measured families. Shared-host clock variability and the growth of some absolute work counts remain visible.'
    follow_up = 'Carry the separate findings in followups.gyld.py and the four-operand case in round2.gyld.py. Preserve the 19 known failures. Require authoritative controls for the three conflicting unsupported routes. Do not close new differences on the strength of an oracle answer.'
    next = 'The owner decides whether to authorise Phase 2. If authorised, start with one writer for the declaration and kernel extraction in steps 2.1 and 2.2. Reconcile the model store with the production set and pack stores before splitting the runtime work. Keep the engine comparison and repair alternative for the later slice decision.'
    cites = Cites[Design, Quality, CandidateOne, CandidateFive, FifthReviews, FinalCandidate, GateEvidence, IndependentReview, Conformance, Repetition]

@model
class PhaseOneOutcome(Component):
    scope = use(CandidateOne)
    design = use(Design)
    quality = use(Quality)
    native = use(NativeChecks)
    baseline = use(Conformance)
    repeat = use(Repetition)
    prior = use(CandidateFive)
    previous = use(FifthReviews)
    candidate = use(FinalCandidate)
    tests = use(GateEvidence)
    review = use(IndependentReview)
    result = use(Disposition)
