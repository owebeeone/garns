"""Proposed roles and integration rules. Assign people only after authorisation."""
from execution_concepts import Policy, Cites, Raises
from execution_baseline import Design, Workspace, PhaseZero, Quality, Commission
from execution_decisions import Staffing, Diagnostics, CostEvidence

class Integration(Policy):
    """One lead owns the integrated tree, shared files and publication of results."""
    exclusive = 'Lead alone edits Cargo files, crate roots, module registration, kernel parent, Work, Db, keys.rs, faults.rs, outcome.rs, evaluator dispatch, cross-area adapters and the differential ledger.'
    worker_scope = 'The lead records exact allowed files and case IDs per package against a clean root/member pair. Named areas below are proposed allocations, not existing paths. Each leaf module and its tests have one writer. Request shared edits from the lead.'
    lanes = 'Inspect gwz local list and gwz status at both ends. For authorised concurrent writers create separate whole-workspace lanes with gwz local clone from the verified delivery or integrated pair. Check both revisions and clean state before assignment. Keep one integration lane on resolver-redesign.'
    approval = 'Record which phases the owner has authorised. An accepted output supplies evidence for the next decision. A dependency edge never grants authority to start.'
    handoff = 'Return base pair, file list, diff, decisions used, test commands, results, scope gaps and failing synthetic cases. The lead checks ownership and applies reviewed changes in dependency order. Stale bases require another comparison and affected reruns.'
    history = '§7 excludes merges and tags. Proposed handoff uses a reviewed content diff for owned member files only. Exclude GWZ state, locks managed by GWZ and unrelated edits. With implementation approval the lead uses gwz add and gwz commit per accepted step. Push only by explicit request through GWZ.'
    recovery = 'Keep local lanes until all work is accounted for. Preserve failed evidence and the last good pair. No automatic reset, lane disposal, merge or push. Defer cross-lane conflicts to the lead.'
    cost = 'Track elapsed time to accepted steps, reruns and time blocked on shared changes. Reduce simultaneous writers if integration dominates. No speedup has been measured.'
    cites = Cites[Design, Workspace, PhaseZero, Commission]
    raises = Raises[Staffing]

class Interfaces(Policy):
    """Publish one versioned query catalogue before splitting the implementation."""
    layers = 'Declarations depend on syntax, kernel on declarations, engine on kernel and values, resolver on engine. Conformance consumes engine, declarations and cases. No main workspace dependency on the oracle.'
    execution = 'Typed immutable outcomes via Cx::get or all. Label every edge with phase, position and call index. Runtime owns the session memo. Evict run-scoped outcomes at root completion. Never cache an internal abort.'
    identity = 'One evaluator and one binder. One cursor advances over empty and exhausted packs for scheduling and consumption. Compatible takes the same unaliased pair for request and lookup.'
    failures = 'Store dependence against producer inputs. Project for each use. Preserve each mandatory condition and its fault. Classify once at the owning boundary. Never decide by comparing diagnostic text.'
    controls = 'Use Db::metrics() for counters. Resolve depth charging, lifetime, effects and cycle policy in the catalogue. No private result tables. Changes to shared contracts go back to the lead with all affected consumers listed.'
    cites = Cites[Design, PhaseZero]
    raises = Raises[CostEvidence]

class Assurance(Policy):
    """Separate construction, comparison and independent judgement."""
    reviewers = 'At most two independent reviewers per gate. One checks semantic correctness and counterexamples, the other checks safety, scope, costs and evidence. Neither reviews their own changes. Collect findings separately before reconciliation.'
    receipt = 'Pin the exact root and member versions, changed inputs, phase scope, requirement sources, platform, toolchain, command, case IDs, order, cold and warm outcomes, metrics and omissions. Version changed inputs and retain old reviews.'
    differential = 'For cases in scope under §3.5, close every proposed or open difference. Reviewer closes oracle errors with decided rule and authoritative case, or representation changes with proven equality. Owner alone closes intended changes. Fix and retest engine defects.'
    exposure = 'Report independent and oracle-derived expectations separately. Replay order-dependent cases in recorded order and report remaining limits. Require oracle inputs for replay. A skipped, unmeasured or missing check remains unknown.'
    carry = 'Before Phase 3 engine work address the recorded comparison-lint gaps for match, contains and PartialEq::eq. Preserve the oracle freeze, follow the P3-21 replay protocol for case-format edits, and include the cases manifest when next touching its tripwire.'
    code = 'Apply repository brace and conditional-scope rules to changed code, including disabled branches. Prefer syntax-aware checks. Record outstanding migration separately. Preserve the dependency boundary and report lint blind spots.'
    stop = 'On failed phase exit return evidence to owner. In Phases 3–5 stop for any required kernel or query-contract change. Report size per step and crate. Stop above twice a crate target or the explicit slice ceiling. No automatic switch to the fallback.'
    cites = Cites[Design, PhaseZero, Workspace, Quality]
    raises = Raises[Diagnostics]
