"""Conditions ledger for conditions.gyld.py and union investigation."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'Accepted for the focused condition checks only at GARNS 6e882b5a54c3d8983d01672af9ff7e10cfc08d62 and GWZ 6dffd6579488dee52329d076a5a87062467f622a.'
    ledger = 'From d482cf6 and 641f9f4 to 959d2c8 and 46de70a. Conditions-ReviewCode.md NO-GO on P2-1 transparent grouping and Conditions-ReviewState.md NO-GO on P2-1 intent identity. Conditions-RemPlan.md merged both local corrections. Conditions-ReviewCode-2.md and Conditions-ReviewState-2.md both GO after independent replay. No open focused findings.'
    verification = 'Compared native and test files changed since 047f80f to isolated build inputs. Locked offline release resolver 446 plus filtered inner rerun, Python 3.13 installed suite 230 with Python semantics and Lark blocked, unit 1210 passed. Same diagnostics, obligations and exits as conditions.gyld.py after correction. Public reader failures remain 26 of 26 against historical 2 of 26. Phase 5 remains open. Direct intent parameter graph import can fail even with ordinary equality per State review. Reproduce independently before extending publication. Rule-bearing records still lack graph publication.'


class UnionProbe(Component):
    provenance = 'Observation only. Same source as the accepted candidate except isolated native/engine/src/reference.rs ordinary library dispatch included type_expr beside optional_generic. No production change. Compare Python 554569b Resolver.run on synthetic world App declarations and native check, analyze and supported graph round trip.'
    evidence = 'Both type J = Text | Integer and value J = Text | Integer passed the probe and reimported, previously E_CONSTANT_RUNTIME. Text | null still failed E_CONSTANT_UNSUPPORTED. Text | list[J] yielded E_ALIAS_CYCLE for type and value. Python accepted all four. On the same public multiset 587 rows removed and 721 added including 503 unsupported constant operations, 176 alias cycles and 42 unsupported scheduler requests. Total 4342. Do not promote routing alone.'
    boundary = 'Rule 5 in current/capture/requirements/quality_r3.gyld.py preserves E_ALIAS_CYCLE for declared type loops. Python templates.declared_type_cycle stops at certain applications. Python rejects type J = J yet accepts type J = J | Integer as well as list recursion. The latter observations alone do not settle intended recursion semantics. Separate bare aliases, direct union recursion and collection-mediated recursion in design review. Test null as a type alternative independently from literal evaluation. Require finite identity through selected bindings and graph import, preservation of hard cycle failures and missing names, and full rerun before adoption. No authority to waive parity or change language rules.'


@model
class ConditionsVerdict(Component):
    verdict = use(Verdict)
    followup = use(UnionProbe)
