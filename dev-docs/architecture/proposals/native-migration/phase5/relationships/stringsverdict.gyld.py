"""Selected string producer follow-up to strings.gyld.py. See both Strings-Review reports."""
from gyld import Component, model, use


class Resolution(Component):
    status = 'Focused GO on GARNS 1a2744e9baa5d0d9f9337f4c792cb617c8905d5a, GWZ 0d8ce5fe796993086d24897560f2e80a7d2eeb7c. Both peer-blind reviewers approved on the first round with zero findings. 101 tests per reviewer. No known escapes. This closes the raw-tab producer observation only.'
    verification = '1140 Python unit tests, 569 Rust engine and resolver release tests, 835 reviewed conformance cases passed. Clean CPython 3.13.12 installation of macOS arm64 wheel SHA256 567c516e32131687f353b19535ad73d3f6aa3588770634827e374471d647ff82 passed 158 blocked-import tests plus 27 library, records, diagnostics and renamer tests. Both previous 31-row probes passed. PostgreSQL still excludes decoded NUL. See Switch-Routes.tsv for the broader checkpoint on this product, including derived-scalar and report differences.'


@model
class RelationshipStringsverdict(Component):
    resolution = use(Resolution)
