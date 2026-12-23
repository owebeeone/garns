"""Phase 5 | Collection defaults and applied operands review disposition"""
from gyld import Component, model, use


class Decision(Component):
    result = """NO-GO on GARNS 597bfa2a634d52164d96c87295ce3915c403d457 and GWZ 4bc0a916f754125edb0b9fccfe2492cf3719ff0e. See switchexitcollections.gyld.py, SwitchExit-RemPlan-8.md and SwitchExit-ReviewCode-9.md and SwitchExit-ReviewState-9.md. The owner authorized one coordinated repair of the two round 8 findings followed by re-review. Both independent reviewers verified closure of both original cases. Four new P2 reports describe three distinct defects. The lane owner reproduced all nine variants below with identical results on the prior d1f42a6 and current 597bfa2 release builds."""
    verification = """The prior build failed 17 subcases across two new SwitchFields methods. All 31 focused tests now pass. Release cargo test --locked --offline for syntax, resolver, engine, values and decl passed 732 tests. Unit passed 1409, installed passed 394, blocked Python frontend passed 479 and both application readers passed. The 76-case synthetic matrix matched the previous run. All six absent and stale extension cases returned status 2. Two scans agreed with zero diagnostics or obligations. All 26 normalized application reports matched the previous build byte for byte. The separate full reference coverage status remains 1 for analysis. All thirteen application graphs round-tripped exactly in clean and blocked installations."""
    findings = """Code 1 and State 1 independently identified the same missing optional payload traversal within object entries. Two nested default forms and one assignment fail E_CONSTRAINT. Code 2 identifies three conditional forms in or around collection defaults with E_INCOMPLETE despite compatible arms. State 2 identifies three forms of external resource in use declarations with E_GRAPH_UNSUPPORTED after successful checking. Each prevents graph access in at least one supported case."""
    disposition = """Retain all three and return for owner disposition under ../../plan.gyld.py Review and the review-loop cap. Recommend sharing the traversal of optional collections and conditional branches between declaration proof and field policy checking, retaining guard checks and invalid sibling controls. Separately validate both external resource tokens in resource use types and reject malformed graphs. No language waiver or Phase 6 action."""


@model
class SwitchExitCollectionsVerdict(Component):
    decision = use(Decision)
