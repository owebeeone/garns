"""Follow-up to ../verdict.gyld.py. Scope and authority in result.gyld.py."""
from gyld import Component, model, use


class Decision(Component):
    status = 'Status: **accepted at GWZ cc1c6a069caf53729daded3ee9e16be75f9cc558 and GARNS 236ac6a2c6c596d404fa13f36530c26bcf2fa7d5 after Binding-ReviewCode.md and Binding-ReviewState.md reported GO; this accepts the Phase 3 protected ancestry correction only**.'
    ledger = '19 December 2026. One fresh peer-blind round, no remediation. Both independently closed the same Phase 3 fourth-review defect, Code P2-1 and State P2-9. No new P0 through P3 findings on this correction. No observed production escape. Previous verdict remains historical evidence. No Phase 4, public switch or release decision.'
    validation = '566 release tests across garns_engine and garns_resolver, including fixed receiver cache isolation. All 1059 Python unit tests passed. Isolated library discovery passed 21 methods plus the separate native FIFO reopen test. All 831 reviewed conformance cases passed with 155 gaps retained. Replay used a temporary candidate archive with the Phase 1 historical include workaround. Changed native files compared byte for byte.'
    limit = 'The fixed receiver scheduler test isolates concrete requests. In whole-library checks an open definition referencing A[Text].P through unresolved ancestry can independently report visibility failure. Concrete grants do not imply that every instantiation is entitled to access.'


class Followup(Component):
    evidence = 'Alongside result.gyld.py Followup, Code observed open nested inheritance failing even with public access. Reproduced on baseline and candidate with module Outer[type T] {public module Mid {public type P=T}} module B[type U] inherits Outer[U].Mid {public type X=P} create B[Text] as b. E_BASE at column 86 and E_NAME at 114.'
    disposition = 'Open alias and nested bases can prevent a library pass. Review pending semantics for both forms before claiming broader Library coverage. These pre-existing results are independent of the protected-access fix. No extension of implementation scope.'


@model
class BindingVerdict(Component):
    checkpoint = use(Decision)
    separate = use(Followup)
