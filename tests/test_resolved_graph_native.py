"""Actual Rust-owned graph handles; no optional skip or Python resolver oracle."""

import gc
import json
import os
import subprocess
import sys
from pathlib import Path
from types import SimpleNamespace
import tempfile
import unittest
from unittest.mock import patch

from garns.resolved_graph import api, native, resolve_sources, from_graph_json, read_graph_json


DATA = Path(__file__).resolve().parents[1] / "native/resolver/tests/data/resolved_graph"
SOURCE = (DATA / "shared_type.garns").read_text(encoding="utf-8")
GOLDEN = (DATA / "shared_type.resolved.garns.json").read_text(encoding="utf-8")


def live():
    return resolve_sources({"main.garns": SOURCE}, [("main.garns", ("Data", "User"))])


class NativeGraphViewsTests(unittest.TestCase):
    def test_failed_roots_keep_the_requested_file_and_do_not_discard_successful_roots(self):
        sources = {
            "entry.garns": 'import "shared.garns" as Common module Test {public alias Good=Integer;public alias Bad=Common.Broken.Fail;public alias Other=Text}',
            "shared.garns": 'export module Broken {public alias Fail=Missing}',
        }
        live = resolve_sources(sources, [("entry.garns", ("Test", name)) for name in ("Good", "Bad", "Other")])
        for graph in (live, from_graph_json(live.to_json())):
            self.assertEqual(graph.state, "failed")
            good, bad, other = graph.roots()
            self.assertEqual(good.declaration.alias_target.name, "Integer")
            self.assertEqual(other.declaration.alias_target.name, "Text")
            self.assertEqual(bad.file, "entry.garns")
            self.assertEqual(bad.state, "failed")
            self.assertIsNone(bad.declaration)
            diagnostic, = bad.diagnostics
            self.assertEqual(diagnostic["code"], "E_NAME")
            self.assertEqual(diagnostic["origin"]["file"], "shared.garns")
            with self.assertRaises(TypeError):
                diagnostic["code"] = "changed"
        directory = DATA.parent / "templates"
        expected = (directory / "family_patterns.resolved.garns.json").read_text(encoding="utf-8")
        selectors = [tuple(root["selector"]) for root in json.loads(expected)["roots"]]
        live = resolve_sources({"main.garns": (directory / "family_patterns.garns").read_text(encoding="utf-8")},
                               [("main.garns", selector) for selector in selectors], max_depth=4096)
        self.assertEqual(live.to_json(), expected)
        restored = from_graph_json(expected)
        self.assertEqual(restored.to_json(), expected)
        self.assertEqual([root.state for root in restored.roots()].count("failed"), 2)


    def test_module_applications_preserve_arguments_bindings_and_family_distinctions(self):
        for name in ("defaults", "expansions"):
            directory = DATA.parent / "templates"
            expected = (directory / f"{name}.resolved.garns.json").read_text(encoding="utf-8")
            selectors = [tuple(root["selector"]) for root in json.loads(expected)["roots"]]
            live = resolve_sources({"main.garns": (directory / f"{name}.garns").read_text(encoding="utf-8")},
                                   [("main.garns", selector) for selector in selectors], max_depth=4096)
            for graph in (live, from_graph_json(expected)):
                self.assertEqual(graph.to_json(), expected)
                targets = {root.selector[-1]: root.declaration.alias_target for root in graph.roots()}
                if name == "defaults":
                    first = targets["formal_default"]
                    second = targets["forwarded_contract"]
                    self.assertEqual(first.identity, second.identity)
                    self.assertEqual(tuple(value.name for value in first.arguments), ("Boolean", "Integer"))
                    self.assertEqual(tuple((formal.name, actual.name) for formal, actual in first.bindings), (("A", "Boolean"), ("B", "Integer")))
                else:
                    family, = targets["captured_family"].arguments[0]
                    applied, = targets["captured_application"].arguments[0]
                    self.assertEqual(family.name, applied.name)
                    self.assertNotEqual(family.identity, applied.identity)
                    self.assertEqual(family.arguments, ())
                    self.assertEqual(applied.arguments, ((),))
                    self.assertEqual(tuple((formal.name, actual) for formal, actual in applied.bindings), (("Ks", ()),))


    def test_value_aliases_use_exact_immutable_values_on_live_and_imported_graphs(self):
        from garns.constant_types import IntegerValue, BooleanValue, StringValue
        source = 'module Data {public alias A=999999999999999999999999999999999999999; public alias B=0; public alias C=false; public alias D=""}'
        requests = [("main.garns", ("Data", name)) for name in ("A", "B", "C", "D")]
        live = resolve_sources({"main.garns": source}, requests)
        for graph in (live, from_graph_json(live.to_json())):
            values = [root.declaration.alias_target for root in graph.roots()]
            self.assertEqual(values, [IntegerValue(999999999999999999999999999999999999999), IntegerValue(0), BooleanValue(False), StringValue("")])
            self.assertEqual([root.declaration.constant_value for root in graph.roots()], values)
            with self.assertRaises((AttributeError, TypeError)):
                values[0].value = 3
        huge = resolve_sources({"main.garns": 'module Data {public alias Huge=' + '9' * 5000 + '}'},
                               [("main.garns", ("Data", "Huge"))])
        for graph in (huge, from_graph_json(huge.to_json())):
            self.assertEqual(graph.roots()[0].declaration.alias_target, IntegerValue(10 ** 5000 - 1))
        for name in ("alias_probes", "index_probes"):
            directory = DATA.parent / "templates"
            expected = (directory / f"{name}.resolved.garns.json").read_text(encoding="utf-8")
            selectors = [tuple(root["selector"]) for root in json.loads(expected)["roots"]]
            live = resolve_sources({"main.garns": (directory / f"{name}.garns").read_text(encoding="utf-8")},
                                   [("main.garns", selector) for selector in selectors], max_depth=4096)
            self.assertEqual(live.to_json(), expected)
            self.assertEqual(from_graph_json(expected).to_json(), expected)


    def test_backslash_import_is_a_positioned_native_diagnostic(self):
        source = 'import ' + json.dumps('lib\\types.garns') + ' as Types module Data {record Row {id:Integer}}'
        with self.assertRaises(ValueError) as failure:
            resolve_sources({"main.garns": source}, [("main.garns", ("Data", "Row"))])
        self.assertEqual(failure.exception.code, "E_IMPORT_PATH")
        self.assertEqual(failure.exception.origin["file"], "main.garns")
        self.assertEqual(failure.exception.origin["line"], 1)


    def test_graph_dump_is_stable_across_processes_and_working_directories(self):
        source = (DATA.parent / "templates/peeling.garns").read_text(encoding="utf-8")
        script = (
            "import json,sys; from garns.resolved_graph import resolve_sources; "
            "source=sys.stdin.read(); "
            "graph=resolve_sources({'main.garns':source}, "
            "[('main.garns',('Test','empty')),('main.garns',('Test','many'))], max_depth=4096); "
            "sys.stdout.write(graph.to_json())"
        )
        expected = (DATA.parent / "templates/peeling.resolved.garns.json").read_text(encoding="utf-8")
        for seed in ("1", "42"):
            with tempfile.TemporaryDirectory() as working:
                environment = dict(os.environ, PYTHONHASHSEED=seed)
                result = subprocess.run([sys.executable, "-c", script], input=source, text=True,
                                        capture_output=True, check=True, cwd=working, env=environment)
                self.assertEqual(result.stdout, expected)


    def test_migrated_template_goldens_use_live_and_imported_native_graphs(self):
        for name in ("peeling", "alias_patterns", "argument_probes", "family_probes", "nested_probes"):
            directory = DATA.parent / "templates"
            source = (directory / f"{name}.garns").read_text(encoding="utf-8")
            text = (directory / f"{name}.resolved.garns.json").read_text(encoding="utf-8")
            selectors = [tuple(root["selector"]) for root in json.loads(text)["roots"]]
            live_graph = resolve_sources({"main.garns": source}, [("main.garns", selector) for selector in selectors], max_depth=4096)
            with self.subTest(fixture=name):
                self.assertEqual(live_graph.to_json(), text)
                for graph in (live_graph, from_graph_json(text)):
                    targets = {}
                    for root in graph.roots():
                        alias = root.declaration
                        self.assertIsInstance(alias, api.Declaration)
                        self.assertNotIsInstance(alias, api.Field)
                        self.assertNotIsInstance(alias, api.Type)
                        target = alias.alias_target
                        self.assertIsInstance(target, api.Type)
                        if target.name in targets:
                            self.assertEqual(target.identity, targets[target.name])
                        targets[target.name] = target.identity
                    self.assertEqual(graph.to_json(), text)


    def test_live_and_imported_views_implement_the_consumer_contract(self):
        for graph in (live(), from_graph_json(GOLDEN)):
            with self.subTest(imported=not graph.route_audit()["scheduler"]):
                self.assertIsInstance(graph, api.ResolvedGraph)
                self.assertEqual(graph.node_count, 4)
                self.assertEqual(graph.worlds(), ())
                with self.assertRaises(LookupError):
                    graph.world("Data")
                root, = graph.roots()
                self.assertEqual((root.role, root.state), ("library", "complete"))
                self.assertEqual(root.selector, ("Data", "User"))
                self.assertEqual(root.diagnostics, ())
                self.assertEqual(root.generic_dependencies, ())
                user = root.declaration
                self.assertIsInstance(user, api.Type)
                self.assertIsInstance(user, api.Declaration)
                self.assertNotIsInstance(user, api.Field)
                self.assertEqual((user.name, user.kind, user.path), ("User", "record", ("Data", "User")))
                fields = user.fields()
                self.assertIsInstance(fields, tuple)
                self.assertEqual(tuple(f.name for f in fields), ("id", "owner_id"))
                self.assertTrue(all(isinstance(f, api.Field) for f in fields))
                self.assertTrue(all(not isinstance(f, api.Type) for f in fields))
                first, second = (f.declared_type for f in fields)
                self.assertEqual(first.identity, second.identity)
                self.assertEqual(hash(first.identity), hash(second.identity))
                self.assertNotEqual(fields[0].identity, fields[1].identity)
                self.assertEqual(len({first.identity, second.identity, fields[0].identity}), 2)
                self.assertEqual(first.name, "Integer")
                self.assertEqual(first.fields(), ())
                self.assertIsNone(first.origin)
                self.assertIsNone(first.base_type)
                self.assertEqual(user.requires, ())
                self.assertEqual(user.bindings, ())
                self.assertEqual(user.arguments, ())
                self.assertEqual(user.template_requirements, ())
                self.assertEqual(user.target_scopes, ())
                self.assertIsNone(user.alias_target)
                self.assertIsNone(user.constant_value)
                self.assertEqual(graph.to_json(), GOLDEN)

    def test_handles_keep_the_rust_graph_alive_and_are_read_only(self):
        for make in (live, lambda: from_graph_json(GOLDEN)):
            graph = make()
            root, = graph.roots()
            user = root.declaration
            field = user.fields()[0]
            ty = field.declared_type
            identity = ty.identity
            with self.assertRaises(AttributeError):
                graph.node_count = 99
            with self.assertRaises(AttributeError):
                root.selector = ("Other",)
            with self.assertRaises(AttributeError):
                field.name = "Other"
            with self.assertRaises(TypeError):
                field.origin["line"] = 99
            del graph, root, user, ty
            gc.collect()
            self.assertEqual(field.declared_type.identity, identity)
            self.assertEqual(field.origin["file"], "main.garns")
            self.assertEqual(field.origin["line"], 3)
            self.assertEqual(field.path, ("Data", "User", "id"))

    def test_graph_local_identity_is_not_a_serialized_id(self):
        first, = live().roots()
        second, = live().roots()
        self.assertNotEqual(first.declaration.identity, second.declaration.identity)

    def test_observation_does_not_resolve_and_the_json_round_trip_uses_rust(self):
        graph = live()
        before = graph.route_audit()
        self.assertEqual(before["root"], {})
        self.assertEqual(before["in_task"], {})
        self.assertGreater(before["scheduler"]["entry"], 0)
        for _ in range(3):
            user = graph.roots()[0].declaration
            self.assertEqual(user.fields()[1].declared_type.name, "Integer")
            self.assertEqual(graph.to_json(), GOLDEN)
        self.assertEqual(graph.route_audit(), before)
        imported = from_graph_json(graph.to_json())
        self.assertTrue(all(not counts for counts in imported.route_audit().values()))
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "resolved-graph.garns.json"
            graph.write_json(path)
            self.assertEqual(path.read_text(encoding="utf-8"), GOLDEN)
            self.assertEqual(read_graph_json(path).to_json(), GOLDEN)

    def test_errors_preserve_codes_and_locations_without_legacy_fallback(self):
        with patch("garns.resolved_graph.from_documents", side_effect=AssertionError("legacy fallback")) as old:
            failed = resolve_sources({"main.garns": "module Data {record User {id:Missing}}"}, [("main.garns", ("Data", "User"))])
            self.assertEqual(failed.state, "failed")
            self.assertIsNone(failed.roots()[0].declaration)
            self.assertEqual(failed.diagnostics[0]["code"], "E_NAME")
            self.assertEqual(failed.diagnostics[0]["origin"]["file"], "main.garns")
            self.assertEqual(failed.roots()[0].diagnostics[0]["code"], "E_NAME")
            with self.assertRaises(ValueError) as caught:
                resolve_sources({"main.garns": "module Data {record User {id:Integer optional}}"}, [("main.garns", ("Data", "User"))])
            self.assertEqual(caught.exception.code, "E_GRAPH_UNSUPPORTED")
            value = json.loads(GOLDEN)
            value["roots"][0]["node"] = {"ref": "n-0000000000000000"}
            with self.assertRaises(ValueError) as caught:
                from_graph_json(json.dumps(value))
            self.assertEqual(caught.exception.code, "E_GRAPH_FORMAT")
            old.assert_not_called()

    def test_input_validation_does_not_guess_dotted_selectors(self):
        for selector in ("Data.User", (), ("Data", "")):
            with self.assertRaises((TypeError, ValueError)):
                resolve_sources({"main.garns": SOURCE}, [("main.garns", selector)])
        for depth in (0, True, -1):
            with self.assertRaises(ValueError):
                resolve_sources({"main.garns": SOURCE}, [("main.garns", ("Data", "User"))], max_depth=depth)


class NativeGraphAvailabilityTests(unittest.TestCase):
    def test_prior_complete_reader_requires_rebuild_before_import(self):
        module = native._bindings()
        with patch.object(module, "RESOLVED_GRAPH_API_VERSION", 5), patch.object(
                module, "import_graph_json") as reader:
            with self.assertRaisesRegex(native.NativeGraphUnavailable, "rebuild"):
                from_graph_json(GOLDEN)
            reader.assert_not_called()

    def test_missing_or_incomplete_extension_is_explicit_unavailability(self):
        for target in (ImportError("missing"), SimpleNamespace(RESOLVED_GRAPH_API_VERSION=0), SimpleNamespace(RESOLVED_GRAPH_API_VERSION=1)):
            kwargs = {"side_effect": target} if isinstance(target, Exception) else {"return_value": target}
            with patch.object(native.importlib, "import_module", **kwargs):
                with self.assertRaises(native.NativeGraphUnavailable):
                    from_graph_json(GOLDEN)


if __name__ == "__main__":
    unittest.main()
