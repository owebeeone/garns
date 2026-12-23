"""Phase 6 | Hold following gaps.gyld.py, gaprepair.gyld.py, gapbindings.gyld.py and gapmembers.gyld.py."""
from gyld import Component, model, use


class Hold(Component):
    scope = """GWZ 38339848bfab5b8001ed9b8bbcb84abaf2bfdfa3 and garns 838cc5ebc4f937167f0283b370907531f14b025a. Gaps-ReviewCode-4.md P2-7 and Gaps-ReviewState-4.md P2-10 independently identify the same unresolved provider substitution. Both give NO-GO. Two remediation rounds and the additional local correction are exhausted. No fourth remediation or phase exit approved."""
    positive = """10.1 now has no dependent obligation, retains the applied resource identity and round-trips. Its bare program reports an unused resource. Adding a query selecting m.Entity makes both analysis and strict checking exit zero. The sibling view row and outer qualified reference mutations fail. The eleven unsupported cases from policies.gyld.py are unchanged."""
    blocker = """Independently replayed two file-qualified imports F.d.S and G.d.S. The two modules d.M and d.N have the same creation prefix but distinct source origins. Replacing a terminal member alone fails either way. Replacing just the provider succeeds either way even though the member and its provider now point into different files. A consumer could attribute a valid read to the wrong instance. Never use a path prefix alone as proof."""
    proposal = """Recommend an explicit ownership check based on the provider's declaration identity and the selected member's source location, with retained forwarding evidence for valid inherited, aliased or shared members. Compare against the available containment and binding checks in import/record_rows.rs. Require rejection of independent substitutions of provider, terminal and parent in both directions. Include two modules in one file and the same module instantiated twice, legal cross-file inheritance, qualified aliases and projection controls. No owner approval inferred."""
    evidence = """Release wheel SHA256 32dbdce7ae0818465b7dcd36f06dad7f9917fce04c6c2a927fb3e9fa1d7377b4. Passed 956 Rust tests, 1448 unit, 1429 historical, 539 installed and seven public tests covering 26 application checks. Historical comparison retained all 1457 vectors including the 18 reviewed acceptance differences and 96 differing rejection vectors. Replayed 141 diagnostic controls. Earlier reused scratch builds contained ad hoc probes with missing scratch inputs. The final suites used a fresh archive."""
    followup = """Separately track unqualified source alias rejection from Gaps-ReviewState-4.md alongside the detached context and fixed-base observations in gapbindings.gyld.py. A plain alias S as X fails with invalid completed alias target category. Check the allowed target categories against valid source alias semantics before changing them. This does not block the qualified controls."""


class SelectedPass(Component):
    proposal = """After resolving the compiler gaps, assign one implementer to retain the checked references in the selected walk and exercise graph publication and reimport together. Keep scope to the compiler, without execution of application effects. This record is planning evidence only."""
    reads = """50.1 needs validation binder scope in every. In 68.1 preserve by_id and R in catalogue lookup. In 75.1 preserve Caller.user and its User projection. In 79.1 and 80.1 maintain order, union projections, final filters and aliases. Check each branch's scope and field identity independently."""
    writes = """In 74.1 retain R and the released roles. In 83.1 keep mapped item, filter and replacement target. In 83.2 keep the saved collection, iteration variable and remove target. In 85.2 retain Work and the returned receipt binding. Share the operation checks in analysis/effects.rs."""
    lifecycle = """81.1 needs the coordination-to-resource edge. 87.1 needs the operation-to-workflow edge and workflow references to make and R. Use analysis/effects/lifecycle.rs. Check how the graph represents each declaration before exposing a callable. Python frontend.model.CALLABLE_KINDS excludes workflow and coordination. Do not infer execution semantics from successful compilation."""
    controls = """Python selected coverage was complete for all eleven after adding explicit queries for R in 68.1 and 81.1 and Object in 74.1. Preserve those controls and the corresponding unused declarations. Require negative checks, graph round trips and tampered-reference rejection. A shared pass still needs separate checks for each family."""


@model
class GapVerdict(Component):
    status = use(Hold)
    remaining = use(SelectedPass)
