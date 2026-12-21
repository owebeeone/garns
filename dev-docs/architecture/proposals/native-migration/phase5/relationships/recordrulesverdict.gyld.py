"""Decision ledger for recordrules.gyld.py."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'Accepted for Rust scalar record validation only at GARNS de16bbd5e5673e378abdea03fbe363399c205593 and GWZ 5934d5ae2533ccaa884bd493261689488206cd8d.'
    ledger = 'From db71221 and 41629f9 to 85f12b2 and 6d74481, RecordRules-ReviewCode.md and RecordRules-ReviewState.md both NO-GO on comparison tails and optional equality, plus State on open optional obligations. RecordRules-RemPlan.md merged local corrections at 31af456 and 85467be. RecordRules-ReviewCode-2.md and RecordRules-ReviewState-2.md both NO-GO on remaining token-only comparison tails. RecordRules-RemPlan-2.md required a single supported binary operator. RecordRules-ReviewCode-3.md and RecordRules-ReviewState-3.md both GO after direct reproduction. No architectural finding.'
    tests = 'Compared modified production and test files with isolated build inputs. Release wheel 209 installed with Python semantics and Lark blocked, 1189 unit, release Rust resolver 446 plus filtered inner rerun. Reader tests still fail all 26 cases. Direct corpus replay after each reviewed correction identical on diagnostic rows and per-application counts, pending counts and exit codes. 4955 library and 2714 selected diagnostics remain. No waiver or phase exit.'


@model
class RecordRulesVerdict(Component):
    verdict = use(Verdict)
