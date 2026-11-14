"""Synthetic native graph publication and fixed portable expression contract."""
import json
from decimal import Decimal
import unittest

from garns.resolved_graph import api
from garns.resolved_graph.native import from_graph_json, resolve_application_sources


def _ref(number):
    return {"ref": f"n-{number:016x}"}


def _golden():
    """Fixed hand-authored graph; importing it must never resolve source."""
    origin = {"source": "s-0000000000000001", "line": 1, "column": 1,
              "end_line": 1, "end_column": 2}
    def declaration(view, kind, name, path, details, authored=True):
        return dict(tag="declaration", view=view, kind=kind, name=name, path=path,
                    origin=origin if authored else None, bindings=_ref(1), arguments=_ref(1),
                    template_requirements=_ref(1), target_scopes=_ref(1),
                    alias_target=None, constant_value=None, details=details)
    nodes = {
        1: dict(tag="sequence", length="0", representation=dict(kind="items", items=[])),
        2: dict(tag="sequence", length="1", representation=dict(kind="items", items=[_ref(4)])),
        3: declaration("world", "world", "App", ["app", "App"], dict(declarations=_ref(2))),
        4: declaration("callable", "derived", "answer", ["app", "answer"],
                       dict(parameters=_ref(1), body=_ref(5), implementation_kind="garns")),
        5: dict(tag="expression", view="literal", syntax_kind="number", children=_ref(1),
                result_type=_ref(6), syntax=_ref(7), details=dict(value=_ref(8))),
        6: declaration("type", "builtin_type", "Integer", ["Integer"],
                       dict(base_type=None, requires=_ref(1), fields=_ref(1)), False),
        7: dict(tag="syntax", form="tree", kind="number", text=None, children=_ref(9), origin=origin),
        8: dict(tag="value", kind="integer", value="42"),
        9: dict(tag="sequence", length="1", representation=dict(kind="items", items=[_ref(10)])),
        10: dict(tag="syntax", form="token", kind="NUMBER", text="42", children=_ref(1), origin=origin),
    }
    return dict(format="garns.resolved-graph", version=1, state="complete",
                sources=[dict(id="s-0000000000000001", path="synthetic.garns")],
                roots=[dict(role="world", source="s-0000000000000001", selector=["app"],
                            state="complete", node=_ref(3), diagnostics=[], generic_dependencies=[])],
                nodes={f"n-{key:016x}": value for key, value in nodes.items()},
                diagnostics=[], generic_dependencies=[])


class TestNativeExpressionGraph(unittest.TestCase):
    def test_fixed_expression_golden_and_visitor(self):
        graph = from_graph_json(json.dumps(_golden()))
        answer = graph.world("App").callables()[0]
        assert isinstance(answer, api.Callable)
        assert isinstance(answer.body, api.LiteralExpression)
        assert answer.body.result_type.name == "Integer"
        assert answer.body.value == Decimal(42)
        assert answer.body.syntax["children"][0]["text"] == "42"
        class Visitor(api.ExpressionVisitor):
            def visit_literal(self, expression):
                return expression.value
        assert answer.body.accept(Visitor()) == 42
        restored = from_graph_json(graph.to_json())
        assert restored.world("App").callables()[0].body.value == Decimal(42)


    def test_literal_values_preserve_existing_raw_python_api(self):
        for kind, raw, type_name, expected in (
                ("integer", "42", "Integer", Decimal(42)),
                ("boolean", True, "Boolean", True),
                ("text", "hello", "Text", "hello")):
            document = _golden()
            document["nodes"]["n-0000000000000008"] = dict(tag="value", kind=kind, value=raw)
            declaration = document["nodes"]["n-0000000000000006"]
            declaration.update(name=type_name, path=[type_name])
            syntax_kind, token_kind, spelling = {
                "integer": ("number", "NUMBER", "42"),
                "boolean": ("true", "KW_TRUE", "true"),
                "text": ("string", "STRING", '"hello"'),
            }[kind]
            document["nodes"]["n-0000000000000005"]["syntax_kind"] = syntax_kind
            document["nodes"]["n-0000000000000007"]["kind"] = syntax_kind
            document["nodes"]["n-000000000000000a"].update(kind=token_kind, text=spelling)
            graph = from_graph_json(json.dumps(document))
            for current in (graph, from_graph_json(graph.to_json())):
                literal = current.world("App").callables()[0].body
                self.assertEqual(literal.value, expected)
                self.assertIs(type(literal.value), type(expected))
        # Root alias APIs keep the existing typed-constant wrapper boundary.
        from garns.resolved_graph.native import resolve_sources
        from garns.values import IntegerValue
        alias = resolve_sources({"alias.garns": "alias answer = 42"}, [("alias.garns", ("answer",))]).roots()[0].declaration
        self.assertIsInstance(alias.constant_value, IntegerValue)
        self.assertEqual(alias.constant_value.value, 42)
        live = resolve_application_sources({"main.garns": 'world App {derived n = 42 derived text = "hello" predicate truth() = true} create App as app build mainBuild {world app}'}, "main.garns")
        for current in (live, from_graph_json(live.to_json())):
            values = []
            class Visitor(api.ExpressionVisitor):
                def visit_literal(self, expression):
                    values.append(expression.value)
            for declaration in current.world("App").callables():
                declaration.body.accept(Visitor())
            self.assertEqual({type(value) for value in values}, {Decimal, str, bool})
            self.assertIn(Decimal(42), values)
            self.assertIn("hello", values)
            self.assertIn(True, values)

    def test_live_and_imported_parameter_and_callee_identity(self):
        source = ("world App {predicate positive(x:Integer) = x > 0 "
                  "predicate test() = positive(42)} create App as app build mainBuild {world app}")
        graph = resolve_application_sources({"main.garns": source}, "main.garns")
        for current in (graph, from_graph_json(graph.to_json())):
            world = current.world("App")
            positive = world.find(("positive",))
            parameter = positive.parameters[0]
            assert parameter.kind == "local"
            assert parameter.declared_type.name == "Integer"
            names, calls = [], []
            class Visitor(api.ExpressionVisitor):
                def visit_name(self, expression):
                    names.append(expression.referenced_declaration)
                    super().visit_name(expression)
                def visit_call(self, expression):
                    calls.append(expression)
                    super().visit_call(expression)
            positive.body.accept(Visitor())
            assert any(name.identity == parameter.identity for name in names)
            world.find(("test",)).body.accept(Visitor())
            assert calls[0].callee.identity == positive.identity
            assert calls[0].arguments[0][0] is None
            assert isinstance(calls[0].arguments[0][1], api.Expression)


    def test_no_value_operation_has_body_and_no_result_type(self):
        live = resolve_application_sources({"main.garns": "world App {operation noop(x:Integer) {}} create App as app build mainBuild {world app}"}, "main.garns")
        for graph in (live, from_graph_json(live.to_json())):
            operation = graph.world("App").find(("noop",))
            self.assertIsInstance(operation, api.Callable)
            self.assertEqual(operation.implementation_kind, "garns")
            self.assertIsInstance(operation.body, api.Expression)
            self.assertEqual(operation.body.syntax_kind, "operation_body")
            self.assertEqual(operation.body.children, ())
            self.assertIsNone(operation.body.result_type)
            self.assertEqual(operation.parameters[0].declared_type.name, "Integer")

    def test_documents_v2_uses_the_loaded_snapshot_after_source_is_deleted(self):
        import subprocess
        import sys
        import textwrap
        program = r''' 
import importlib.abc
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch
class BlockFrontend(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname == "garns.frontend" or fullname.startswith("garns.frontend.") or fullname == "garns.resolved_graph.adapter":
            raise AssertionError("Python semantic fallback: " + fullname)
sys.meta_path.insert(0, BlockFrontend())
from garns.parser import make_parser, parse_text, tree_document
from garns.resolved_graph.native import resolve_application_documents
source = "world App {} create App as app build mainBuild {world app}"
with TemporaryDirectory() as directory:
    path = Path(directory) / "snapshot.garns"
    path.write_text(source)
    document = tree_document(parse_text(source, make_parser()), source, str(path))
    path.unlink()
    with patch("garns.parser.parse_text", side_effect=AssertionError("snapshot reparsed")), patch("pathlib.Path.read_text", side_effect=AssertionError("source reopened")):
        graph = resolve_application_documents({path: document}, path)
        assert graph.world("App").name == "App"
        assert graph.world("App").declarations() == ()
        assert not path.exists()
'''
        subprocess.run([sys.executable, "-c", textwrap.dedent(program)], check=True)

    def test_expression_publication_never_imports_python_semantics(self):
        import subprocess
        import sys
        program = '''
    import importlib.abc
    import sys
    class BlockFrontend(importlib.abc.MetaPathFinder):
        def find_spec(self, fullname, path=None, target=None):
            if fullname == "garns.frontend" or fullname.startswith("garns.frontend.") or fullname == "garns.resolved_graph.adapter":
                raise AssertionError("Python semantic fallback: " + fullname)
    sys.meta_path.insert(0, BlockFrontend())
    from garns.resolved_graph.native import resolve_application_sources, from_graph_json
    source = "world App {predicate p(x:Integer) = x > 0 predicate test() = p(42)} create App as app build mainBuild {world app}"
    graph = resolve_application_sources({"main.garns":source}, "main.garns")
    assert from_graph_json(graph.to_json()).world("App").callables()
    '''
        import textwrap
        subprocess.run([sys.executable, "-c", textwrap.dedent(program)], check=True)


if __name__ == "__main__":
    unittest.main()
