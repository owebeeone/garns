"""Limitations outside the Phase 2 implementation scope."""
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from mandate import Direction

class DeclarationLint(Source):
    """Observed warning on the extracted source. No new dependencies or suppressions."""
    check = 'cargo clippy --locked --offline -p garns_decl --all-targets --no-deps completes with type_complexity in declarations/specializations.rs line 65. Adding -D warnings fails that check. The same return type existed in resolver before the move.'
    impact = 'The warning would block a new blanket warning-free policy. It does not block the workspace builds or §3.10 structure lint. The extraction allows exactly the fourteen visibility changes, so a return-type alias is a separate cleanup.'
    dependencies = 'Dependency-inclusive strict Clippy also flagged collapsible_if and double_ended_iterator_last in syntax/src/lib.rs lines 192 and 250 in scratch. Use the existing scoped kernel check. Evaluate these independent style findings in syntax only under separate authority.'

class EngineBoundary(Policy):
    """Future consumers and comparisons must account for these limitations."""
    observation = 'Session tests exercise synthetic keys and policies. No real query yet combines the runtime, Work, set metrics and pack metrics. Step 3.1 owns Db. The runtime observer is read-only between roots. Never bypass labelled get or all during evaluation.'
    consequence = 'Correct scheduling in isolation cannot prove the actual computation of costs, input paths, registrations, application snapshots, diagnostics or run lifetime. The caller must use the same immutable session policy, handle internal aborts at the root and preserve root limit precedence.'
    recommendation = 'Exercise cold, warm and retry orders against the same keys in the slice. Compare production declaration counters. Retain sized stacks for recursive matching and substitution. Verify rejection and hard failure after alias, capture and default projection. Include expression replay for every position in a fixed sequence.'
    limits = 'Carry Phase 1 findings and coverage gaps forward, including comparison lint, the pending Boolean case, the 19 historical discrepancies and the three conflicting unsupported routes. Do not infer engine support or authority to change the frozen inputs. The existing resolver is still the only product evaluator.'
    cites = Cites[Direction, Quality, Design]
