"""Fourth review input. Read the authority, lineage and limits with the previous receipts."""
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design
from composition import CandidateThree
from round3 import ThirdReviews

class CandidateFour(Source):
    """One further local commit on resolver-redesign after CandidateThree.composition."""
    reuse = 'eb4ecee2adc043d010093a5e77dbf1642158424f 35e8fa7126baddb425cd37b0bcdf4bcaf25f6ad4'
    review = 'Same authority and environment as before. The lead repaired the integrated model and added an ordering law. The growth author supplied eight tests in isolation against the third candidate. The lead independently verified the changed projections, source witnesses and work.'
    delta = 'Committed at 23:11 AEDT. Seven kernel files, 507 Rust additions, 37 removals. Includes an index local to one conjunction, effective substitution identities and regression tests. Total 36 changed member files relative to the accepted Phase 0 pair.'
    steps = 'Current physical Rust lines including tests. Model and laws 1925 against 450, chains 989 against 350, growth 1102 against 150, catalogue 984 against 350. Other steps add no Rust. Retain the per-commit figures in the preceding receipts.'
    crates = 'Kernel 4016 of 7000. Engine 984 of 12000. Cases 1439 of 800. Conformance 3124 of 2000. Decl absent. No crate breached twice its target.'
    scope = 'The integration checkout is the review target. Six local worker lanes were preserved with uncommitted work, including earlier test and model versions. The algebra lane still has an obsolete pending expectation. Only the integrated tree contains all corrections.'

class Reuse(Policy):
    """Answer reuse is confined to a single model database."""
    repeat = 'When the same producer is used multiple times, identify projections by exact effective changes to ordinary and zip dependencies. A site can bind unused inputs. Equal aggregate support can still hide differently ordered conditions.'
    sparse = 'For distinct projections of the same producer in a conjunction, index changed atoms back to their source positions. Keep each changed row and emit each unchanged original at its earliest appearance. Perform exact deduplication in authored order.'
    boundary = 'Continue from the materialised rows if the preceding boundary already requested them. The next owner still makes its own decision. Reuse never caches the verdict across owners.'
    limits = 'The index is built for sibling views in one conjunction and a shared immediate producer. Repeatedly inspecting every row at every boundary, many simultaneous substitutions and the cost of genuinely distinct outputs require separate workload analysis. These checks cannot prove a general complexity bound.'
    cites = Cites[Design, CandidateThree, ThirdReviews, CandidateFour]

class ReuseChecks(Source):
    """Same commands as ThirdChecks. For clean metric rows use one test thread."""
    before = 'Added kernel/tests/growth/reuse.rs to a temporary copy of the preceding model. Seven of eight new tests failed the growth bound on 7c91afb8. The final-boundary-only control passed. Every answer check passed.'
    suite = '19 laws, 34 chain derivations, 33 growth tests and nine catalogue tests passed in debug and release. 19 Rust files passed the external syntax check, scoped formatting and strict Clippy. Structure lint covered 49 files. All ten structure and two freeze tests passed.'
    ratios = 'All 165 counter pairs matched across the two builds. Every field in all 32 positive cases passed, maximum 9984 over 2432, about 4.105 times. The quadratic control still gave the correct answer and exceeded the bound with 62504 to 897162 projection misses.'
    visits = 'The repeated boundary case went from 49827 to 198499 visits, compared with 48101 to 192101 at the final boundary alone. Shared index at one site went from 32667 to 128475. Equivalent sites took 59127 to 235575. Sparse last and rotating positions took 115000 to 455726 and 131613 to 524783 respectively.'
    regression = 'The new law compares a mixed conjunction with a flat first-occurrence reference, including an observed sibling, an unrelated condition, equivalent effective uses and swapped zip positions. The three external reference checks from earlier rounds reproduced their answers. Dropping a group of 65536 still completed on a 128 KiB stack.'
    relevance = 'These numbers measure standalone cause operations including a first ordered read. They say nothing about end-to-end speed. The historical timing pilot and fluctuating oracle clock checks remain separate.'
