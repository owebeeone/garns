"""Pin current production sources, outcomes and Python import observations."""
import hashlib
import json
from pathlib import Path
import re
import unittest

from garns.resolved_graph import from_graph_json, resolve_sources
from garns._snapshot import snapshots
from garns.native_parser import parse_document

HERE = Path(__file__).resolve().parent
RUST = HERE.parent / 'native/resolver/tests'
DATA = RUST / 'data'


def programs():
    # Inline fixtures stay in their original Rust test, with no copied corpus.
    inline = (RUST / 'scheduler_variadics.rs').read_text()
    bodies = {}
    for call in inline.split('graph_golden::check(')[1:]:
        literal = call.lstrip().splitlines()[0].rstrip(',')
        if literal.startswith('"'):
            name = re.search(r'"(templates/[^"]+\.resolved\.garns\.json)"', call)[1]
            bodies[name] = json.loads(literal)
    for fixture in sorted(DATA.rglob('*.resolved.garns.json')):
        name = fixture.relative_to(DATA).as_posix()
        path = DATA / name.replace('.resolved.garns.json', '.garns')
        source = path.read_text() if path.exists() else bodies[name]
        yield name, source, fixture.read_text()


def pins():
    def digest(s):
        return hashlib.sha256(s.encode()).hexdigest()
    return ''.join(f'{name}\t{digest(source)}\t{digest(text)}\n'
                   for name, source, text in programs())


def with_offsets(text, source):
    """Derive the one additive application delta from pinned source coordinates."""
    document = json.loads(text)
    lines = source.splitlines(keepends=True)
    for node in document["nodes"].values():
        at = node.get("origin")
        if at and at["line"] > 1:
            at["start"] = sum(map(len, lines[:at["line"] - 1])) + at["column"] - 1
    return json.dumps(document, ensure_ascii=False, sort_keys=True, indent=2) + "\n"


class GoldenProduct(unittest.TestCase):
    def test_programs_outcomes_and_graph_views(self):
        self.assertEqual(pins(), (HERE / 'switch-goldens.tsv').read_text())
        self.assertEqual(len(list(programs())), 22)
        for name, source, text in programs():
            with self.subTest(name=name):
                expected = json.loads(text)
                roots = expected['roots']
                file = 'main.garns'
                if roots[0]['role'] == 'world':
                    doc = parse_document(source, file)
                    live = snapshots({file: doc}).checked_graph(file)
                else:
                    requests = [(file, r['selector']) for r in roots]
                    live = resolve_sources({file: source}, requests, max_depth=4096)
                for graph in (live, from_graph_json(text)):
                    current = (with_offsets(text, source)
                               if graph is live and name == "resolved_graph/application.resolved.garns.json"
                               else text)
                    self.assertEqual(graph.to_json(), current)
                    self.assertEqual(from_graph_json(current).to_json(), current)
                    self.assertEqual(graph.state, expected['state'])
                    self.assertEqual(len(graph.roots()), len(roots))
                    for root, record in zip(graph.roots(), roots):
                        self.assertEqual(root.state, record['state'])
                        self.assertEqual(root.role, record['role'])
                        self.assertEqual(root.selector, tuple(record['selector']))
                        self.assertEqual(len(root.diagnostics), len(record['diagnostics']))
                        if record['node'] is None:
                            self.assertIsNone(root.declaration)
                        else:
                            node = expected['nodes'][record['node']['ref']]
                            self.assertEqual(root.declaration.name, node['name'])
                    if name == 'templates/peeling.resolved.garns.json':
                        a, b = (root.declaration for root in graph.roots())
                        self.assertNotEqual(a.identity, b.identity)
                        self.assertEqual(a.alias_target.identity, b.alias_target.identity)
