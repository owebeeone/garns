"""First integrated kernel. Step counts are physical Rust additions and deletions with rename detection off."""
from gyld import Component, model, use
from execution_concepts import Policy, Source, Cites
from execution_baseline import Design, Quality
from mandate import Direction

class Steps(Source):
    """Local GWZ and GARNS commits, in integration order, with Rust line counts."""
    declarations = 'd7a50e3ce569a3085c25d0e3f88bbea04acabec1 ca0f2fec10e579edda67284704bd836a4a3e325d 3232 3228'
    foundation = 'b2bdb8a427dc55cf7e7f09b83af6d45545ffbdd8 c466ad4c959140f8b34e96238e4ca7fe3556cb6f 1535 2'
    identities = '71cd369ea1cfcb51e17fe1cc89e5f02e85bb1f8a c81bf8b9ea168517bea5a0cbc40d6dd500d9e4b0 1746 0'
    runtime = 'ed2d006df8b84b998e2610089f8636b8d232b7e9 5b275d96b6d50ced6f498875974e87c206400adb 2246 0'
    matching = '93cbfcb3a071a160c1cc950e2bf45f6e9d816921 4758f5dac641a46c84f8bccd9ddf4487fc6a90a6 1574 0'
    binding = '81a8b3b87f6dbfc975b3295753072d1334f4b389 7bd64d391323c44b83ca9b0eed58f7b3c77a03b2 1554 0'
    order = 'Runtime and terms started from the same foundation. The lead committed 2.4 first, then integrated 2.3 before 2.5 and 2.6. The runtime clone at b2bdb8a4 holds a partial handoff only. Its 440235 files and 104774060669 logical bytes include ignored builds. Other authors returned files from separate temporary directories. No additional shared writers.'
    estimates = '2.1 moved 3224 lines. 2.2 estimate copy plus 300, including the unedited 1030-line pack store. 2.3 estimate 350 beyond 1523 carried, actual net 723. 2.4–2.6 estimates 400, 350 and 200 edited lines. Additions include copies, splits, relocated signature code and tests, so they are not counts of revised statements.'
    crates = 'Decl 3231/3224. Kernel 12981/7000 including 5278 integration-test lines. Engine 984/12000. Cases 1439/800. Conformance 3124/2000. The last three are unchanged. The kernel is 1019 lines below twice the target.'

class KernelChecks(Source):
    """Results on Steps.binding until superseded by a new review."""
    platform = 'Local macOS 26.6.2 arm64 with Rust 1.96.0. From resolver-redesign/garns/native use locked offline Cargo, private targets and GARNS_REQUIRE_ORACLE=1 for conformance. No Python or other-platform run.'
    tests = '204 passed and one ignored in each of debug and release across garns_decl, garns_kernel and garns_engine. 102 Phase 1 checks, seven declaration and stack tests, eight packs, five fault and persistent-set controls, 35 scheduler and graph, five identity controls, four environments, 13 matching, nine binding, 16 templates.'
    scheduling = 'The 21 original runtime and four graph tests are joined by ten session controls. The runtime charges first demand, root zero, free completed hits. Stalled components carry every internal labelled wait. Run scope propagates before cuts and on joins. Stable answers are published only after a successful root. The immutable observer supports between-run publication snapshots without a second map.'
    controls = 'The drafts exposed two runtime cleanup problems. The context now stores its owner key for guards dropped during abort. An expired context cannot start another dependency. Synthetic checks of the final runtime covered 11664 paired graph runs, duplicate cancellation, stale wakers and three 65536-deep paths on a 128 KiB stack.'
    store = 'Deep surfaces and shared 4096-level signatures exercise bounded access and depth. Positional binding keeps its own arity result while the schedule still requests mandatory operands. An independent matrix over 48422 synthetic inputs found 12002 bound, 24118 pending and 12302 arity outcomes. Rich semantic admission remains with the future driver.'
    matching = 'Five recorder controls carried. A repeated typed input needs both Kind reads even when the pair is shared. Transparent aliases preserve the supplied capture and use the target for family signature or variable-domain comparison. Tests distinguish mismatches, malformed signatures, ranking and shared checks. Earlier drafts missed these controls.'
    tooling = 'cargo fmt -p garns_kernel --check and cargo clippy -p garns_kernel --no-deps --all-targets -- -D warnings passed. All ten structure checks and both freeze tripwires passed. Temporary syntax check on 44 changed Rust files and 18 prior versions included disabled branches and macro tokens. 39 checker controls passed. No claim about arbitrary macro expansion.'
    limit = 'This is kernel evidence. Real registration, evaluation, diagnostics and semantic cycle choices require engine queries. No product result follows from model or scheduler tests.'

class Carry(Policy):
    """Reconcile the Store test inventory with the explicit removal of test-only APIs."""
    baseline = 'Phase 0 record and test-capture-inventory.md identify 29 Store-level tests. See surface-and-crates.md §4 and §2.10 of the redesign for the excluded binding paths. The original resolver tests are still present.'
    kept = 'Carry 16 of 17 templates.rs tests through the resumable schedule, matching, registry and identity APIs. Carry five of seven Store-level environments.rs tests for their semantic portions including the ignored coarse clock. Count work with the kernel record. Preserve the five inline matcher tests separately.'
    omitted = 'The expansion and indexing method test at templates.rs:252 and the expansion counter in the mixed growth test use discarded test-only paths. Two environment cases at 277 and 341, parts of three others and all five substitution.rs cases require the displaced causal Uses machinery.'
    follow = 'Keep those eight cases and the partial obligations visible. Recheck expansion, indexing and their counts in 3.6 and 4.12–13. Establish actual binding projection and order independence with the engine. Synthetic dependence proofs do not establish this. Do not revive a parallel evaluator for obsolete test helpers.'
    cites = Cites[Direction, Design, Quality, Steps, KernelChecks]

@model
class KernelCandidate(Component):
    authority = use(Direction)
    design = use(Design)
    quality = use(Quality)
    commits = use(Steps)
    checks = use(KernelChecks)
    carry = use(Carry)
