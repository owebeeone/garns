"""Phase 5 candidate. Read ../plan.gyld.py Switch, ../phase4/verdict.gyld.py,
../phase1/inventory.gyld.py ParserQuestion and the current capture
requirements/application.gyld.py. Review evidence follows in verdict.gyld.py.
"""
from gyld import Component, model, use


class Authority(Component):
    scope = 'Owner directed Phase 5 implementation in GARNS, outstanding selected-analysis work, commits and review. Includes Rust syntax, engine, resolver and binding, Python integration, packaging, tests, tooling callers, Gyld evidence and GWZ metadata. External dependencies, actual database drivers and migration execution stay reference only. No push, merge or Phase 6 deletion.'
    ruling = 'Owner clarified during Phase 5 that callers supply source and receive standard GARNS documents. Rust is the sole parser. Remove supplied parsers, custom grammar, raw trees and engine selection from the API, CLI and environment. No migration aliases, special handling or fallback. This supersedes Phase 1 ParserQuestion and the tentative raw-tree alternative. No other parity waiver.'
    disposition = 'DRAFT implementation for dual Code and State review. Switch acceptance blocked. Retain historical evidence. No authorization to release from this record.'


class Routes(Component):
    syntax = 'Use garns.parse_document(source, filename="<input>") for garns.cst.v3. Existing parse command worker bounds execution. Build a combined GARNS wheel from the member root using maturin build --release --locked. The grammar and ABI are checked before source use. Build tooling for LALR table generation remains separate.'
    snapshots = 'The check and analyze commands call native snapshots and Python formats diagnostics and writes proposals. Trusted file inputs support optional content-addressed cache and import closure. from_documents accepts a path to v3 document mapping and the supplied logical entry. Verify structure, spans and grammar transitions on the supplied tokens without source text, file lookup or a second lexical pass. A digest header cannot establish source truth. resolve_garns loads the closure once.'
    graph = 'The selected walk retains world terms, then publishes from its own scheduler session. Reject pending and failed analysis before publication. Usage-only coverage failures need not suppress graph access. Existing typed graph importer and library and scalar routes remain. No new graph format or Python semantics in production routes.'
    selected = 'Added row guards, typed equality joins with complete right keys, filters, direct field projection, record construction, deployment references and external selectors. Track cycles across all view dependencies. Direct specialization captures may share the public primary name at that position. This does not admit a nested capture. Test with tests/test_native_switch.py, test_native_reopen.py, test_pack_syntax.py and test_native_selected.py.'


class Evidence(Component):
    corpus = 'tests/switch-goldens.tsv pins the exact source and outcome SHA256 per row at the Phase 4 evidence baseline fc73ccb6b3962bafe1400138cd132e6daae86570. Tests read original files or inline Rust literals from native/resolver/tests/scheduler_variadics.rs. The 22 matching oracle outcome files are identical bytewise. tests/test_switch_goldens.py compares production bytes and imported views against each fixed outcome, including root order and failure states. No fixture or expectation delta.'
    gaps = 'The producer still rejects rich selected bodies. Consumer tests show gaps in concepts, callable and validation expressions, list aliases, generic requirements, shared providers, naming attachments and origin offsets. Generated record types alone do not supply scheduler facts. Graph format changes need the existing one-format and migration checks. Preserve all failing acceptance cases until resolved.'
    limits = 'Simple predicates, record writes and deployment properties do not close general mutation semantics, inverse navigation, deployment overlays, proposal fingerprint compatibility, generic dependency transport or full report compatibility. No public contract narrowing authorized. The three scheduler_variadics GAP rows for source_cycles_and_limits_leave_a_reusable_session and written_module_families_auto_apply_but_captured_families_do_not retain their independent adjudication requirements. Passing the pinned corpus cannot settle them.'


@model
class SwitchResult(Component):
    authority = use(Authority)
    routes = use(Routes)
    evidence = use(Evidence)
