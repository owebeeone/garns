"""Migration 3 • library checking candidate. Read ../plan.gyld.py Library,
../phase1/inventory.gyld.py and ../phase2/verdict.gyld.py. Acceptance is separate.
"""
from gyld import Component, model, use


class Boundary(Component):
    authority = 'Owner requested Phase 3 implementation, native reopen P3, local commit and review. Inputs GWZ 342d383cdb2b4f5284038ea345748a0e8bfd9db8 and GARNS 0457fdd2a4eaf42442116672c5729eaf3d9dca53. GARNS native checks and integration, tests, these records and managed pins only. Keep dependencies and drivers read-only. No application selection migration, public switch, removal, deployment or SQL work. Apply current/capture/purpose/outcomes and current/capture/requirements/application. No implementation authority from Draft Architecture One.'
    route = 'The existing library graph discovers publishable roots and can stop at an unsupported root. Check declaration and bound member jobs in one native session over the Phase 2 snapshot instead. Explicit loading follows trusted file imports. The opt-in python -m garns.library PATH [--require-complete] renders JSON and diagnostic lines. The supported garns check and selected APIs stay in place until their gates. The snapshot report is provisional. IDs are local to one result.'
    status = 'Failed checks exit 1. Input failures exit 2. With no errors, unresolved obligations pass but remain incomplete and exit 3 with E_INCOMPLETE in strict mode or 0 otherwise. Retain generic obligations alongside successful uses. Coverage counts declaration visits including applied contexts. It does not measure source token coverage.'


class Evidence(Component):
    setup = 'Use ../phase1/inventory.gyld.py Reproduction setup and extension. Run python -B -S -m unittest discover -s tests -p test_library_check.py with the extension on PYTHONPATH. All ten original methods passed. See Phase3-RemPlan.md and verdict for further probes. Also run discovery for test_native_reopen.py. From native run cargo test --locked --offline --release -p garns_resolver -p garns_engine --tests --no-fail-fast. Final regression tallies belong in the verdict.'
    checks = 'tests/test_library_check.py covers unused errors at columns 31 and 57 with owner sites, missing paths and imports, visibility in both orders, generic multi-hop list substitution to Text and Integer, cycles and overrides, kinds, default admission, exact literals, concepts, constraints, duplicate specialization without use, orphan renamer, row keys, distinct creation and shared alias identities, partial obligations and CLI exits. tests/analysis_fixtures/main.garns reproduces the two historical E_WORLD_INCOMPLETE sites and related declarations. Selected analysis remains separate.'
    reopen = 'tests/test_native_reopen.py replaces both logical filenames with named pipes in an isolated temporary cwd. Positive control native JSON reads produced eight connections. Repeated loaded resolution, success transport and check produced zero. POSIX blocking opens only. Keep the existing Python traps and later loaded-document tests for other routes. Metadata, nonblocking opens and Windows remain outside this detector.'
    replay = 'All 831 confirmed scripts passed native/conformance/phase6/review.py --replay using a temporary candidate copy and the Phase 1 archived include workaround. No refresh. Of 155 GAP including 27 superseded, route 20 resolved_graph, 5 direct rules, 4 rules, 1 oneof, 5 library_entry to graph transport review, 14 application_graph to selected review, 21 scheduler_components to both creation and selected review. Keep the other 82 non-variadic entries open for library compatibility review including admission, retained concepts, support and templates. None count as confirmations. Preserve all source hashes and per-case reasons in reviews.tsv.'


class IndependentCases(Component):
    limits = 'Row 884. From the uncharged RHS of A at depth five, the five cold alias bodies B through F consume the allowance. Entering G from F at 1:132 would be the sixth. The same-site reference adapters add zero per native/engine/src/catalogue.rs Request and cost. Checking B independently also reaches the limit at 152. Good resolves to Integer in that session. This is a derivation from current charging rules, subject to review against DepthPolicy.'
    forwarding = 'Rows 886 and 887. Final D-23(b) in history/2026-11-03-pre-gyld/RustResolver-DecisionRequests.md operator decisions supersedes the initial recommendation. With A first and separately F first, A B E F agree and C differs. D captures unapplied M. The library diagnoses E_ARGUMENT_KIND at the originating M 1:348. Proposed related order is Test and D, receiving X, actual M, capture Xs, forwarding bracket at 219. Warm via a preceding importing file without moving source positions. Keep the old bracket-only captures unchanged. Projection currently handles the unambiguous single-pack direct member shape. Multi-hop and multiple-element provenance remain open.'
    packs = 'Rows 874 and 885. Both Count cases reach Integer. Unequal zip at 134, invalid indices at 202, 245 and 277, unresolved Missing at 511. The independent library tests assert these results without Python evaluation.'


class ReviewLimits(Component):
    compatibility = 'tests/composition_fixtures/application.garns gives E_DUPLICATE at 5:34 and 6:34 instead of Python success. AddressBook exposes public Id and both selected bodies capture Id. Existing Rust winner rejects the collision. See historical Phase0-Log section 5 Rule 3 and D-8. Preserve Rust behavior for review. Confirm whether same-name pattern capture counts as declaring a member before accepting a compatibility exception.'
    remediation = 'Phase3-RemPlan.md maps initial findings and regression tests. Code and State independently found lost transitive protected access. Recheck original counterexamples and all four new library methods, including pending bases and bound record fields. The FIFO parent now waits for each control reader to close. Earlier count of eight was one observation vulnerable to double counting.'
    coverage = 'This candidate walks the whole linked library but does not establish universal parity. Query coverage is simple selections. Key checks now follow field paths and require scalar collection keys. Complex rule bodies, inherited storage, nested contracts, expression contexts and full relationship coverage still need negative probes. No completeness claim beyond tested forms. No performance claim. Any false success or unexplained gate difference blocks advancement under ../plan.gyld.py Review.'


@model
class LibraryResult(Component):
    scope = use(Boundary)
    checks = use(Evidence)
    gaps = use(IndependentCases)
    review = use(ReviewLimits)
