from draft_concepts import DesignAnalysis, InProposal, Cites
from draft_proposal import DraftArchitectureOne, OwnerClarification
class NativeParserDependency(DesignAnalysis):
    'Explicit native parser/CST dependency'
    mechanism = 'Syntax wraps the existing native Rust parser and canonical grammar/CST contract, or validates already supplied syntax. Parser reuse is a named input dependency, not reuse of evaluator implementation. No new grammar/parser project or Python semantic interpreter is assumed.'
    limits = 'Exact crate/version and syntax-decoder boundary remain to select; invalid input/depth errors retain required contracts.'
    status = 'concrete draft candidate; not owner approval of architecture'
    inproposal = InProposal[DraftArchitectureOne]
    cites = Cites[OwnerClarification]
    inspected_current_boundary = 'root native/syntax returns an owned Value; resolver borrows &Value; native/parser value_dict constructs PyDict/PyList copies. This observation does not change parser code.'
    boundary_correction_candidate = 'reuse grammar/parser computation behind Syntax, but expose an immutable native result wrapper to required Python access; do not inherit mutable serialization as the primary interface'
