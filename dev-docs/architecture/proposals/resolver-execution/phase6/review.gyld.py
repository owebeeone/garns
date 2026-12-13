"""Phase 6 case review and retirement decision at the local redesign revisions."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality

class ReviewBasis(Source):
    """Review all captures against independently cited language rules."""
    direction = 'The owner continuation in phase4/mandate and the later owner instruction to continue after Phase 5.3a apply to transition.gyld.py steps 6.1 and 6.2. No change to language rules, graph behaviour, diagnostic policy or the original evidence.'
    previous = '4df8e16ededff3b1f01cd349fd50282a2dbd9075 de4ad063869b5a8b787b7193c93fd4ef5b93ad9a'
    prior = '53c45db219517ec1c326f4a0bc0d55fb6bd3237bf3d650e4e59a6c70acce11d7'
    supplements = 'ExactValues Identity LanguageD7 LanguageH2 LanguageH2Part1 NativeFacts OutputAndPending Privacy T-C20 T-C24 T-L034 T-L060 T-L108 T-S18 TransportSection5 TransportSection6 TransportSection7 UnchangedVariadic. Source-backed additions to the Phase 1 rule index are drawn from the linked current capture requirements. They do not change the language.'
    inventory = '986 captured scripts at 42 source files, 970 independent of order and 16 order-dependent. Separate 166 authoritative scripts are not candidates for this promotion. Review against the Phase 1 rule index and the scoped owner rulings. A clean differential establishes agreement only.'
    cells = 'RustResolver-CausalContract-Cells.md at the cited revision. T-C20 lines 1906 to 1907 covers delayed typed defaults, T-C24 lines 1948 to 1953 distinguishes pending and false entry, T-L034 lines 377 to 382 covers declared type identity, T-L060 lines 664 to 666 anchors a family signature error at the application, T-L108 lines 1189 to 1196 covers the typed empty list, and T-S18 lines 1664 to 1665 specifies ordered member checks. Resolver-Scheduler-Phase2.md lines 68 to 69 preserve required independent defaults during unknown selection.'
    qualified = 'Privacy in requirements/application.gyld.py applies caller permissions separately from result reuse. LanguageD7 supplies the empty-list typing rule and LanguageH2Part1 the family signature rules. D-23 still requires earliest actual origin and relevant notes on admission errors. Its earlier bracket allowance cannot justify those final diagnostics. Distinguish E_FAMILY_SIGNATURE, invalid receivers and index errors from those admissions.'
    application = 'UnchangedVariadic preserves distinct creations. NativeFacts and Identity require actual owner and binding identity. TransportSection4 to TransportSection7 cover ownership, lookup, surface identity, and nominal and typed references at the pinned TransportContract lines 85 to 216. The local document differs later at line 247. No later identity-role clarification is used. D-32(a) incorporates the public graph contract. PublicGraphAbcs lines 25 to 30 and 151 to 160 require selected instance identity and the resolved authored row. ProductReadme lines 37 to 59 and 110 support public consumer and import behaviour. FrontendRevision RULE-MOD-003 and RULE-MOD-004 at line 14 restrict create to a definition. Its World boundaries rule at line 19 limits world consumption to builds and deployments. Those restrictions alone do not establish the diagnostic locations for invalid creations.'
    frozen = '9173156cc4c385e0fb635bc7d5b7b6ccaf9c651e30a1b54a6ee04d318c663f4a'

class ReviewResult(Source):
    """Ten disjoint assignments with a specific decision for every script."""
    pair = 'f627b48317d3b1a8939eb4f7461bb8e88ba6291f bcf8ec7f80a8413d1675f88ce3eceda6cfd0f9a1'
    table = '13087e8c01f62c07bd6336312292306fd53b9bd3e9c6f5006e1a19991f21161e'
    cases = '831 reviewed and 155 gaps. All 831 reviewed cases passed the independent replay against the new engine. Of the gaps, 27 reflect superseded captures and 128 still lack sufficient independent support under the reviewed sources.'
    method = 'native/conformance/phase6/reviews.tsv binds every path to its frozen content digest. CONFIRM applies to the entire script. review.py materializes the Reviewed status and first cited rule in a temporary corpus. The remaining citations support the same outcome. GAP leaves the original case Captured. A gap can identify a missing source or an already superseded expectation.'
    preservation = 'Keep the original input tree byte-identical. The Phase 1 coverage check relies on capture status and the Phase 4 differential checks exact provenance, status and SHA-256. The separate review view preserves those historical comparisons. Its only case changes are status and primary rule.'
    reviews = 'Independent semantic review challenged bracket-only diagnostics and the use of transport clauses to decide language lookup. Require a rule for the actual resolution. The integrity reviewer checked the case identity and subset protocol before the final reductions. The lead repeated validation on the final table. Of the reviewed cases 826 are independent and five retain restricted orders. The gaps include 144 independent and eleven order-dependent captures.'
    validation = 'From native/conformance/phase6 run python3 -B test_review.py and python3 -B review.py --replay. The existing full Rust driver points at the temporary directory. Compare cold and warm results using each recorded order class. Validate every path and position count. The controls reject incomplete or duplicate tables, invalid IDs, changed inputs, missing evidence and promotion of superseded expectations.'

class ToolingFollowup(Source):
    """Out-of-scope documentation issue recorded separately under design section 6."""
    observed = 'At de4ad063 the docstrings in tools/template_concept_contexts.py line 6, template_primary_contexts.py and template_supports_contexts.py line 4 refer to running template_parity. The named Rust example was retired in the product transition.'
    effect = 'Following those old instructions no longer reproduces a comparison from the product checkout. The conformance driver and product validation do not require that example. This does not block the redesign.'
    proposal = 'In separately authorized tool documentation work, identify the pinned historical workflow or direct users to supported conformance checks after confirming that the expected output formats agree. Leave the scripts untouched here.'

class ReferenceDecision(Policy):
    """The comparison ledger is closed. Independent coverage remains incomplete."""
    verdict = 'Keep native/oracle and its workspace exclusion. Do not delete the reference engine or alter comparison pins. Original expected results for OW-20 through OW-37 and IC-01 through IC-09 were superseded. Their reviewed replacements or intended decisions remain in the Phase 4 ledger. Those 27 historical scripts cannot be endorsed unchanged.'
    unresolved = 'Many scripts exercise creation and record identities in worlds, implicit applications and unsupported open lexical captures. Other gaps involve diagnostic origin and related notes, exact depth positions, Boolean mode validation, and the order of checking candidates when a family requirement is unresolved. See the path-specific reasons in reviews.tsv. A gap alone is not evidence of a product bug.'
    next = 'For remaining independent coverage, resolve the precise obligations in the GAP rows and re-review affected sessions. Retain historical observations when a corrected case supersedes them. The decision to keep the reference permits the final performance task under rulings/performance.gyld.py.'
    cites = Cites[ReviewBasis, ReviewResult, Design, Quality]

@model
class PhaseSixDecision(Component):
    design = use(Design)
    quality = use(Quality)
    basis = use(ReviewBasis)
    results = use(ReviewResult)
    followup = use(ToolingFollowup)
    decision = use(ReferenceDecision)
