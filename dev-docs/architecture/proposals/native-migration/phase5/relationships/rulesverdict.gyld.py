"""Decision on rules.gyld.py under the Switch checkpoint at switch.gyld.py."""
from gyld import Component, model, use


class Audit(Component):
    verdict = 'Accepted at GARNS cc7e8cd55a6158e10b4db5f3e5e70d722bebb09d and GWZ bfdbb770ee851f8dd8f920dd46bfa714fedc6046 after Rules-ReviewCode.md and Rules-ReviewState.md reported GO. One peer-blind round. Zero review findings, no remediation or known audit escapes. Acceptance covers the 124 dispositions and audit checks only. No authorization to promote captures, change production or proceed to Retirement follows from this result.'
    verification = 'Four negative-control tests passed. The lane owner repeated the locked release full run with identical output digest. Both reviewers checked the supplied log independently. Retain 835 reviewed plus 27 superseded and 124 separately assessed. Of the 124, first repair the 31 diagnostics scripts. Adjudicate the lexical lookup interpretation for 27, conditional entry for eight, remaining partial assertions for 34, consumer and intrinsic contracts for 16 and charged depth sites for eight. Preserve originals and compare any future corrected views in all permitted orders.'


class ProductFinding(Component):
    scope = 'Separate lane-owner observation following the audit, outside its review verdict. No product changes. Reused the predicateverdict.gyld.py clean installed CPython 3.13 wheel environment with the same production code. Blocked imports of lark, garns.frontend, garns.values and garns.resolved_graph.adapter. Synthetic captured documents only.'
    method = 'For each CORRECT row of native/conformance/phase6/assessment.tsv read the one document at native/conformance/cases plus the case path. Use its exact file and text as in tests/test_switch_goldens.py test_forwarded_store_across_lines. Run snapshots with parse_document then check. For every projected alias separately call resolve_sources with one Test alias root then from_graph_json on its to_json. Compare diagnostic code, origin line and column and related count.'
    result = 'All 44 individual graph probes returned one diagnostic at the old site with the recorded code and zero related entries, live and imported. Library diagnostics included the same codes and positions but may carry owning scopes and other results. In 909 library notes name Test and A and omit the Args formal. In 935 request Test.B and Test.C together in both orders. Each root has a diagnostic, but the graph reports only one E_CONSTRAINT at 6.51 with no notes, including on reimport. The library reports one at that site with Test, B and C. The two actuals Wrong at 7.79 and Hidden at 7.119 are indistinguishable at the expansion.'
    impact = 'Confirmed presentation gap blocks accepting these observations under D-23 and PackDiagnostics. Preserve per-use argument origins and relevant notes before combining diagnostics. Test empty-list capture, scalar and forwarded errors, both orders, individual roots and import. Check 934 B separately. Inspect the producer and adapter boundaries before choosing an implementation. This finding does not establish the number of underlying defects.'


@model
class RelationshipRulesVerdict(Component):
    audit = use(Audit)
    finding = use(ProductFinding)
