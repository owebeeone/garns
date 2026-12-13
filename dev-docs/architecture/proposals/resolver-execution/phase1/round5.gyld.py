"""GARNS resolver Phase 1 review. See the December mandate, earlier verdicts and follow-ups."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from candidates import CandidateOne
from baseline_runs import NativeChecks, Conformance, Repetition
from reuse import CandidateFour
from round4 import FourthReviews, RestrictedMaps

class CandidateFive(Source):
    """The local review target on resolver-redesign. The GWZ revision comes first."""
    pair = '9e8a3a351aac2a7cd490e71c58072119361793a0 7734f0da6d7b63398ee435a98515579d741893b1'
    scope = 'The mandate in phase1/mandate.gyld.py and its identity in CandidateOne apply. Seven steps and local corrections. No push, merge, tag, account changes or Phase 2 work. The integrated tree is the delivery target. Preserve the six work lanes as intermediate states.'
    repair = 'For each condition, group sibling calls by the changes that condition reads. Emit the first occurrence for each distinct mapping. Shared explicit and inherited values now have the same cost treatment. Keep ordinary and shape maps separate and perform final exact equality checks in call order.'
    change = 'One more local commit after CandidateFour, 270 Rust lines added and 121 removed. Scope limited to the sibling projection code and four new tests. The model still accepts the chosen path and facet unit. No production sources or comparison inputs changed.'
    steps = 'Current Rust lines including tests. Step 1.2a has 1965 against 450, 1.2b has 989 against 350, 1.2c has 1211 against 150 and 1.3 has 984 against 350. Other steps have no Rust target. Most extra lines cover the cost controls, ownership cases and storage they exercise.'
    crates = 'Kernel 4165 of 7000, engine 984 of 12000, cases 1439 of 800, conformance 3124 of 2000. Decl absent. Step estimates exceeded. No crate exceeded twice its target.'

class FifthChecks(Source):
    """Commands and environment in measurements.gyld.py, regressions.gyld.py and composition.gyld.py."""
    tests = '99 tests passed in each of debug and release. 19 laws, 34 chain derivations including all §2.7 rows and zip masks, 37 growth tests and nine catalogue tests. Scope check parsed all 20 Rust files including inactive branches. Formatting, strict scoped Clippy, ten structure and two freeze tests passed.'
    growth = 'At quadruple size all 36 positive workloads met the bound for all five metrics. All 185 pairs matched between builds. The largest positive ratio was 9984 over 2432, about 4.105 times. The quadratic scan returned correct answers and exceeded the bound with 62504 to 897162 projection misses.'
    overlap = 'The four additional controls failed on 35e8fa71. From 64 to 256 calls, the explicit shared index now costs 146692 to 581872 visits. Alternating two shared indices costs 158642 to 628958. The corresponding member controls take 94051 to 371215 and 94817 to 373325. Verify 2n or 3n ordered results in growth/overlap.rs.'
    extra = 'External checks on the candidate agreed on 20480 seeded comparisons, 32000 operations with delayed observations, 18640 conditions in a separate reference and 12636 projected views in 1000 interleaved groups. The 65536-condition drop check passed. Supplementary observations only.'
    coverage = 'All five evidence scripts passed. 13 decision entries, 17 query families covering 37 original variants and 18 nested forms, 104 indexed rules, 15 unsupported sites with 12 reached, 42 capture files assigned. Preserve the 31 gap rows including 15 rules without a direct script.'
    baseline = 'The two earlier full 42-test harness runs used unchanged replay inputs. 986 captures and 204 generated cases reproduced. Of 166 authoritative scripts 165 have independent expectations. The 19 historical discrepancies remain explained failures. The separate pending Boolean discrepancy is an observation outside that ledger.'
    limits = 'No replacement evaluator ran. The model consumes producer paths, uses and owners supplied by tests. The ratios cover chosen inputs. They do not establish a universal bound or end-to-end speed. The old engine showed timing failures under load before passing a repeat.'

class FifthReviews(Source):
    """Independent checks against CandidateFive.pair. The previous overlap cases now pass."""
    semantics = 'The index example now takes 142938 to 566992 visits. A shared sum of two indices still exposes repeated refinement. With adjacent symbols 65535 and 65534 the visits were 178465, 705987 and 2808485. Using 65535 and 65536 instead gives 221159, 1012119 and 6341959 at 64, 256 and 1024.'
    safety = 'The same problem occurs when two pack shapes alternate together. Visits grew from 128942 to 650990 to 4951022. Varying just one passed. Each form has 3n final rows. Forty temporary replay controls exercised mismatched lengths, a missing member and successful formation cold and warm.'
    diagnosis = 'The cache reused a partition within a single input subtree, but several distinct subtrees or zip positions could request the same pair. Refining that pair anew per fault repeated the full caller scan.'
    verdict = 'NO-GO on §3.7 cost. Both reviewers reproduced all 99 tests, the five evidence checks and earlier repairs. Additional checks included 6500 comparisons, 2585 projected views and 512 partition comparisons over 72433 exact ordered rows. No semantic or ownership decision failed.'

@model
class FifthGate(Component):
    scope = use(CandidateOne)
    design = use(Design)
    quality = use(Quality)
    native = use(NativeChecks)
    baseline = use(Conformance)
    repeat = use(Repetition)
    prior = use(CandidateFour)
    previous = use(FourthReviews)
    criteria = use(RestrictedMaps)
    candidate = use(CandidateFive)
    tests = use(FifthChecks)
    review = use(FifthReviews)
