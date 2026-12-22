"""Phase 5 | ExpressionVerdict"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """Focused GO for expressionpass.gyld.py under expressionrulings.gyld.py covering expression78.gyld.py. Changes to the three studies are limited to GARNS declarations and the four current coverage hashes. No external execution, parser, dependency, SQL, Python product or wire schema change."""
    review = """8a35115 / 96029d0 received dual NO-GO in ExpressionPass-ReviewCode.md and ExpressionPass-ReviewState.md. ExpressionPass-RemPlan.md merged the three local defects. Both reviewers explicitly closed all findings on 91f34d54b5e988e8c79a36042a027723e1dce93f / 7bdea15bd9b0302740e92ad779bbc8e11c33dd79 in ExpressionPass-ReviewCode-2.md and ExpressionPass-ReviewState-2.md. Code P2-1 projected nominal keys, Code P2-2 and State P2-1 declared pure arguments including guarded optionals, Code P2-3 exact decimal comparisons. The earlier Float64 literal rejection was superseded by owner ruling. Variable rejection remains covered."""
    evidence = """Two fresh release scans agreed across 13 public studies and both modes. Comparing full diagnostic multisets from shaperulesverdict removes exactly the targeted 78, with zero additions. 36 Boolean record rules, 31 query expressions and 11 runtime predicates. 258 diagnostics at 141 locations became 180 at 100, 94 check and 86 analyze. All 626 native, 1316 unit and 336 installed tests passed. All 22 graph imports retained content and stable reimport. Public syntax and targeted static and historical selected audits passed for Plane, KubeRiva OMS and Open edX."""
    balance = """Public acceptance failures 24 to 21. Twelve library failures and nine analysis failures. Jira adapter passes both. Documenso, B2B and Tactical RMM also meet analysis expectations. Documenso and B2B library checks have zero diagnostics but still have 3 and 100 pending obligations respectively. Analysis acceptance permits reported reference coverage errors. No broad Phase 5 GO."""
    followup = """Block graph publication for query context reads until typed context slots can be distinguished from zero-argument hosts. Synthetic context equality checked but previously produced an invalid import during development. It now returns E_GRAPH_UNSUPPORTED before publication. Enum declarations and record rules remain unsupported in selected graph publication. A separate design should cover those facts and reject wrong owners and types at import. These limit graph consumers beyond the checker scope. Next investigate the 30 argument constraint diagnostics including 26 in KubeRiva where validating a decimal predicate and admitting a stored zero are separate operations. No implicit authority for broader changes."""


@model
class ExpressionVerdict(Component):
    ledger = use(Ledger)
