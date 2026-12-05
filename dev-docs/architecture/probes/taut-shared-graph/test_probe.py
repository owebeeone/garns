"""Bounded payload/API proof, not GARNS language or architecture acceptance."""
import json
import subprocess
import sys
import unittest
from access import Graph, messages

BIG = 1234567890123456789012345678901234567890


def observations(graph):
    return (tuple(n.id for n in graph.roots), tuple(
        (n.id, n.kind, n.name, n.boolean, n.integer,
         None if n.target is None else n.target.id, tuple(c.id for c in n.children))
        for n in graph.nodes))


class PayloadProbe(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.built = Graph.build()
        cls.text = cls.built.to_json()
        cls.imported = Graph.from_json(cls.text)
        cls.pure = Graph.from_json(cls.text, native_backend=False)

    def test_three_paths_match_consumer_contract(self):
        self.assertEqual(observations(self.built), observations(self.imported))
        self.assertEqual(observations(self.built), observations(self.pure))

    def test_exact_values(self):
        for graph in (self.built, self.imported, self.pure):
            self.assertIs(graph.node("false").boolean, False)
            self.assertEqual(graph.node("zero").integer, 0)
            self.assertEqual(graph.node("big").integer, BIG)

    def test_native_shared_storage(self):
        for graph in (self.built, self.imported):
            left, right = graph.node("left").target, graph.node("right").target
            self.assertEqual(left._raw.node_address(), right._raw.node_address())
            self.assertEqual(left._raw.payload_address(), graph._payload.payload_address())
            for _ in range(10000):
                self.assertEqual(graph.node("left").target._raw.node_address(), left._raw.node_address())

    def test_pure_shared_generated_storage(self):
        left, right = self.pure.node("left").target, self.pure.node("right").target
        self.assertIs(left._raw, right._raw)
        self.assertIs(left._raw, self.pure._payload.nodes[1])
        self.assertIsInstance(left._raw, messages.Node)

    def test_public_read_only_contract(self):
        for graph in (self.built, self.imported, self.pure):
            with self.assertRaises(AttributeError):
                graph.node("left").name = "changed"
            with self.assertRaises(AttributeError):
                graph.roots = ()
            with self.assertRaises(TypeError):
                graph.roots[0].children[0] = graph.node("type")

    def test_native_payload_not_exposed_as_mutable(self):
        with self.assertRaises(AttributeError):
            self.built._payload.node("left").name = "changed"
        node = self.built._payload.node("left")
        del_graph = Graph.build()
        surviving = del_graph.node("left").target
        del del_graph
        self.assertEqual(surviving.id, "type")
        self.assertEqual(node.name, "left")

    def test_raw_python_mutability_is_real_gap(self):
        graph = Graph.from_json(self.text, native_backend=False)
        graph._payload.nodes[0].name = "mutable"
        graph._payload.nodes[0].children.append("type")
        self.assertEqual(graph.roots[0].name, "mutable")
        self.assertEqual(graph.roots[0].children[-1].id, "type")

    def test_dangling_reference_rejected(self):
        data = json.loads(self.text)
        data["nodes"][2]["target"] = "missing"
        for backend in (True, False):
            with self.assertRaisesRegex(ValueError, "dangling"):
                Graph.from_json(json.dumps(data), native_backend=backend)

    def test_version_mismatch_rejected(self):
        data = json.loads(self.text)
        data["version"] = "2"
        for backend in (True, False):
            with self.assertRaisesRegex(ValueError, "version"):
                Graph.from_json(json.dumps(data), native_backend=backend)

    def test_duplicate_identity_rejected(self):
        data = json.loads(self.text)
        data["nodes"][1]["id"] = "root"
        for backend in (True, False):
            with self.assertRaisesRegex(ValueError, "duplicate"):
                Graph.from_json(json.dumps(data), native_backend=backend)

    def test_json_roundtrip_is_stable(self):
        self.assertEqual(self.text, self.imported.to_json())
        self.assertEqual(self.text, self.pure.to_json())

    def test_pure_path_never_loads_native_extension(self):
        code = "from access import Graph; import sys; g=Graph.from_json(sys.stdin.read(), native_backend=False); assert len(g.nodes)==7; assert '_taut_shared_graph_probe' not in sys.modules"
        subprocess.run([sys.executable, "-c", code], input=self.text, text=True, check=True)

    def test_generated_python_is_not_drop_in_yidl_freezable(self):
        from yidl_dataclass import dataclass
        with self.assertRaisesRegex(Exception, "manual __slots__ is unsupported"):
            dataclass(messages.Node, freezable=True)


if __name__ == "__main__":
    unittest.main(verbosity=2)
