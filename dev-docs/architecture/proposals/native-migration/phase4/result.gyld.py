"""Migration 4. Read ../plan.gyld.py Targets, ../phase1/inventory.gyld.py,
../phase3/result.gyld.py and ../phase3/bindings/verdict.gyld.py Followup.
"""
from gyld import Component, model, use


class Authority(Component):
    direction = 'Owner requested Phase 4, both remaining generic-base limitations, commit and review before advancing. See architecture current/capture/requirements/application.gyld.py and purpose/outcomes.gyld.py NativeCompletion. Code and State review required for proposal output and failure containment.'
    scope = 'Rust selected checks, generic bases, native parser bridge, opt-in writer, synthetic tests and evidence. Reuse workspace locked sha2 for naming digests. No external dependency edits, SQL backend, driver or migration execution. No Phase 5 switch, graph format change, push or merge.'
    generic = 'Previously E_BASE and E_NAME for open Base[U] through a parameterized alias and Outer[U].Mid. Preserve unresolved member and base as dependent obligations. Ordinary library checks can pass and strict checks exit 3. Bound requests resolve against actual bodies including missing and inaccessible members.'


class Selected(Component):
    session = 'Use parse_application_documents or load_library_documents and snapshot.analyze(entry, max_depth=128). Reuse loaded CST and one Rust session. Discover mainBuild and mainDeployment in the chosen entry. Share consumer selection with the existing graph producer whose publication limits remain unchanged.'
    walk = 'Separate target walks retain usage isolation across shared worlds. Visit reachable owners under selected environments, reusing library validation. Preserve distinct creation paths, shared and supplied components, inherited deployment configuration, relationships, row contracts, required slots, executable edges and naming attachments. Unused definitions remain a library concern.'
    status = 'Semantic failure blocks usage coverage and proposals. Valid analysis with missing usage has complete true, coverage_complete false and exit 1. Warnings alone permit success. Pending-only exit 3. Input or setup error exit 2. Naming reconciliation follows coverage and may report review-required mappings on a valid graph.'
    output = 'python -m garns.selected [entry] emits native JSON and diagnostic lines. Explicit --write-renamer-proposals uses the existing Python no-clobber writer with all loaded paths. Preserve accepted anchors and stale entries. Never claim verified baselines or lowering.'


class Evidence(Component):
    tests = 'tests/test_native_selected.py fixes expected paths, targets, access sets, types, exit codes and naming output. Includes independent targets, shared worlds, imported selection, unused errors, invalid dependencies, both generic bases and retries. Compare tests/analysis_fixtures/main.garns as in Phase 1.'
    limits = 'Opt-in report. Session-local identifiers, new proposal fingerprints and report layout require Phase 5 compatibility review. Coverage includes direct selections, simple projections, direct calls and identity removal. General joins, runtime expressions and mutations, inverse navigation and full deployment configuration remain incomplete. Unsupported selected work must not be represented as verified.'
    decision = 'Keep Phase 5 closed pending review disposition and compatibility decisions. No implicit approval from a test count or a Gyld structural capture.'


@model
class TargetResult(Component):
    authority = use(Authority)
    selected = use(Selected)
    evidence = use(Evidence)
