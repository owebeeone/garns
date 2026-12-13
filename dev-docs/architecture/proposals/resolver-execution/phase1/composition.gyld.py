"""Third review input. The December mandate and baseline in CandidateOne remain in force."""
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from candidates import CandidateOne
from round2 import SecondReviews
from regressions import ThirdControls, AdversarialGrowth

class CandidateThree(Source):
    """Local resolver-redesign review target, immediately after ThirdControls.witnesses."""
    composition = 'ca09756fd7601da877e12e23b1527cf6b0d348f7 7c91afb8f342254e4fa75a7c35c7dea131913bdd'
    history = 'Follow CandidateOne, CandidateTwo and ThirdControls in order. Working locally from about 22:25 AEDT on December 12. Four-term validation committed at 22:55, extra laws and replay checks at 23:02, third candidate at 23:05. No serial comparison.'
    authority = 'Same scope and authority as CandidateOne. Integration reviewed the worker sources and preserved the newer Boolean rule and 18 laws. Worker clones remain independent and can contain stale checks. Use this pair for testing.'
    delta = '1004 Rust additions and 984 removals in the final change. Replace two indexes with a shared substitution chain. The added tests exercise alias composition, unchanged callers, mixed causes, zip and a wide inherited dependency.'
    steps = 'Current Rust lines including tests. Step 1.2a has 1673 against 450, 1.2b has 989 against 350, 1.2c has 884 against 150, 1.3 has 984 against 350. Steps 1.1, 1.4 and 1.5 use non-Rust evidence with no line figure.'
    crates = 'Kernel 3546 of 7000, engine 984 of 12000, cases 1439 of 800 and conformance 3124 of 2000. Decl absent as planned. Step estimates were exceeded, particularly by adversarial tests. No crate exceeded double its target.'
    changes = 'Across the whole phase, 34 member files. The only workspace Cargo changes add the two local crates and their link. No dependency versions, production sources, frozen cases, authoritative expectations or discrepancy entries changed.'

class SharedProjection(Policy):
    """An implementation choice in the standalone model, subject to the Phase 1 review."""
    rule = 'Each alias records the substitutions it actually reads and its added conditions. Maintain summaries for all ordinary causes, rejectable ordinary causes and zip shapes. Validate exact paths immediately. A true identity can return the original group.'
    order = 'On first use, compose the substitutions backwards. Apply all substitutions at one site simultaneously. Reconstruct the authored order. Keep the first exact occurrence at the last conjunction. Earlier exact duplicates still agree there. Apply trailing projections without any further deduplication.'
    zip = 'Ordinary dependencies and shape dependencies have separate maps. Project zip through shapes only at each site. Keep lengths, positions and repeats. Preserve the distinction between a zip with empty causes and a barrier.'
    cost = 'Charge deferred work on first use through the shared set store. Invalidate only the trie prefixes touched by changed mappings. The same input can contribute different caller-specific answers. A version is local to a single composition.'
    limits = 'Handles belong to one database. The model relies on supplied producer paths, bindings and owners. Materialising or classifying every growing prefix can require quadratic total output or work. Measure the actual call pattern and lifetime of shared storage before adopting it in a runtime.'
    cites = Cites[Design, Quality, CandidateOne, CandidateThree, SecondReviews, ThirdControls, AdversarialGrowth]

class ThirdChecks(Source):
    """Local checks on the exact candidate sources, same environment as the first review."""
    runner = '18 laws, 34 chain tests, 25 growth tests and nine catalogue tests. All 86 passed in debug and release. Scoped formatting and Clippy with warnings denied passed. The external syntax check parsed 17 Rust files, including disabled branches. Ten structural tests and both freeze tests passed.'
    evidence = 'All five evidence scripts passed. Add pending.py and r7.py as in ThirdControls to the first review commands. All 104 rules and 15 unsupported sites checked. Full 42-test cases and conformance replay passed twice with required inputs. The second ran before the last model changes. All compared inputs were unchanged.'
    work = 'From native, run cargo test --offline --locked -p garns_kernel --test growth -- --nocapture --test-threads=1 and repeat with --release. Serial output keeps counter rows separate. All 125 pairs matched across builds. All 24 positive examples met every bound. Peak 9984 over 2432, about 4.105 times on identity per input classification.'
    control = 'The intentionally quadratic scan preserved the answer and exceeded the bound. Projection misses grew from 62504 to 897162, about 14.35 times. Four identity or unaffected cases had zero projection misses. The same denominator floor applied.'
    visits = 'At 64 and 256, node visits for R7 were 85903 and 342991. The empty site fell to 863 and 3167, distinct parameters to 113654 and 456056, mixed zip to 138131 and 552851, all zip to 113825 and 453095.'
    wide = 'An intermediate solution still cleared every cached subtree per step. With one shared inherited set the visits grew from 698462 to 9873202. With prefix invalidation the committed test reports 95087 to 380399.'
    tradeoff = 'Some earlier cases do more absolute work. The growing ordinary group at 1024 went from 522752 to 1091648 visits. The measured growth is within bounds. This comparison does not establish faster execution or a universal cost bound.'
    supplements = 'Temporary probes compared 20480 seeded operations with a0db83c. A separate flat reference checked 32000 operations with intermediate reads delayed, spanning 544364 conditions. No differences. A chain of 65536 mandatory failures was classified and dropped on a 128 KiB thread stack. These observations supplement the committed regressions.'
