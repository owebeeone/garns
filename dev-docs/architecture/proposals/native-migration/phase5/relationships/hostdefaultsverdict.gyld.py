"""HostDefaults ledger for hostdefaults.gyld.py."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'Accepted for direct host field defaults and shared intent lookup correction at GARNS 16ce20d5e6eef13abec4266c997ab3d3226fa3ca and GWZ 8aab990fdaaa70c616fe781a151b0a71a015852f. No phase approval.'
    ledger = 'From GARNS 59938dc and GWZ a0db13d to 7ebef57 and c77d21d. HostDefaults-ReviewCode.md and HostDefaults-ReviewState.md both NO-GO on local defects. Code P2-1 used enclosing scope for applied intent carriers, also reproduced in scalar rule validation after recordrulesverdict. Code P2-2 lost dependent carriers. State P2-1 lost supplied dependent arguments. HostDefaults-RemPlan.md combined all three. HostDefaults-ReviewCode-2.md and HostDefaults-ReviewState-2.md GO after original probes and extended controls. All closed.'
    verification = 'Compared native and test inputs to isolated release build. Python 3.13 installed wheel with Python semantics and Lark blocked 218 passes. Unit 1198 passes. Locked Rust release resolver 446 passes plus filtered inner rerun. Both corpus reader tests still fail for every application, 26 failures. Remediation preserved all initial diagnostic rows and counts from hostdefaults.gyld.py. 2105 library obligations including thirteen additional pending cases. Follow up newly visible Open edX callback mismatches, runtime defaults from required values, scalar intent defaults, union and compound constants, predicate operations and other open parity gaps. No expectation lowered.'


@model
class HostDefaultsVerdict(Component):
    verdict = use(Verdict)
