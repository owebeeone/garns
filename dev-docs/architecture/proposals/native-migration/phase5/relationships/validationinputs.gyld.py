"""Phase 5 | ValidationInputs"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """DRAFT. Owner-authorized existing-rule correction under constantplan.gyld.py step 2 after externaltypesverdict.gyld.py at GARNS 7cfba65 GWZ 1744002. GARNS Rust runtime validation, selected and whole-library traversal, slot usage, tests and review records. Preserve parser, captures, external applications, dependencies, SQL and numeric policy."""
    contract = """For validation input membership against zero-argument context methods returning list, resolve host, method and element type in their checked frames and retain callable usage without executing. Check arguments, name, list constructor, element compatibility and deferred inputs. Preserve existing direct Boolean callback handling. Resolve dotted input fields through normal member checking. A failed runtime requirement must not also reach constant evaluation. Exercise selected and unused declarations, reversed bindings, malformed members, duplicate reads, reference attribution and projection graph round trips in tests/test_validation_inputs.py."""
    limits = """Baseline 1140 errors. Expect all 70 validation input rows off constant evaluation. Resolve 58 host membership rows and the compatible pair of projection rows. Keep eight numeric-special and two Float64 projection errors open for numeric policy and qualified enum work. Numeric diagnostics are rerouted only. No new coercion or promise of accepting arbitrary callback expressions. Context declarations still lack selected graph transport. No Phase 5 exit. See validationinputsverdict.gyld.py."""


@model
class ValidationInputs(Component):
    ledger = use(Ledger)
