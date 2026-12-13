"""Preserve both independent first-round reports against their original target."""
from execution_concepts import Source, Policy, Cites
from candidates import CandidateOne
from execution_baseline import Quality, Design, PhaseZero

class FirstReviews(Source):
    """December 12. Two peer-blind reviews of CandidateOne.coverage. Both returned NO-GO."""
    scope = 'Both reviewers confirmed the baseline, owner scope and seven-step change boundary. Both reproduced the 61 passing model and catalogue tests and checked evidence links. No §2.7 derivation failed.'
    semantic = 'Blockers at native/kernel/src/dependence.rs lines 653 and 462–474, 591–611. Pending returns before validating the next Boolean operand. Nested aliases repeatedly traverse the prior failure group even when the cause is shared.'
    safety = 'P2 at the same conjunction and projection loops, independently found with one forwarded atom and distinct faults over an ambient input. The reviewer also passed structural and freeze checks.'
    minor = 'The T-L020 summary omits the immediate-probe exception. DR-8 selectors print the same 135 cases twice. Neither changes the first verdict.'
    decision = 'Keep the gate closed. Both blockers concern the standalone implementation. Recheck the full gate after local repairs. No change to DR-1, DR-2 or engine scope follows.'

class NestedFailure(Source):
    """Adversarial witnesses with linear input, one final observable conjunction."""
    shared = 'Start with a missing member. Each alias forwards one input and adds one fault at a fresh position on that input. Output stays soft with n+1 conditions. From 256 to 1024, unions grew 50048 to 593408 and visits 317412 to 4021860.'
    ambient = 'Keep each new condition on an ambient input instead. Owning both inputs is soft. Owning only the forwarded input reports the first ambient fault. From 64 to 256, unions grew 7565 to 54893 and visits 42556 to 341788.'
    cause = 'The eager array was rebuilt and hashed for every producer. Combining identical handles in one batch does not cover a chain that projects before adding a distinct condition.'
    reproduction = 'Temporary safety witness SHA-256 e6541c0c6c29e19c8b2c974cdffbc5f16d30ebb77a81cffcb06660cebcbc38ed at member 368ac374. Use the later growth regressions for durable reproduction.'

class PendingEvidence(Source):
    """D-17 and R15 resolve different questions."""
    witness = 'In a concept under Outer[value Flag:Boolean], evaluate(Flag) and evaluate(Empty.NoSuch==1) reported E_MEMBER when Flag was unbound. The same held for or and implies. A constant operand type error also surfaced. With a normal Boolean right operand the result stayed pending.'
    guard = 'A specialization using the same unbound flag and its own M.Missing stayed pending. Adding a fixed missing member gave E_MEMBER. Rebinding false short-circuited the conjunction. The lead and semantic reviewer checked cold and warm on the frozen replay binary.'
    source = 'RustResolver-DecisionRequests.md line 271, RustResolver-CausalContract.md lines 306 and 319, retained_selection/value_task.rs lines 118–129, 147–153 and 231–244. The first-pending value rule at §2.5 line 333 cannot discard independent validation.'

class RepairScope(Policy):
    """Retain the seven operations, per-caller ownership and authored order."""
    pending = 'Keep the pending value apart from validation. Transport potential failures through projection. Only the owning boundary can discharge a caller-sensitive check. Keep pending if every check can defer, otherwise preserve the first hard fault.'
    growth = 'Share unchanged conditions and projections across producer boundaries. Charge work on consumption and repeat the counterexamples under the unchanged bound, including the negative control.'
    zip = 'Read T-L020 with LanguageD3, C1 and RustResolver-CausalContract-Cells.md lines 224–228. A concrete mismatch can reject inside an immediate probe if owned shape evidence can resolve it. Contradictory fixed lengths remain hard.'
    cites = Cites[CandidateOne, FirstReviews, NestedFailure, PendingEvidence, Design, Quality, PhaseZero]
