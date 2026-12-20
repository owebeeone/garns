"""Phase 5 exit reconciliation under ../plan.gyld.py Review, Switch and Retirement.
Read verdict.gyld.py, publication/verdict.gyld.py, publication/literal/verdict.gyld.py,
variadic/verdict.gyld.py and variadic/lexical/verdict.gyld.py in chronological order.
"""
from gyld import Component, model, use


class Decision(Component):
    status = 'HOLD at GARNS e29867a27380f5cfab9e9e2d5cd284c20a0407f9. Owner requested Retirement once Switch passes, without waiving any gates or authorizing broader redesign. No Phase 6 edits. Focused reviews only adjudicate their named changes. There is no dual GO for the complete Switch on this revision.'
    progress = 'Rust-only routing and native installation errors have focused coverage. Historical query and consumer reproductions passed in publication, including 31 error rows across 27 methods and matching SQL. The missing literal importer blocker subsequently closed. All 22 historical graph fixtures remain pinned, with the multiline offset and D-23 provenance adjustments confined to live expectations. See variadic/lexical/verdict.gyld.py for the current candidate and test scope.'
    coverage = 'The passing blocked-import subset and historical harness are partial. The latter omitted Python fixture setup and an identity prelude. Reconcile the full route matrix against ../phase1/routes.tsv, including indirect and lazy reads, outputs, malformed imports and installation failures. Retain the old tests until equivalent reviewed public expectations are in place. No claim that every semantic or diagnostic result matches.'


class Findings(Component):
    reproduction = 'Using the clean wheel and ROOT and ROWS from tests/test_graph_publication.py, set src = "world App {" + ROWS + "record Child {parent:identity[Rows]}}" + ROOT. Set doc = snapshots({"a": parse_document(src, "a")}). On that same document set doc.analyze("a") completes with one relationship, then doc.resolve("a") raises E_GRAPH_UNSUPPORTED for contextual declaration kind. Add inverse children deletion cascade and the failure instead names selected field form. Text succeeds with zero relationships. Repeated with the component form in test_native_selected.py test_relationship_and_attachments.'
    impact = 'Confirmed blocker. Graph consumers cannot read relationships already present in checked analysis. See native/resolver/src/resolved_graph/build.rs at 822 and build/application.rs at 667. Next scoped work should publish checked identity targets and inverse and deletion properties, preserving ownership and validating live, imported and consumer results against independent expectations. No backend or parser changes implied.'
    open = 'Separate evidence gaps from confirmed failures. Carry forward runtime predicates, mutation semantics, inverse navigation, deployment overlays, mapping compatibility, proposal fingerprints, generic and dependent bindings, diagnostics and output parity from publication/verdict.gyld.py. Investigate its literal follow-up on raw tab decoding before claiming output parity. No authorization inferred.'
    scheduler = 'The variadic overlay covers rows 884, 886 and 887. Of the 152 remaining GAP rows in native/conformance/phase6/reviews.tsv, 27 are superseded. The other 125 need individual disposition against applicable rules and scope, not automatic classification as 125 product failures. Historical captures stay unchanged.'


class Performance(Component):
    evidence = 'Publication Performance records historical versus native check medians in ms of 1152.705 versus 81.282 cold and 244.602 versus 1.306 repeated after controlled rerun. Analysis measured 1153.279 versus 82.444 and 252.435 versus 1.432. Report coverage differs. At size 256 resolver peel took 15.790 versus 147.415 and x14_projected 43.092 versus 197.026. These comparisons predate the current projection changes.'
    gate = 'Prior builds passed the 102-pair growth registry and 1224 order checks. No inference of exact-candidate parity or cross-host verification. Phase 1 proposed at least 20 percent faster per matched end-to-end workload and mode with no other matched regression and a 10 percent noise rule. No approval of numeric limits located. Agree limits and the disposition of resolver-only slowdowns before final comparison. Repeat matched measurements including parse, conversion and output and retained growth, order and timing checks on the settled Switch. Require independent Code and State approval before retirement.'


@model
class SwitchCheckpoint(Component):
    decision = use(Decision)
    findings = use(Findings)
    performance = use(Performance)
