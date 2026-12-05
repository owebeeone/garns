"""Bounded feasibility evidence, not approval of Draft Architecture One."""
from gyld import Component, Relation, OneOrMore, role, model, use

class Subject(Component):
    """An explicitly qualified probe assertion."""

class Cites(Relation):
    """Evidence or scope provenance, not an approval edge."""
    targets = role(Subject, cardinality=OneOrMore)

class Scope(Subject):
    """Owner authorised a synthetic installed-Taut payload and Python access probe."""
    authority = 'probe only; no production, dependency, draft architecture, release or reuse approval'
    changed = 'this probe directory only; generated evidence and standalone Cargo package'
    reference_only = 'installed compiler/runtime, PyO3 cache, Gyld source, existing YIDL runtime'
    exclusions = 'no Python evaluator, private schemas, extra reviewers, production changes or installation'

class ToolEvidence(Subject):
    """Versions actually used on 3 November 2026."""
    compiler = 'PATH tautc 0.11.1; parent performed separately authorised upgrade from 0.10.0'
    compiler_python = '/Users/owebeeone/.local/share/uv/tools/taut-proto/bin/python; Python 3.12.12'
    probe_python = '/tmp/garns-graph-bindings-venv/bin/python; Python 3.14.3'
    runtime = 'vendored generated Taut Python foundation; PyO3 0.27.2; Cargo 1.96.0'
    optional_tools = 'maturin 1.16.0 installed but unused; yidl-dataclass 0.1.0.dev0 assessed'
    model_assignment = 'inherited and unverified; no model identifier or reasoning setting asserted'
    cites = Cites[Scope]

class NativePayloadEvidence(Subject):
    """One generated Rust Graph, one derived ID index, Arc-retaining frozen Python handles."""
    files = 'graph.taut.py; generated/rust/api.rs; src/native.rs; src/lib.rs'
    storage = 'Store owns generated Graph directly; Graph owns Vec<Node>; references are string IDs'
    publication = 'move completed Graph into private Store then Arc; no mutable API or interior mutability'
    sharing = 'two aliases target identical generated Node address; 10000 repeated target lookups per native path preserve address'
    lifecycle = 'Python Node retains Arc owner after Graph wrapper drops; no Rust graph payload clone per wrapper'
    allocations = 'wrappers and Python scalar results allocate; derived index copies ID keys; those are not second semantic payloads'
    locks = 'no Mutex, RwLock, atomics for payload mutation or graph locks; Arc reference counts are shared ownership'
    cites = Cites[ToolEvidence]

class JsonEvidence(Subject):
    """Native construction, Rust JSON import and pure Python JSON import agree on consumer observations."""
    mechanism = 'Taut Python JSON-to-CBOR codec -> generated Rust Graph::decode; inverse for export'
    limitation = 'generated Rust API supplies CBOR methods, not generated Rust JSON methods; this proves Python-accessible JSON, not standalone Rust JSON'
    pure_path = 'Taut JSON decoder -> generated Python Graph and Node messages -> derived index and read-only facade'
    transient_data = 'codec dictionaries, CBOR values/bytes and asdict export are temporary wire conversion allocations, not a retained second graph'
    semantics = 'JSON import performs reference/version validation, never resolution or semantic evaluation'
    numbers = 'false, zero, and exact 40-digit integer preserved; graph arbitrary integer payload intentionally uses decimal text'
    profile = 'Taut canonical JSON uses string for INT version too; no unknown-field preservation claimed for JSON'
    cites = Cites[NativePayloadEvidence]

class PythonGap(Subject):
    """Confirmed raw-generated API and immutability gaps; not hidden by facade."""
    raw_types = 'generated Python messages are mutable slotted stdlib dataclasses; generated Rust fields are public mutable during construction'
    raw_api = 'same schema field names/types conceptually; neither generation automatically supplies graph ID navigation or consumer views'
    facade = 'access.py provides node, roots, nodes, id/kind/name, target, children, boolean, integer and JSON operations over either payload'
    public_view = 'normal view assignment/deletion rejected; returned navigation sequences are tuples'
    remaining_mutability = 'pure Python facade protects public API only: private raw payload remains mutable; nested list mutation test explicitly succeeds'
    yidl_trial = 'dataclass(generated Node, freezable=True) raises DataclassDefinitionError: manual __slots__ is unsupported'
    interpretation = 'not a limitation of YIDL freezing itself; existing generated output is not a drop-in YIDL freezable class'
    cites = Cites[JsonEvidence]

class AcceptanceEvidence(Subject):
    """13 bounded tests pass; test_probe.py and receipt.json contain execution evidence."""
    checks = 'three-path API equivalence; false/zero/large integer; target sharing; owner lifetime; public read-only views; explicit Python mutation gap'
    negative_cases = 'dangling reference, duplicate ID and unsupported version rejected by native and pure paths'
    independent_path = 'pure Python JSON load checked in fresh subprocess without loading native extension'
    limits = '7 nodes only; repeated-wrapper identity checks are not a whole-pipeline complexity benchmark; no GARNS semantic completeness proof'
    cites = Cites[NativePayloadEvidence, JsonEvidence, PythonGap]

class Possibilities(Subject):
    """Unselected follow-up options, requiring design decision rather than implicit implementation."""
    python_freeze = 'retain private generated records behind facade, or explicitly design generator-supported deep freezing/YIDL integration'
    rust_json = 'use proven Python-access JSON bridge, or separately evaluate direct Rust JSON codec if standalone Rust JSON is required'
    cites = Cites[PythonGap]

class Analysis(Subject):
    """Recommendation from this small probe, not an owner decision."""
    recommendation = 'use generated records as candidate canonical resolved payload plus indexes and thin handles; avoid a parallel semantic graph merely for serialization'
    confidence = 'high for bounded native payload-sharing feasibility; conditional for pure Python immutable parity; unproven for full language graph'
    boundary = 'do not claim raw generated API parity or deep immutable Python storage; resolve freeze policy before choosing production representation'
    cites = Cites[AcceptanceEvidence, Possibilities]

@model
class TautSharedGraphProbe(Component):
    scope = use(Scope)
    tools = use(ToolEvidence)
    native = use(NativePayloadEvidence)
    json = use(JsonEvidence)
    gaps = use(PythonGap)
    evidence = use(AcceptanceEvidence)
    possibilities = use(Possibilities)
    analysis = use(Analysis)
