"""Separate findings. These do not expand the Phase 1 mandate."""
from execution_concepts import Policy, Cites
from execution_baseline import Design, PhaseZero, Quality, CapturedState
from mandate import Direction

class ComparingEvidence(Policy):
    """Confirmed policy mismatch in the Phase 0 comparison tools."""
    observation = 'At af2e6a4 native/conformance/src/ledger.rs lines 57 and 197–198 allow related_order and omit wrapper equivalence. native/cases/src/compare.rs lines 28–40 preserve ordered positions and raw terms.'
    effect = 'A reviewer could excuse reordered notes while lacking a category for a transparent wrapper. None of OW-01 through OW-19 uses either exception. This does not block the standalone model.'
    response = 'Apply the December rulings now. Align ledger validation and tests before using these exceptions for future differential closure. Keep raw observations. Preserve the oracle and cases freeze.'
    gap = 'Of 356 stated errors, 198 constrain only a code, 100 add a line and 58 also give a column. Only eight captured results have notes, each with two distinct locations. Add multiplicity, reordering and public emission controls at 4.19 and 5.4.'
    cites = Cites[PhaseZero, Quality, Direction]

class FaultTransport(Policy):
    """The choice of diagnostic can be lost after a barrier."""
    observation = 'OW-19 projects an owned constant runtime failure followed by a fixed member failure. Classification selects the second. Closing both conditions and classifying again would select the first.'
    effect = 'This is a transport risk for the future evaluator. The standalone model exposes both operations separately. No evaluator is being delivered here.'
    response = 'Retain the owning classification for rendering. Transport a closed cause outside an inner barrier. Check simultaneous causes at the adapter and diagnostic gates, including mandatory operands in both orders.'
    cites = Cites[PhaseZero, Design]

class UnsupportedRoutes(Policy):
    """The old resolver cannot supply all expected answers for the pack cases."""
    observation = 'The DR-9 inventory and its probes locate three conflicts in templates/retained_selection. source_task.rs:693 and source_uses.rs:793 report E_SCHEDULER_UNSUPPORTED for a written runtime pack element, directly and under supports. source_uses/scalar.rs:303 also declines union, optional and Boolean forms.'
    effect = 'Copying these outcomes would discard LanguageH3 and T-L078, T-L083, T-L114 and T-L115 obligations. The ledger records observations, not new approved differences.'
    response = 'Preserve hard E_PACK_ELEMENT_RUNTIME with no execution for the written call. Add authoritative positive and negative formation cases before judging the affected replacement paths. Keep unrelated suffixes distinct. No current model blocker.'
    cites = Cites[CapturedState, Design, PhaseZero]

class RegistrationLifetime(Policy):
    """Exploratory observation under an in-session limit change."""
    observation = 'With a six-alias header in a specialization at af2e6a4, an unrelated Integer lookup hit E_ALIAS_LIMIT at depth 6. A repeat after raising store.max_depth to 64 kept that failure. A fresh session at 64 succeeded. source_registration.rs lines 158–174 retain registration_failure.'
    effect = 'This suggests a stale failure if registration survives a changed limit. No public contract for mutating a live session is inferred. It does not block the catalogue.'
    response = 'When implementing runtime and registration, test retry after a run-scoped failure. Check that neither the failure nor a partial registration is reused. Keep ordinary registration and repeated diagnostics as controls.'
    cites = Cites[PhaseZero, Design]

class MeasuringWork(Policy):
    """Carry the metric and workload limitations to the runtime decision."""
    observation = 'The 102 generators omit six historical tests. Three concern declarations, two scheduler reporting and one the graph. A scratch Core::counters probe on af2e6a4 could observe seven declaration counters across 14 synthetic size pairs, including the missing larger F2 pairs. All observed growth met 4.5 times.'
    example = 'The earlier-default lookup delta grew from 263 to 1031. Nested specialization nodes grew from 2339 to 9251. These are exploratory measurements of the old engine on the Mac. They grant no exemption from R1 or R2.'
    effect = 'Absent counters can leave no excess to report. Sharing one site across many consumers differs from constructing a full binding map for each. The latter can supply quadratic input before projection begins.'
    response = 'Recommend exposing request-driven declaration counters at 3.1. Require metric presence in that comparison. Count binding creation and sharing on real fanout. Revisit pack storage and power metrics alongside node visits at the slice. These remain future decisions.'
    cites = Cites[Design, PhaseZero, Quality]

class RemainingCoverage(Policy):
    """Limits inherited from earlier evidence."""
    status = 'No additional phase authorised. None of these gaps blocks the bounded model. Preserve the explicit follow-up assignments in coverage/gaps.tsv.'
    sources = 'The 20 DR-11 historical differences split 12, 4 and 4. Neutral examples and the retained fixture cannot reproduce the original Python comparison. The DR-10 T-S19 required-member branch still lacks a direct witness.'
    checks = 'Keep the existing lint blind spots for match, contains and PartialEq::eq visible until the next lint change or before Phase 3. Include the cases manifest when next touching the tripwire. No broader conditional compilation migration was attempted.'
    effect = 'Public diagnostic, Python, graph and application parity remain unproven. The ten Context sessions still need real environment reconstruction to test arbitrary order.'
    response = 'Retain the facade and the separately scoped obligations. Reproduce the missing comparisons before asserting parity. Recheck the graph halves and public results at 5.4.'
    cites = Cites[Quality, CapturedState, PhaseZero]
