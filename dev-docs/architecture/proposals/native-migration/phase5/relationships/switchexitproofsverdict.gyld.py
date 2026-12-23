"""Phase 5 | SwitchExit field proof and expression disposition"""
from gyld import Component, model, use


class Decision(Component):
    result = """NO-GO on GARNS d1f42a63c289df8ef991397234a5874cad2d928b and GWZ 0faadfabfadf31b44cdc6b2ae140b2f2abf0cc5c. See switchexitproofs.gyld.py, SwitchExit-RemPlan-7.md and SwitchExit-ReviewCode-8.md and SwitchExit-ReviewState-8.md. The owner authorized one pass over all five findings in switchexitpoliciesverdict.gyld.py and independent re-review. Both axes verified the original five cases and prior controls. Retain the two distinct additional P2 findings. Neither is a new loss of a previously working route relative to the preceding candidate."""
    verification = """The four new test methods failed on 2bb26f0 and passed on the candidate with all 29 SwitchFields tests. Release cargo test --offline --locked for syntax, resolver, engine, values and decl passed 732 tests. Unit passed 1407, installed passed 394, blocked Python frontend passed 477 and both application reader tests passed. The initial missing-extension failure in a -S subprocess cleared with the installed site-packages on PYTHONPATH. Counts exclude duplicate harness entries. A 76-case synthetic matrix matched the prior run. Missing and stale extension tests retained status 2 across parse, check and analyze. Two application scans agreed. All 26 normalized reports were byte identical to the previous candidate with no diagnostics or pending obligations. All thirteen application graphs round-tripped exactly with and without the Python frontend blocked. The separate full reference coverage status of 1 on analysis remains unchanged."""
    delta = """The lane owner compared both installed builds. Code P2-1 affected list, set and object defaults. Earlier publication raised E_ARGUMENT_KIND. The new build proves individual elements but leaves the enclosing declaration pending and raises E_INCOMPLETE. The three assignment controls now publish. State P2-1 gave identical E_GRAPH_UNSUPPORTED failures on both builds for supports over list[Integer] and Id[1==1] in identity, default and requirement slots. Both gaps block graph acquisition for synthetic examples despite passing selected analysis."""
    disposition = """Return the two repairs for owner disposition under ../../plan.gyld.py Review and the review-loop cap. Carry checked element proofs through collection defaults while retaining invalid element rejection. Share bracket argument validation with supports operands, testing malformed brackets and nested applications. No waiver or Phase 6 action."""


@model
class SwitchExitProofsVerdict(Component):
    decision = use(Decision)
