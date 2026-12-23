"""Phase 6 | Remediation of selectedinputs.gyld.py per Inputs-ReviewCode.md and Inputs-ReviewState.md."""
from gyld import Component, model, use


class Correction(Component):
    scope = """Retain the scope of selectedinputs.gyld.py. Both reviews found parameter field ownership was being checked from a nested path. Compare local record and enumeration ownership through the declaring operation, still validating each field against the argument path. Exercise sibling component redirection."""
    proof = """Operation declarations can carry the engine fallback category Type. Require a runtime type carrier of a supported declaration kind too. Reject a bare identity field without relationship evidence before publication. Keep resource identities separate from structural parameters. Pin the ordinary and strict obligations of 92.5 and 100.1 in permanent controls."""


@model
class InputRepair(Component):
    correction = use(Correction)
