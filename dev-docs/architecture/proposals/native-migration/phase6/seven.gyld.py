"""Phase 6 | Remaining seven diagnostic investigations after acceptance18.gyld.py"""
from gyld import Component, model, use


class Findings(Component):
    boundary = """The owner requested recommendations on seven mutual rejection cases outside the 20 list controls. Replay line IDs use the acceptance18 digest. Compared both compilers against the original synthetic fixtures and one-change controls. These are recommendations only. No revised expectations, implementation authority or diagnostic ordering contract follow."""
    callable = """91. Revise with 92. Replace Unknown with true and pass 1 to the Integer predicate in supports. Python drops both errors. Rust retains E_ARGUMENT_KIND through (Forward[M]) but direct M.check passes. A valid control fails. Preserve E_NAME for the broken body and E_TEMPLATE_REQUIREMENT for an incompatible text argument. Fix forwarding before retiring this oracle."""
    cycle = """840. Improve navigation, retaining one diagnostic per cycle. Reversing the two declarations flips the sole related symbol. A three-module cycle reports the closing edge with only C related, losing B. Breaking the cycle passes. Preserve ordered links to all participating declarations without duplicating the headline. This concerns explanation, not acceptance."""
    naming = """1188 and 1205. Keep Rust behavior for the structured analysis route. Both codes survive at the same location in reverse order. The proposal exposes all six distinct unmapped paths listed by Python with object and value suggestions. Changing just the proposed header to accepted removes only E_RENAMER_PROPOSED. Preserve path access in consumer tests. Diagnostic-only users may lose path detail in the shorter text. Separate from 1228."""
    paths = """1342. Keep the structural path error before the key error. Both point to column 48. Using x in place of x[0] passes. For 1336 and 1343 recommend suppressing argument-kind diagnostics from prohibited application suffixes only. A[Integer] still fails the alias path check and S[0] still fails depends. Plain A and S pass. For A[0] the extra argument error is locally true but cannot be fixed into a legal application there. Retain the offending path anchor required by tests/test_static_path_admission.py, independent sibling errors and argument checking in valid application contexts. This is a diagnostic-quality recommendation, not a language rule."""
    impact = """Three keep, four revise. Only 91 demonstrated a false rejection in these controls. With provisional list recommendations the 141 calls divide into 63 keep and 78 revise. Revisit list locations and dependent fallback before freezing expectations. Neither count is a distinct implementation defect count."""


@model
class Seven(Component):
    findings = use(Findings)
