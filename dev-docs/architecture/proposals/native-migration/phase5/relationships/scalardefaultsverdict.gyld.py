"""ScalarDefaults ledger for scalardefaults.gyld.py."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'Accepted for direct stored inputs only at GARNS e308afef9bc34e5e2b5699a9dbe278754a8de1d2 and GWZ a69a8797261a6bb74e952a974938daf1789cb257.'
    ledger = 'From e1506fd and 183b9a0 to 7c62682 and c25b643. ScalarDefaults-ReviewCode.md NO-GO on P2-1 nested optionals. ScalarDefaults-ReviewState.md GO with same observation. ScalarDefaults-RemPlan.md treated the issue as blocking. ScalarDefaults-ReviewCode-2.md and ScalarDefaults-ReviewState-2.md both GO with direct replay after the local correction.'
    verification = 'Compared modified native and test inputs in the isolated release build. Python 3.13 installed suite 224 with Python semantics and Lark blocked. Unit 1204. Locked release Rust resolver 446 plus filtered inner rerun. Direct check and selected analysis rows, counts, obligations and exits unchanged from scalardefaults.gyld.py after remediation. Reader tests still report 26 failures. State noted type A=optional[Text] rejecting a Text literal. Check declared wrappers separately. No phase exit.'


@model
class ScalarDefaultsVerdict(Component):
    verdict = use(Verdict)
