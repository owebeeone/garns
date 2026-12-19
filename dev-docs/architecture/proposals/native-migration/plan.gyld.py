"""Rust language ownership • six proposed gates, 19 December 2026.

Read Mandate and Review first. Numbered gates depend on their predecessors.
The architecture index is ../../README.md. All evidence paths below are
relative to the GARNS member unless qualified otherwise.
"""
from gyld import Component, model, use


class Mandate(Component):
    """Owner migration brief, 19 December. This draft grants no implementation authority."""
    outcome = 'For performance, Rust alone parses, resolves, checks and evaluates GARNS. Keep Python as a thin public API for integration, file handling, formatting and generation of output, configuration and SQL from checked facts. Remove every Python language implementation, including checking hidden in consumers. Never port variadics to Python.'
    scope = 'Only record, review and commit the plan and evidence here, with GWZ-managed locks. Future work needs separate authorization within GARNS. External dependencies, drivers and migration execution stay reference-only. No full SQL backend. No change to language policy, earlier decisions or Draft Architecture One status.'
    authority = 'Apply both outcomes in ../../current/capture/purpose/outcomes.gyld.py and all nine requirements in ../../current/capture/requirements/application.gyld.py. Preserve grammar.lark as syntax authority. These gates propose evidence for the owner brief. Escalate conflicts and uncovered behavior for a ruling.'
    observation = 'At GARNS 38171d24768d2e276778b137a69363b2a0325664, garns/frontend/analysis.py analyze_resolved constructs Resolver and rejects pack syntax. garns/resolved_graph/adapter.py from_documents delegates there. native/parser/src/resolved_graph.rs exposes resolve_library_sources and resolve_application_sources for supported subsets. Probe those paths first. Their existence proves neither coverage nor end-to-end speed.'


class Review(Component):
    """Proposed review at every numbered exit, including the deletion decision."""
    evidence = 'Pin input and candidate revisions, synthetic cases, commands, expected and observed results, timings where applicable, omissions and per-case dispositions. Carry forward all applicable checks. Require every specified assertion to pass with no unexplained differences or unreviewed exclusions. Preserve historical evidence separately.'
    gate = 'Run review-loop on the exact candidate and original authority with independent blind Consistency and Safety reviews for plans or Code and State for implementation. Include Surface at interface freezes. File reports and verdict ledger. Require both GO, zero open P0 through P2 and recorded P3 follow-ups before advancing. Recheck merged corrections with originating axes under the two-round limit. Stop unresolved work for owner decision. Review cannot authorize the next phase.'


class Inventory(Component):
    """1 • Establish what must survive and how to measure it."""
    routes = 'Trace CLI, API, packaging and indirect imports from syntax loading through checks, analysis, graph construction and readers to reports, naming, reference coverage, renamer and output consumers. For every production route record Python responsibility, Rust equivalent or missing fact, test ID, expected observable behavior and phase for closing each gap. Reconcile static inventory with exercised calls and flag unexercised paths.'
    baseline = 'Pin reviewed synthetic pre-variadic Python behavior as historical evidence only. Separate approved corrections with ruling and before/after expectations. Derive variadic success and failure independently from language decisions and native cases. Compare diagnostics including code, order, positions and related origins, exit codes, selected values, identity and sharing. Never bless current output by regeneration.'
    gaps = 'Track native/conformance/phase6/reviews.tsv scheduler_variadics GAP rows individually. Row 884 needs independent depth-charge evidence for the failure edge and successful reuse. Rows 886 and 887 need separate A-first and F-first checks of captured-family rejection, originating M and related notes instead of the forwarding location. Record each unresolved item with owner question. Require independent reviewed expectations and passing runs before claiming affected parity or switching.'
    cost = 'Pin machine, build, inputs, sample counts and noise policy. Record raw cold-process and repeated in-process times and medians through parse, checking, conversion and real output, with stage breakdown. Compare like workloads and report native-only cases separately. Agree measurable improvement and regression limits before candidate comparisons. Retain all original growth, order and timing checks from ../resolver-execution/compact/result.gyld.py across 102 pairs.'
    exit = 'Review a complete route matrix, pinned expectations with explicit gaps and reproducible baseline runs. Assign every gap a closure gate. No inference of parity from counts.'


class Slice(Component):
    """2 • First working milestone and estimate of remaining work."""
    path = 'Use a synthetic entry importing two related records with fields, a constraint and a variadic option. Parse once in Rust, resolve and check a selected target. Inspect live facts, serialize and import the graph and use the real Python consumer to emit the expected configuration with Python parser and semantics blocked. Match fields, identities, relationships, constraint and option across both views.'
    failures = 'Break the reference and separately duplicate an option. Assert the expected diagnostic, span and failure status with no configuration published. Repeat from validated loaded CST snapshots with source access and parsing trapped, including native failure. Reject any reopen, reparse or fallback.'
    exit = 'Require the slice to pass. Inventory facts missing from the wider matrix and estimate remaining work by consumer with uncertainties. Review a complete Rust result model mapping every required fact to its producing operation, session, identity, provenance, pending or failure state and consumer before expansion. Leave representation choices open until that review.'


class Library(Component):
    """3 • Check the whole library in Rust."""
    cases = 'Run positive and negative cases for imports, visibility, inheritance, types, values, templates, packs, concepts, requirements and creation. Include unused invalid definitions and independent variadic cases. Alternate authorized and private callers in both cache orders. Neither success nor failure may leak across callers.'
    exit = 'Match the inventory for every library case, including unused-definition errors. Verify pending generics retain symbolic dependencies. Assert passed, complete, coverage and obligations separately in reports and CLI exits with and without require-complete. A permissible partial pass must fail strict completion.'


class Targets(Component):
    """4 • Analyze selected roots in Rust."""
    work = 'Select mainBuild and mainDeployment in the entry. Rust computes worlds, components, creation, resources, relationships, reference coverage, naming, renamer proposals and diagnostics. Python only renders or writes these results.'
    exit = 'Compare both targets and each alone against fixed reports and outputs. Pair the same unrelated invalid definition with whole-library rejection and unaffected selected analysis. Check missing and wrong-kind targets, incomplete worlds and failed dependencies against contract-specific status, coverage, diagnostics and exits. Never invent a world or publish failed work as complete.'


class Switch(Component):
    """5 • Switch production together and prove parity before deletion."""
    ownership = 'Route parse (syntax only), check, analyze, resolve_garns and from_documents to native operations. Load once for resolve_garns. Consume validated snapshots directly for from_documents. Publish semantic results from the same Rust scheduler session with actual owners, use and binding origins, query roots, requirements and attachments. Graph readers validate structure before exposing native views, without claiming source truth or re-evaluating. Reject other versions before linking. Keep one current format and no downgrade.'
    fidelity = 'Test public signatures, exceptions, report and CLI contracts, ordering, identity, sharing, constraints, origins, pending applications, symbolic inputs and bindings and dependent declarations. Preserve root, library and scalar outcomes. Distinguish literal observations from semantic constant identity. Round-trip exact numbers including huge integers as decimal strings in typed graph payloads and arbitrary_precision JSON numbers in reports.'
    corpus = 'Account for all 22 GoldenProduct fixtures against current evidence. Locate and pin each original program and outcome first. Compare actual production current-format output, imported graph and consumer results individually. Document every delta with contract evidence and review any semantic correction. Missing evidence blocks sign-off. No parallel legacy corpus or compatibility route.'
    exit = 'From a clean installation run the entire route matrix with Python parser and semantics blocked, including indirect and lazy accesses, output generation, malformed imports and loaded-CST failure traps. Test absent and incompatible native builds for actionable installation errors with no fallback. Require closed parity gaps, matching outputs, performance limits and scaling checks before deletion.'


class Retirement(Component):
    """6 • Remove obsolete code and keep the boundary enforceable."""
    removal = 'Only after the switch gate, replace tests dependent on Python semantics with fixed reviewed expectations and Rust and public contract tests. Delete Python resolver, evaluator, checking helpers, parser and fallback paths, obsolete adapters and dependencies proven unused. Preserve formatting, file handling and generation. Update setup and usage documentation.'
    exit = 'Audit sources and installed artifacts against the inventory. Automate import and source boundary checks plus end-to-end negative traps. Demonstrate detection with deliberately reintroduced parser and semantic calls in test copies. Require zero remaining Python language paths. Repeat clean install, failure, corpus, performance, scaling and output gates after deletion and publish before/after measurements with the verdict.'


@model
class NativeMigration(Component):
    mandate = use(Mandate)
    review = use(Review)
    phase_one = use(Inventory)
    phase_two = use(Slice)
    phase_three = use(Library)
    phase_four = use(Targets)
    phase_five = use(Switch)
    phase_six = use(Retirement)
