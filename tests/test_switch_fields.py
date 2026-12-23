"""Selected graph publication through the public snapshot and source routes."""
import json
from pathlib import Path
import tempfile
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import GraphError, from_documents, from_graph_json, resolve_garns


ROOT = " create App as app build mainBuild {world app}"


def graphs(body, prefix=""):
    source = prefix + "world App {" + body + "}" + ROOT
    with tempfile.TemporaryDirectory() as folder:
        entry = Path(folder).resolve() / "a.garns"
        entry.write_text(source, encoding="utf-8")
        live = resolve_garns(entry)
        entry.unlink()
        loaded = from_documents({entry: parse_document(source, str(entry))}, entry)
        encoded = live.to_json()
        if encoded != loaded.to_json():
            raise AssertionError("loaded and source views disagree")
        restored = from_graph_json(encoded)
        if restored.to_json() != encoded:
            raise AssertionError("round trip changed graph")
        return live.world("App"), restored.world("App")


def rows(field):
    return ("record R {id:Text " + field + "} "
            "resource Rows of R {identity(id) supplied unique(id)} query q(){select {Rows}}")


class SwitchFields(unittest.TestCase):
    def test_checked_modifiers_and_documented_members(self):
        for declaration, expected in [
            ("x:Integer default 0", "Integer"), ('x:Text default "ok"', "Text"),
            ("x:Text optional", "Text"), ("x:Text immutable", "Text"), ("x:Text key", "Text"),
            ("x:Integer assigned 0 on insert", "Integer"), ("/// hello\nx:Text", "Text"),
            ("/// hello\n/// again\nx:Integer default 1", "Integer"),
        ]:
            with self.subTest(declaration=declaration):
                for world in graphs(rows(declaration)):
                    resource, = world.resources()
                    self.assertEqual([(f.name, f.declared_type.name) for f in resource.fields()],
                                     [("id", "Text"), ("x", expected)])

    def test_invalid_defaults_still_fail(self):
        for default, code in [('"bad"', 'E_CONSTANT_OPERAND_TYPE'), ('Missing', 'E_NAME')]:
            with self.assertRaisesRegex(GraphError, code):
                graphs(rows("x:Integer default " + default))

    def test_selected_inventory(self):
        for world in graphs("primitive Timestamp {unit day} signature Clock {function now():Text} "
                            "requires value stamp:Timestamp requires task notify(key:Integer) "
                            "format Label:Text {} " + rows("x:Label")):
            inventory = {(d.name, d.kind) for d in world.declarations()}
            self.assertTrue({("Timestamp", "primitive"), ("Clock", "signature"),
                             ("notify", "task"), ("stamp", "value"), ("Label", "format")} <= inventory)

    def test_source_projection(self):
        for world in graphs("record R {id:Text} source input of R {key(id)} "
                            "query q(){select {from input as row show id=row.id}}"):
            self.assertEqual(world.find(("q",)).kind, "query")

    def test_generic_payload_uses_caller_record(self):
        for world in graphs("record Present[type T] {value:T} record Data {x:Text} "
                            "record Holder {p:Present[Data]}"):
            payload = world.find(("Holder", "p")).declared_type
            value, = payload.fields()
            self.assertEqual(value.declared_type.identity, world.find(("Data",)).identity)

    def test_narrowed_type_requires_matching_presence_guard(self):
        source = 'world App {record R {x:optional[Text] derived d:Text=present(x)?x:""}}' + ROOT
        with tempfile.TemporaryDirectory() as folder:
            entry = Path(folder).resolve() / "a.garns"
            entry.write_text(source, encoding="utf-8")
            raw = resolve_garns(entry).to_json()
        self.assertEqual(from_graph_json(raw).to_json(), raw)
        graph = json.loads(raw)
        refs = [n for n in graph["nodes"].values()
                if n.get("syntax_kind") == "path" and n.get("view") == "name"]
        self.assertEqual(len(refs), 2)
        refs[0]["result_type"], refs[1]["result_type"] = refs[1]["result_type"], refs[0]["result_type"]
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(graph))

    def test_checked_headers(self):
        for declaration in ("record", "resource"):
            for flag in ("final", "replaceable", "extern"):
                with self.subTest(declaration=declaration, flag=flag):
                    for world in graphs(rows("").replace(declaration, flag + " " + declaration)):
                        resource, = world.resources()
                        self.assertEqual(resource.identity_paths, (("id",),))
                        self.assertEqual(resource.fields()[0].declared_type.name, "Text")

    def test_use_field(self):
        for world in graphs(rows("use Text as x")):
            resource, = world.resources()
            self.assertEqual([(field.name, field.declared_type.name) for field in resource.fields()],
                             [("id", "Text"), ("x", "Text")])
            self.assertIsNotNone(resource.fields()[1].origin)

    def test_guarded_row(self):
        body = ("record R[type T] requires evaluate(true) {id:T} "
                "resource Rows of R[Text] {identity(id) supplied unique(id)} query q(){select {Rows}}")
        for world in graphs(body):
            resource, = world.resources()
            self.assertEqual(resource.fields()[0].declared_type.name, "Text")
            self.assertEqual(len(resource.row_type.template_requirements), 1)
        with self.assertRaisesRegex(GraphError, "E_TEMPLATE_REQUIREMENT"):
            graphs(body.replace("true", "false"))

    def test_applied_identity(self):
        for ty in ("list[Text]", "optional[Text]", "list[optional[Text]]"):
            for world in graphs("record R {id:Text} resource Rows of R {identity " + ty + "}"):
                resource, = world.resources()
                self.assertIsNone(resource.identity_paths)
                self.assertEqual(resource.fields()[0].name, "id")

    def test_numeric_arms(self):
        for literal in ("0", "1", "2", "9007199254740994"):
            for branch in ("x:" + literal, literal + ":x"):
                for world in graphs("record R {x:Float64 derived d:Float64=x>0?" + branch +
                                    "} resource Rows of R {identity(x) supplied}"):
                    self.assertEqual(world.resources()[0].fields()[0].declared_type.name, "Float64")

    def test_source_row_bindings(self):
        for prefix, decl, ty in (
                ("", "record R[type T] {id:T} ", "R[Text]"),
                ("module Data {public record R {id:Text}} create Data as d ", "", "d.R")):
            for world in graphs(decl + "source input of " + ty + " {key(id)} "
                                "record S {id:Text} resource Rows of S {identity(id) supplied}", prefix):
                self.assertEqual(world.find(("input",)).kind, "source")
                self.assertEqual(world.resources()[0].fields()[0].name, "id")

    def test_checked_suffixes(self):
        for suffix in ("{}", "{optional}", "requires true"):
            for world in graphs(rows("use Text as x " + suffix)):
                fields = world.resources()[0].fields()
                self.assertEqual([(f.name, f.declared_type.name) for f in fields],
                                 [("id", "Text"), ("x", "Text")])
                self.assertIsNotNone(fields[1].origin)
        for flag in ("optional", "immutable", "key"):
            for world in graphs(rows("identity parent:identity[Rows] {" + flag + "}")):
                resource, = world.resources()
                parent = resource.fields()[1]
                self.assertEqual(parent.name, "parent")
                self.assertEqual(parent.relationship_target.identity, resource.identity)
                self.assertEqual(parent.declared_type.name, "identity")

    def test_resource_member_inventory(self):
        for member, kind in [("identity parent:Rows", "relationship_decl"),
                             ("use Text as x", "use_field")]:
            body = ("record R {id:Text} resource Rows of R {identity(id) supplied " + member + "}")
            for world in graphs(body):
                resource, = world.resources()
                self.assertEqual([f.name for f in resource.fields()], ["id"])
                self.assertEqual(resource.constraints()[0]["node"], kind)

    def test_conformed_record_body(self):
        for world in graphs("trait T {id:Text} record R conforms T {id:Text x:Integer} "
                            "resource Rows of R {identity(id) supplied}"):
            resource, = world.resources()
            self.assertEqual([(f.name, f.declared_type.name) for f in resource.fields()],
                             [("id", "Text"), ("x", "Integer")])

    def test_resource_use_values(self):
        prefix = "record R {id:Text} resource Rows of R {identity(id) supplied use "
        for member in ('Text as x {default "ok"}', 'Integer as x {default 0}',
                       'Integer as x {assigned 0 on insert, update}',
                       'Integer as x {default (2*3-1)}', 'Float64 as x {default 1.5}',
                       'Text as x {default "a" ++ "b"}', 'list[Text] as x {default ["a","b"]}',
                       'Text as x requires evaluate(true)'):
            with self.subTest(member=member):
                for world in graphs(prefix + member + "}"):
                    resource, = world.resources()
                    self.assertEqual([f.name for f in resource.fields()], ["id"])
                    self.assertEqual(resource.constraints()[0]["node"], "use_field")
        with self.assertRaisesRegex(GraphError, "E_CONSTANT_OPERAND_TYPE"):
            graphs(prefix + 'Integer as x {default "wrong"}}')

    def test_resource_use_assignment_call(self):
        body = ('signature Clock {function next(id:Text):Text} requires context clock:Clock '
                'record R {id:Text} resource Rows of R {identity(id) supplied '
                'use Text as x {assigned clock.next("ok") on insert}}')
        for world in graphs(body):
            resource, = world.resources()
            self.assertEqual(resource.constraints()[0]["node"], "use_field")
        with self.assertRaisesRegex(GraphError, "E_MEMBER"):
            graphs(body.replace("clock.next", "clock.missing"))

    def test_invalid_resource_object_bindings(self):
        for value, code in (("a=Missing", "E_NAME"), ('a="wrong"', "E_CONSTANT_OPERAND_TYPE"),
                            ("a=1,a=2", "E_DUPLICATE")):
            with self.assertRaisesRegex(GraphError, code):
                graphs("record R {id:Text} resource Rows of R {identity(id) supplied "
                       "use object[Text,Integer] as x {default {" + value + "}}}")

    def test_resource_use_token_kinds(self):
        for member, kind in [('Text as x {optional; immutable}', 'SEMICOLON'),
                             ('Integer as x {assigned 0 on insert}', 'KW_ON'),
                             ('optional Text as x', 'KW_OPTIONAL'),
                             ('object[Text,Integer] as x {default {a=1}}', 'EQUAL'),
                             ('Text as x requires evaluate(true)', 'KW_EVALUATE')]:
            source = ("world App {record R {id:Text} resource Rows of R {identity(id) supplied use "
                      + member + "}}" + ROOT)
            p = Path("/virtual/a.garns")
            graph = json.loads(from_documents({p: parse_document(source, str(p))}, p).to_json())
            token = next(n for n in graph["nodes"].values() if n.get("kind") == kind)
            token["kind"] = "COLON"
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))

    def test_open_and_applied_user_records(self):
        prefix = "module Data {public record Box[type U] {v:U items:list[U]}} create Data as m create Data as n "
        body = ("record R[type T] {id:T a:m.Box[T] b:n.Box[T] c:m.Box[T]} "
                "resource A of R[Integer] {identity(id) supplied} "
                "resource B of R[Text] {identity(id) supplied}")
        for world in graphs(body, prefix):
            rows = [world.find(("R",)), *(r.row_type for r in world.resources())]
            seen = set()
            for row in rows:
                payload, left, right, repeated = [field.declared_type for field in row.fields()]
                self.assertEqual(left.identity, repeated.identity)
                self.assertNotEqual(left.identity, right.identity)
                for box, provider in ((left, "m"), (right, "n")):
                    self.assertEqual(box.path, (provider, "Box"))
                    self.assertNotIn(box.identity, seen)
                    seen.add(box.identity)
                    self.assertEqual(box.arguments[0].identity, payload.identity)
                    self.assertEqual(box.bindings[0][1].identity, payload.identity)
                    value, items = box.fields()
                    self.assertEqual(value.declared_type.identity, payload.identity)
                    self.assertEqual(items.declared_type.arguments[0].identity, payload.identity)
        for bad, code in (("T,T", "E_ARITY"), ("Missing", "E_NAME")):
            with self.assertRaisesRegex(GraphError, code):
                graphs(body.replace("m.Box[T]", "m.Box[" + bad + "]"), prefix)

    def test_symbolic_assignment_and_explicit_defaulted_argument(self):
        body = ("record Box[type U=Text] {v:U} "
                "record R[type T] {id:T x:T assigned id on insert box:Box[T] fallback:Box[]} "
                "resource Rows of R[Integer] {identity(id) supplied}")
        for world in graphs(body):
            for row, expected in [(world.find(("R",)), "T"),
                                  (world.resources()[0].row_type, "Integer")]:
                key, sibling, box, fallback = [f.declared_type for f in row.fields()]
                self.assertEqual(fallback.arguments[0].name, "Text")
                self.assertNotEqual(fallback.identity, box.identity)
                self.assertEqual(key.name, expected)
                self.assertEqual(key.identity, sibling.identity)
                self.assertEqual(box.arguments[0].identity, key.identity)
                self.assertEqual(box.fields()[0].declared_type.identity, key.identity)
        with self.assertRaisesRegex(GraphError, "E_NAME"):
            graphs(body.replace("assigned id", "assigned Missing"))

    def test_nested_open_applications(self):
        for ty in ("list[Box[T]]", "Box[list[T]]", "Box[T]|Text", "Outer[T]"):
            body = ("record Box[type U] {v:U} record Outer[type V] {inner:Box[V]} "
                    "record R[type T] {id:T x:" + ty + "} "
                    "resource Rows of R[Integer] {identity(id) supplied}")
            with self.subTest(ty=ty):
                for world in graphs(body):
                    self.assertEqual([f.name for f in world.resources()[0].fields()], ["id", "x"])

    def test_resource_expression_roles(self):
        header = 'signature Clock {function next(id:Text):Text} requires context clock:Clock '
        for member, kind, wrong in [
            ('Text as x requires 1==1', '__ANON_0', '='),
            ('Text as x requires evaluate(1!=2)', '__ANON_1', '=='),
            ('Text as x {assigned clock.next(("ok")) on insert}', 'RPAR', ']'),
            ('Text as x {assigned clock.next("a" ++ "b") on insert}', '__ANON_4', '+'),
            ('Integer as x {assigned true?1:2 on insert}', 'QMARK', '!'),
            ('set[Text] as x {default {"a","b"}}', 'COMMA', ';'),
            ('E as x {default E.a}', 'NAME', '!'),
            ('optional Text as x', 'KW_OPTIONAL', 'required'),
            ('optional optional list[Text] as x', 'KW_OPTIONAL', 'required'),
            ('object[Text,Integer] as x {default {a=1}}', 'EQUAL', ':'),
            ('object[Text,list[Integer]] as x {default {a=[1,2],b=[3]}}', 'EQUAL', '=='),
        ]:
            body = (header + 'enum E {a} record R {id:Text} resource Rows of R {identity(id) supplied use '
                    + member + '}')
            with self.subTest(member=member):
                for world in graphs(body):
                    self.assertEqual(world.resources()[0].constraints()[0]["node"], "use_field")
                source = "world App {" + body + "}" + ROOT
                p = Path("/virtual/a.garns")
                graph = json.loads(from_documents({p: parse_document(source, str(p))}, p).to_json())
                token = next(n for n in graph["nodes"].values() if n.get("kind") == kind
                             and (kind != "NAME" or n.get("text") == "a"))
                token["text"] = wrong
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(graph))

    def test_identity_arguments(self):
        for decl, ty, changed, wrong in [
                ("", "list[Text|Integer]", "VBAR", ","),
                ("alias Id[value n:Boolean]=Text ", "Id[1==1]", "__ANON_0", "="),
                ("alias Id[value n:Boolean]=Text ", "Id[(not false)]", "KW_NOT", "!"),
                ("alias Id[value n:Boolean]=Text ", "Id[true and true]", "KW_AND", "or"),
                ("alias Id[value n:Boolean]=Text ", "Id[true implies false]", "KW_IMPLIES", "if"),
                ('alias Id[value n:list[Text]]=Text ', 'Id[["a"]]', 'RSQB', '}'),
                ("", "list[(Text)]", "RPAR", "]"),
                ("alias Id[value n:Integer]=Text ", "Id[-1]", "MINUS", "+"),
                ("alias Id[value n:Integer]=Text ", "Id[1+1]", "PLUS", "*"),
                ("alias Id[value n:Integer]=Text ", "Id[(1+1)*2]", "STAR", "-"),
                ("alias Id[value n:Integer]=Text ", "Id[1]", "NUMBER", "x"),
                ("alias Id[type T=Text]=Text ", "Id[]", "RSQB", ")")]:
            body = decl + "record R {id:Text} resource Rows of R {identity " + ty + "}"
            for world in graphs(body):
                resource, = world.resources()
                self.assertIsNone(resource.identity_paths)
                self.assertEqual(resource.fields()[0].declared_type.name, "Text")
            source = "world App {" + body + "}" + ROOT
            with tempfile.TemporaryDirectory() as folder:
                entry = Path(folder).resolve() / "a.garns"
                entry.write_text(source, encoding="utf-8")
                graph = json.loads(resolve_garns(entry).to_json())
            token = next(n for n in graph["nodes"].values() if n.get("kind") == changed)
            token["text"] = wrong
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))

    def test_proven_exact_fallback(self):
        body = ("enum E {a} type U=ExactNumber|E intent Price:U requires $==E.a or ($<10) "
                "record R {id:Text x:optional[Price] derived d=present(x)?x:1} "
                "resource Rows of R {identity(id) supplied}")
        for world in graphs(body):
            self.assertEqual(world.resources()[0].fields()[0].name, "id")
        with self.assertRaisesRegex(GraphError, "E_CONSTRAINT"):
            graphs(body.replace("x:1}", "x:10}"))

    def test_dynamic_object_policies(self):
        for field in ["x:object[Text,Text] assigned {a=id} on insert",
                      "x:object[Text,Text] default {a=id}",
                      "x:object[Text,list[Text]] default {a=[id]}"]:
            for world in graphs(rows(field)):
                self.assertEqual(world.resources()[0].fields()[1].name, "x")
        for field, code in [
                ("x:object[Text,Text] assigned {a=Missing} on insert", "E_NAME"),
                ("x:object[Text,Text] default {a=id,a=id}", "E_DUPLICATE"),
                ("x:object[Text,Integer] default {a=id}", "E_TYPE")]:
            with self.assertRaisesRegex(GraphError, code):
                graphs(rows(field))

    def test_symbolic_field_policies(self):
        for policy in ["T default id", "optional[T] assigned id on insert",
                       "optional[T] default id"]:
            body = ("record R[type T] {id:T x:" + policy + "} "
                    "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                    "query q(){select {Rows}}")
            for world in graphs(body):
                self.assertEqual(world.resources()[0].fields()[1].name, "x")
            with self.assertRaises(GraphError):
                graphs(body.replace(" id on", " Missing on").replace("default id", "default Missing"))
        with self.assertRaises(GraphError):
            graphs(rows("a:optional[Text] x:Text default a"))

    def test_resource_comparison_and_supports(self):
        for slot in ["identity Id[V]", "identity(id) supplied use Boolean as x {default V}",
                     "identity(id) supplied use Text as x requires V"]:
            for expr, kind in [("1<2<3", "LESSTHAN"), ("supports(1==1)", "KW_SUPPORTS"),
                               ("supports(1==1)", "RPAR")]:
                body = ("alias Id[value n:Boolean]=Text record R {id:Text} resource Rows of R {"
                        + slot.replace("V", expr) + "}")
                for world in graphs(body):
                    self.assertEqual(world.resources()[0].fields()[0].name, "id")
                p = Path("/virtual/a.garns")
                source = "world App {" + body + "}" + ROOT
                graph = json.loads(from_documents({p: parse_document(source, str(p))}, p).to_json())
                tokens = [node for node in graph["nodes"].values() if node.get("kind") == kind]
                tokens[-1]["text"] = "?"
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(graph))

    def test_product_cannot_contain_ungrouped_sum(self):
        body = ("alias Id[value n:Integer]=Text record R {id:Text} "
                "resource Rows of R {identity Id[1+2*3]}")
        graphs(body)
        graphs(body.replace("1+2*3", "1*(2+3)"))
        p = Path("/virtual/a.garns")
        source = "world App {" + body + "}" + ROOT
        graph = json.loads(from_documents({p: parse_document(source, str(p))}, p).to_json())
        for node in graph["nodes"].values():
            kind = node.get("kind")
            if kind in ("sum", "product"):
                node["kind"] = "sum" if kind == "product" else "product"
            if kind in ("PLUS", "STAR"):
                node["kind"], node["text"] = ("STAR", "*") if kind == "PLUS" else ("PLUS", "+")
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(graph))

    def test_symbolic_collection_defaults(self):
        for ty, value in [("list[T]", "[id,id]"), ("set[T]", "{id}"),
                          ("object[Text,T]", "{a=id,b=id}"),
                          ("list[object[Text,T]]", "[{a=id}]"),
                          ("object[Text,list[T]]", "{a=[id]}"),
                          ("optional[list[T]]", "[id]"),
                          ("optional[object[Text,T]]", "{a=id}"),
                          ("list[optional[T]]", "[id]")]:
            body = ("record R[type T] {id:T x:" + ty + " default " + value + "} "
                    "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                    "query q(){select {Rows}}")
            with self.subTest(ty=ty):
                for world in graphs(body):
                    for row, expected in [(world.find(("R",)), "T"),
                                          (world.resources()[0].row_type, "Integer")]:
                        key, field = row.fields()
                        leaf = field.declared_type
                        for _ in range(ty.count("[")):
                            leaf = leaf.arguments[-1]
                        self.assertEqual(key.declared_type.name, expected)
                        self.assertEqual(leaf.identity, key.declared_type.identity)
                for bad in ["Missing", '"wrong"']:
                    with self.assertRaises(GraphError):
                        graphs(body.replace("default " + value,
                                            "default " + value.replace("id", bad, 1)))

    def test_applied_supports_operands(self):
        for slot in ["identity Id[V]", "identity(id) supplied use Boolean as x {default V}",
                     "identity(id) supplied use Text as x requires V"]:
            for arg in ["list[Integer]", "Id[1==1]", "list[list[Integer]]"]:
                body = ("alias Id[value n:Boolean]=Text record R {id:Text} resource Rows of R {"
                        + slot.replace("V", "supports(" + arg + ")") + "}")
                with self.subTest(slot=slot, arg=arg):
                    for world in graphs(body):
                        resource, = world.resources()
                        self.assertEqual(resource.fields()[0].name, "id")
                        self.assertTrue(resource.constraints())
                    path = Path("/virtual/a.garns")
                    source = "world App {" + body + "}" + ROOT
                    graph = json.loads(from_documents(
                        {path: parse_document(source, str(path))}, path).to_json())
                    for kind in ["LSQB", "RSQB"]:
                        tokens = [n for n in graph["nodes"].values() if n.get("kind") == kind]
                        self.assertTrue(tokens)
                        for token in tokens:
                            original = token["text"]
                            token["text"] = "?"
                            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                                from_graph_json(json.dumps(graph))
                            token["text"] = original

    def test_nested_collection_policy_matrix(self):
        def wrap(kind, value):
            return {"list": "[" + value + "]", "set": "{" + value + "}",
                    "object": "{a=" + value + "}"}[kind]

        def carrier(kind, item):
            return kind + "[" + ("Text," if kind == "object" else "") + item + "]"

        kinds = ("list", "set", "object")
        for outer in kinds:
            for inner in kinds:
                item = wrap(inner, "id")
                whole = wrap(outer, item)
                for payload in ["optional[" + carrier(inner, "T") + "]",
                                carrier(inner, "optional[T]")]:
                    ty = carrier(outer, payload)
                    for expr in [whole, wrap(outer, wrap(inner, "true?id:id")),
                                 wrap(outer, "true?" + item + ":" + item),
                                 "true?" + whole + ":" + whole]:
                        for policy in ["default " + expr, "assigned " + expr + " on insert"]:
                            with self.subTest(ty=ty, policy=policy):
                                self.check_nested_policy(ty, policy)

    def check_nested_policy(self, ty, policy):
        body = ("record R[type T] {id:T x:" + ty + " " + policy + "} "
                "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                "query q(){select {Rows}}")
        path = "/virtual/nested.garns"
        docs = snapshots({path: parse_document("world App {" + body + "}" + ROOT, path)})
        for report in (docs.check(), docs.analyze(path)):
            self.assertEqual(report["exit_code"], 0, report["diagnostics"])
            self.assertEqual(report["dependent_obligations"], [])
        for world in graphs(body):
            for row, expected in [(world.find(("R",)), "T"),
                                  (world.resources()[0].row_type, "Integer")]:
                key, field = row.fields()
                leaf = field.declared_type
                for _ in range(ty.count("[")):
                    leaf = leaf.arguments[-1]
                self.assertEqual(key.declared_type.name, expected)
                self.assertEqual(leaf.identity, key.declared_type.identity)

    def test_nested_collection_policy_controls(self):
        ty = "object[Text,optional[list[T]]]"
        self.check_nested_policy(ty, "default {a=[(true?id:false?id:id)]}")
        for value, code in [
                ("{a=[true?id:Missing]}", "E_NAME"),
                ("{a=[false?Missing:id]}", "E_NAME"),
                ("{a=[1?id:id]}", "E_TYPE"),
                ('{a=[true?id:"bad"]}', "E_CONSTANT_OPERAND_TYPE"),
                ('{a=[false?"bad":id]}', "E_CONSTANT_OPERAND_TYPE"),
                ("{a=[id],a=[id]}", "E_DUPLICATE"),
                ("{a=[id],b=[true?id:Missing]}", "E_NAME"),
                ("{a=[id,1]}", "E_INCOMPLETE")]:
            body = ("record R[type T] {id:T x:" + ty + " default " + value + "} "
                    "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                    "query q(){select {Rows}}")
            with self.subTest(value=value), self.assertRaisesRegex(GraphError, code):
                graphs(body)

    def test_external_resource_use_syntax(self):
        for ty in ["external resource", "optional external resource",
                   "optional[external resource]", "(external resource)",
                   "list[external resource]", "set[external resource]",
                   "object[Text,external resource]", "external resource|Text",
                   "optional[list[external resource]]"]:
            body = ("record R {id:Text} resource Rows of R {identity(id) supplied use "
                    + ty + " as x} query q(){select {Rows}}")
            with self.subTest(ty=ty):
                for world in graphs(body):
                    row, = world.resources()
                    self.assertEqual(row.fields()[0].name, "id")
                    self.assertTrue(row.constraints())
                path = Path("/virtual/external.garns")
                doc = parse_document("world App {" + body + "}" + ROOT, str(path))
                graph = json.loads(from_documents({path: doc}, path).to_json())
                for kind in ["KW_EXTERNAL", "KW_RESOURCE"]:
                    token, = [node for node in graph["nodes"].values() if node.get("kind") == kind]
                    for attribute, wrong in [("kind", "NAME"), ("text", "wrong")]:
                        original = token[attribute]
                        token[attribute] = wrong
                        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                            from_graph_json(json.dumps(graph))
                        token[attribute] = original

    def test_optional_and_empty_generic_policies(self):
        for ty, value in [
                ("optional[optional[T]]", "id"),
                ("optional[optional[optional[T]]]", "id"),
                ("list[optional[optional[T]]]", "[id]"),
                ("optional[T]", "true?null:id"),
                ("optional[T]", "false?id:null"),
                ("list[optional[T]]", "[true?id:null]"),
                ("list[optional[T]]", "[false?null:id]"),
                ("list[T]", "[]"),
                ("list[T]", "true?[id]:[]"),
                ("list[T]", "false?[]:[id]"),
                ("object[Text,T]", "{}"),
                ("object[Text,T]", "true?{a=id}:{}"),
                ("object[Text,optional[list[T]]]", "{a=[]}"),
                ("list[list[list[T]]]", "[[[]]]"),
                ("list[object[Text,T]]", "[{}]"),
                ("list[optional[list[T]]]", "[true?null:[]]"),
                ("optional[list[T]]", "true?[]:null")]:
            for policy in ["default " + value, "assigned " + value + " on insert"]:
                with self.subTest(ty=ty, policy=policy):
                    self.check_nested_policy(ty, policy)

    def test_absence_cannot_prove_invalid_payloads(self):
        for field in [
                "z:optional[T] x:T default z",
                "z:optional[optional[T]] x:optional[T] default z",
                "x:list[T] default [true?id:null]",
                "x:list[T] default [false?null:id]",
                "x:object[Integer,T] default {}",
                "x:list[T] assigned {} on insert",
                "x:object[Text,T] assigned [] on insert",
                "x:list[T] default [1]"]:
            body = ("record R[type T] {id:T " + field + "} "
                    "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                    "query q(){select {Rows}}")
            with self.subTest(field=field), self.assertRaises(GraphError):
                graphs(body)
        for field in ["x:optional[T] default null", "x:list[T] default []",
                      "x:object[T,Integer] default {}"]:
            source = "module M[type T] {record R {" + field + "}}"
            report = snapshots({"a": parse_document(source, "a")}).check(True)
            self.assertEqual(report["exit_code"], 3)
            self.assertTrue(report["dependent_obligations"])

    def test_contextual_list_descendants(self):
        for ty, value in [
                ("list[optional[T]]", "[null]"),
                ("list[optional[T]]", "[null,id]"),
                ("list[object[Text,optional[T]]]", "[{a=null}]"),
                ("list[set[list[T]]]", "[{[]}]"),
                ("list[set[optional[T]]]", "[{null}]"),
                ("list[set[object[Text,T]]]", "[{{}}]")]:
            for policy in ["default " + value, "assigned " + value + " on insert"]:
                with self.subTest(ty=ty, policy=policy):
                    self.check_nested_policy(ty, policy)

    def test_symbolic_alias_arguments_and_target(self):
        for name, target, value in [
                ("ListOf", "list[U]", "[]"),
                ("Opt", "optional[U]", "null"),
                ("Dict", "object[Text,U]", "{}")]:
            for policy in ["", "default " + value, "assigned " + value + " on insert"]:
                body = ("alias " + name + "[type U]=" + target +
                        " record R[type T] {id:T x:" + name + "[T] " + policy + "} "
                        "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                        "query q(){select {Rows}}")
                path = "/virtual/alias.garns"
                doc = parse_document("world App {" + body + "}" + ROOT, path)
                docs = snapshots({path: doc})
                for report in [docs.check(True), docs.analyze(path)]:
                    self.assertEqual(report["exit_code"], 0, report)
                    self.assertEqual(report["dependent_obligations"], [])
                for world in graphs(body):
                    for row in [world.find(("R",)), world.resources()[0].row_type]:
                        key, field = row.fields()
                        alias = field.declared_type
                        self.assertEqual(alias.name, name)
                        arg, = alias.arguments
                        self.assertEqual(arg.identity, key.declared_type.identity)
                        self.assertEqual(alias.alias_target.name, target.split("[")[0])
                        self.assertEqual(alias.alias_target.arguments[-1].identity, arg.identity)

    def test_nested_alias_and_collection_policies(self):
        prefix = ("alias L[type U]=list[U] alias O[type U]=optional[U] "
                  "alias Flip[type A,type B]=object[B,A] alias Chain[type U]=L[U] ")
        def body(field):
            return (prefix + "record R[type T]{id:T x:" + field +
                    "} resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                    "query q(){select {Rows}}")

        for field in ["L[O[T]] default [null]", "list[O[T]] assigned [null,id] on insert",
                      "O[L[T]] default []", "Chain[T] default []", "Flip[T,Text] default {}"]:
            with self.subTest(field=field):
                source = body(field)
                doc = parse_document("world App {" + source + "}" + ROOT, "a")
                self.assertEqual(snapshots({"a": doc}).check(True)["exit_code"], 0)
                for world in graphs(source):
                    for row in [world.find(("R",)), world.resources()[0].row_type]:
                        key, value = row.fields()
                        ty = value.declared_type
                        if field.startswith("Flip"):
                            self.assertEqual(ty.arguments[0].identity, key.declared_type.identity)
                            self.assertEqual(ty.arguments[1].name, "Text")
                            self.assertEqual(ty.alias_target.arguments[0].name, "Text")
                            self.assertEqual(ty.alias_target.arguments[1].identity, key.declared_type.identity)

        for field in ["L[T] default [null]", "L[T] default {}", "L[T] default [Missing]",
                      "L[T] default [1]", "L[T,Text]", "Flip[T,0]", "L[Missing]",
                      "list[set[list[T]]] default [{[null],[]}]",
                      "list[set[list[T]]] assigned [{[],[Missing]}] on insert",
                      "list[set[list[T]]] default [{[id],{}}]"]:
            with self.subTest(field=field), self.assertRaises(GraphError):
                graphs(body(field))

    def test_external_supports_operands(self):
        for operand in ["external resource", "(external resource)", "list[external resource]"]:
            for slot in ["identity Id[V]", "identity(id) supplied use Boolean as x {default V}",
                         "identity(id) supplied use external resource as x requires V"]:
                with self.subTest(operand=operand, slot=slot):
                    body = ("alias Id[value n:Boolean]=Text record R {id:Text} resource Rows of R {"
                            + slot.replace("V", "supports(" + operand + ")")
                            + "} query q(){select {Rows}}")
                    for world in graphs(body):
                        row, = world.resources()
                        self.assertEqual(row.fields()[0].name, "id")
                        self.assertTrue(row.constraints())
                    path = Path("/virtual/supports.garns")
                    doc = parse_document("world App {" + body + "}" + ROOT, str(path))
                    graph = json.loads(from_documents({path: doc}, path).to_json())
                    for kind in ["KW_EXTERNAL", "KW_RESOURCE"]:
                        tokens = [n for n in graph["nodes"].values() if n.get("kind") == kind]
                        self.assertEqual(len(tokens), 1 + int("use external" in slot))
                        for token in tokens:
                            for attr, wrong in [("kind", "NAME"), ("text", "wrong")]:
                                original = token[attr]
                                token[attr] = wrong
                                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                                    from_graph_json(json.dumps(graph))
                                token[attr] = original


class AppliedFieldAliases(unittest.TestCase):
    declarations = ("alias Same[type U]=U alias Const[type U]=Text "
                    "alias L[type U]=list[U] alias Other[type U]=list[U] ")

    def views(self, fields, declarations=None, prefix=""):
        for order in [fields, fields[::-1]]:
            body = ((self.declarations if declarations is None else declarations)
                    + "record R[type T]{id:T " + " ".join(order) + "} "
                    "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                    "query z(){select {Rows}}")
            path = "/virtual/alias.garns"
            doc = parse_document(prefix + "world App {" + body + "}" + ROOT, path)
            docs = snapshots({path: doc})
            for report in docs.check(True), docs.analyze(path):
                self.assertEqual(report["exit_code"], 0, report["diagnostics"])
                self.assertFalse(report["dependent_obligations"])
            for world in graphs(body, prefix):
                for row, expected in [(world.find(("R",)), "T"),
                                      (world.resources()[0].row_type, "Integer")]:
                    types = {f.name: f.declared_type for f in row.fields()}
                    self.assertEqual(types["id"].name, expected)
                    yield types

    def test_declared_alias_and_unused_arguments(self):
        for t in self.views(["x:Same[T]", "y:Const[list[T]]", "z1:Const[Text]",
                             "a:L[T]", "b:(L[T])", "c:Other[T]", "d:L[T]"]):
            self.assertEqual(t["x"].name, "Same")
            self.assertEqual(t["x"].alias_target.identity, t["id"].identity)
            self.assertEqual(t["x"].arguments[0].identity, t["id"].identity)
            self.assertEqual(t["y"].arguments[0].name, "list")
            self.assertEqual(t["y"].arguments[0].arguments[0].identity, t["id"].identity)
            self.assertEqual(t["y"].alias_target.name, "Text")
            self.assertEqual(t["y"].alias_target.identity, t["z1"].alias_target.identity)
            self.assertNotEqual(t["y"].identity, t["z1"].identity)
            self.assertEqual(t["a"].name, "L")
            self.assertEqual(t["a"].identity, t["b"].identity)
            self.assertEqual(t["a"].identity, t["d"].identity)
            self.assertNotEqual(t["a"].identity, t["c"].identity)
            self.assertEqual(t["a"].alias_target.identity, t["c"].alias_target.identity)

    def test_alias_formals_follow_argument_order(self):
        for t in self.views(["x:Same[T]", "y:Flip[T,Text]"],
                            self.declarations + "alias Flip[type V,type W]=W "):
            for name, formals in [("x", ["U"]), ("y", ["V", "W"])]:
                alias = t[name]
                self.assertEqual([p.name for p, _ in alias.bindings], formals)
                self.assertEqual([a.identity for _, a in alias.bindings],
                                 [a.identity for a in alias.arguments])
                self.assertEqual(alias.arguments[0].identity, t["id"].identity)

    def test_unused_record_actuals(self):
        for field in ["Const[Box[T]]", "Const[list[Box[T]]]", "Const[Box[T]]|Integer"]:
            with self.subTest(field=field):
                for t in self.views([f"x:{field}"],
                                    "record Box[type V]{v:V} alias Const[type U]=Text "):
                    alias = t["x"].arguments[0][0] if "|" in field else t["x"]
                    arg, = alias.arguments
                    box = arg.arguments[0] if "list" in field else arg
                    self.assertEqual(box.name, "Box")
                    self.assertEqual(box.fields()[0].declared_type.identity, t["id"].identity)

    def test_plain_alias_declaration(self):
        for target in ["Text", "list[Integer]"]:
            body = (f"alias A={target} "
                    "record R[type T]{id:T x:A y:(A) z:A|Text} "
                    "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                    "query z(){select {Rows}}")
            for world in graphs(body):
                alias = world.find(("A",))
                for row in world.find(("R",)), world.resources()[0].row_type:
                    _, x, y, z = row.fields()
                    for ty in x.declared_type, y.declared_type, z.declared_type.arguments[0][0]:
                        self.assertEqual(ty.name, "A")
                        self.assertEqual(ty.identity, alias.identity)
                        self.assertEqual(ty.alias_target.identity, alias.alias_target.identity)

    def test_transparent_actuals_share_identity(self):
        for t in self.views(["a:Const[L[T]]", "b:Const[list[T]]",
                             "c:Const[list[L[T]]]", "d:Const[list[list[T]]]",
                             "e:Const[L[Integer]]", "f:Const[list[Integer]]"]):
            for first, second in [("a", "b"), ("c", "d"), ("e", "f")]:
                self.assertEqual(t[first].identity, t[second].identity)
                self.assertEqual(t[first].arguments[0].name, "list")
            self.assertEqual(t["a"].identity == t["e"].identity, t["id"].name == "Integer")

    def test_union_arms_retain_aliases(self):
        for t in self.views(["a:L[T]|Text", "b:Text|L[T]", "c:L[Integer]|Text",
                             "d:Text|L[Integer]", "e:Const[list[T]]|Text",
                             "f:Same[T|Text]", "g:L[T]"]):
            for name, pos in [("a", 0), ("b", 1), ("c", 0), ("d", 1), ("e", 0)]:
                self.assertEqual(t[name].name, "<type_union>")
                arms, = t[name].arguments
                self.assertEqual(len(arms), 2)
                self.assertEqual(arms[1-pos].name, "Text")
                alias = arms[pos]
                self.assertEqual(alias.name, "Const" if name == "e" else "L")
                arg, = alias.arguments
                if name == "e":
                    self.assertEqual(arg.arguments[0].identity, t["id"].identity)
                else:
                    self.assertEqual(alias.alias_target.arguments[0].identity, arg.identity)
                    if name in ("a", "b"):
                        self.assertEqual(alias.identity, t["g"].identity)
                    else:
                        self.assertEqual(arg.name, "Integer")
            self.assertEqual(t["f"].name, "Same")
            self.assertEqual(t["f"].alias_target.name, "<type_union>")

    def test_shared_and_separate_providers(self):
        prefix = "module P {public alias L[type U]=list[U]} "
        for t in self.views(["a:L[T]", "b:p.L[T]", "c:q.L[T]"],
                            "create P as p create P as q public shared inherit p ", prefix):
            self.assertEqual(t["a"].identity, t["b"].identity)
            self.assertNotEqual(t["a"].identity, t["c"].identity)

    def test_invalid_alias_inputs(self):
        for field in ["Const[Missing]", "Const[0]", "Const[T,T]", "L[]|Text", "L[T]|Missing"]:
            with self.subTest(field=field), self.assertRaises(GraphError):
                graphs(self.declarations + "record R[type T]{id:T x:" + field + "} "
                       "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                       "query z(){select {Rows}}")

    def test_import_rejects_invalid_alias_edges(self):
        path = Path("/virtual/alias.garns")
        source = ("world App {alias Same[type U]=U record R{id:Integer x:Same[Integer]} "
                  "resource Rows of R {identity(id) supplied unique(id)} "
                  "query z(){select {Rows}}}" + ROOT)
        encoded = from_documents({path: parse_document(source, str(path))}, path).to_json()
        self.assertEqual(from_graph_json(encoded).to_json(), encoded)
        graph = json.loads(encoded)
        applied, = [v for v in graph["nodes"].values()
                    if v.get("name") == "Same" and v.get("alias_target")]
        applied["bindings"] = applied["target_scopes"]
        with self.assertRaisesRegex(ValueError, "applied alias bindings"):
            from_graph_json(json.dumps(graph))
        for edge, wrong in [("argument", "Same"), ("target", "Same"),
                            ("target", "x"), ("target", "missing")]:
            graph = json.loads(encoded)
            nodes = graph["nodes"]
            key, = [k for k, v in nodes.items() if v.get("name") == "Same" and v.get("alias_target")]
            alias = nodes[key]
            ref = (alias["alias_target"] if edge == "target" else
                   nodes[alias["arguments"]["ref"]]["representation"]["items"][0])
            ref["ref"] = key if wrong == "Same" else next(
                (k for k, v in nodes.items() if v.get("name") == wrong), "n-0000000000000000")
            with self.subTest(edge=edge, wrong=wrong), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))

    def test_binder_and_consumer_identity(self):
        body = ("alias L[type U]=list[U] "
                "record R[type T]{id:T x:L[T]} record S[type T]{id:T x:L[T]} "
                "resource Rows of R[Integer] {identity(id) supplied unique(id)} "
                "resource Others of S[Integer] {identity(id) supplied unique(id)} "
                "query z(){select {Rows}}")
        for world in graphs(body):
            left, right = [world.find((name,)).fields()[1].declared_type for name in ("R", "S")]
            self.assertNotEqual(left.arguments[0].identity, right.arguments[0].identity)
            self.assertNotEqual(left.identity, right.identity)
            first, second = [r.row_type.fields()[1].declared_type for r in world.resources()]
            self.assertEqual(first.identity, second.identity)
            self.assertNotEqual(first.identity, left.identity)

    def test_indirect_argument_cycle_and_dangling_union_arm(self):
        path = Path("/virtual/indirect.garns")
        source = ("world App {alias Const[type U]=Text record R{id:Integer x:Const[list[Integer]]|Text} "
                  "resource Rows of R {identity(id) supplied unique(id)} "
                  "query z(){select {Rows}}}" + ROOT)
        encoded = from_documents({path: parse_document(source, str(path))}, path).to_json()
        self.assertEqual(from_graph_json(encoded).to_json(), encoded)
        graph = json.loads(encoded)
        nodes = graph["nodes"]
        key, = [k for k, v in nodes.items() if v.get("name") == "Const" and v.get("alias_target")]
        actual = nodes[nodes[key]["arguments"]["ref"]]["representation"]["items"][0]["ref"]
        item = nodes[nodes[actual]["arguments"]["ref"]]["representation"]["items"][0]
        item["ref"] = key
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(graph))
        field, = [k for k, v in nodes.items() if v.get("name") == "x"]
        graph = json.loads(encoded)
        for node in graph["nodes"].values():
            for item in node.get("representation", {}).get("items", []):
                if item.get("ref") == key:
                    item["ref"] = field
        with self.assertRaisesRegex(ValueError, "union alternative"):
            from_graph_json(json.dumps(graph))
        graph = json.loads(encoded)
        for node in graph["nodes"].values():
            for item in node.get("representation", {}).get("items", []):
                if item.get("ref") == key:
                    item["ref"] = "n-0000000000000000"
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(graph))
