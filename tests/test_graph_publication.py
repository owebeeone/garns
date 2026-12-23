"""Checked graph contract exercised independently of historical language fixtures."""
import json
import re
import unittest
from pathlib import Path
from unittest.mock import patch

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import (Callable, NameExpression, from_documents,
                                  from_graph_json, resolve_application_sources)
from garns.resolved_graph.records import dumps_records, loads_records

ROOT = " create App as app build mainBuild {world app}"
ROWS = "record R {id:Text} resource Rows of R {identity(id) supplied unique(id)} "
QUERY = "world App {" + ROWS + "query q(){select {Rows}}}" + ROOT
DATA = ("module Data[type T] {public record Row {id:T} "
        "public resource Rows of Row {identity(id) supplied}} ")


def walk(node):
    yield node
    for child in node.children:
        yield from walk(child)


def targets(body):
    return [n.referenced_declaration for n in walk(body) if isinstance(n, NameExpression)]


class Publication(unittest.TestCase):
    def test_external_provider_order(self):
        sources = {
         "shared.garns": ("module D {public record R {id:Text} public resource Rows of R {identity(id) supplied}} "
                          "export create D as d export module P {public record Child {id:Text parent:identity[d.Rows] inverse kids} public resource Children of Child {identity(id) supplied}}"),
         "left0.garns": 'import "shared.garns" as Common export create Common.P as p',
         "right.garns": 'import "shared.garns" as Common export create Common.P as p',
         "main.garns": 'import "left0.garns" as L import "right.garns" as R world App {record A {a:identity[L.p.Children] b:identity[R.p.Children]}}'+ROOT,
        }

        for inputs in (sources, dict(reversed(sources.items()))):
            live = resolve_application_sources(inputs, "main.garns")
            wire = live.to_json()
            document = json.loads(wire)
            self.assertEqual(json.loads(dumps_records(loads_records(wire))), document)
            ids = sorted(document["nodes"])
            names = dict(zip(ids, reversed(ids)))
            renamed = re.sub(r'"(n-[0-9a-f-]+)"', lambda m: json.dumps(names[m[1]]), wire)
            for graph in (live, from_graph_json(wire), from_graph_json(renamed)):
                parents = [f.relationship_target.fields()[1]
                           for f in graph.world("App").find(("A",)).fields()]
                rows = parents[0].relationship_target
                self.assertEqual(rows.identity, parents[1].relationship_target.identity)
                self.assertNotEqual(parents[0].identity, parents[1].identity)
                self.assertEqual([f.identity for f in rows.inverse_fields()],
                                 [f.identity for f in parents])

        for invalid in (None, -1, 1, 2, 0.5, True):
            nodes = json.loads(wire)
            details = next(n["details"] for n in nodes["nodes"].values()
                           if n.get("details", {}).get("inverse_order") == 0)
            if invalid is None:
                del details["inverse_order"]
            else:
                details["inverse_order"] = invalid
            with self.assertRaises(ValueError):
                from_graph_json(json.dumps(nodes))
        next(n["details"] for n in document["nodes"].values()
             if n.get("view") == "relationship" and n["details"]["inverse"] is None)["inverse_order"] = 0
        with self.assertRaises(ValueError):
            from_graph_json(json.dumps(document))

    def views(self, source):
        live = from_documents({"a": parse_document(source, "a")}, "a")
        encoded = live.to_json()
        self.assertEqual(dumps_records(loads_records(encoded)), encoded)
        with patch("garns._snapshot.snapshots", side_effect=AssertionError):
            restored = from_graph_json(encoded)
            self.assertEqual(restored.to_json(), encoded)
            for graph in (live, restored):
                yield graph.world("App")

    def test_standalone_identity_alias_publication(self):
        for target in ("Rows", "d.Rows"):
            external = target == "d.Rows"
            provider = DATA.replace("Data[type T]", "Data").replace("id:T", "id:Text")
            prefix = provider + "create Data as d world App {" if external else "world App {" + ROWS
            alias = "alias Parent=identity[" + target + "] "
            for member in ("", "parent:Text", "identity parent:" + target, "parent:Parent"):
                if external and member == "parent:Parent":
                    # Computed alias reading a creation still fails before publication.
                    continue
                child = "record Child {" + member + "}" if member else ""
                for world in self.views(prefix + alias + child + "}" + ROOT):
                    ty = world.find(("Parent",)).alias_target
                    self.assertEqual(ty.name, "identity")
                    resource, = ty.arguments
                    self.assertEqual(resource.path, ("d" if external else "app", "Rows"))
                    if member and member != "parent:Text":
                        field, = world.find(("Child",)).fields()
                        self.assertEqual(field.relationship_target.identity, resource.identity)
                        self.assertEqual(field.declared_type.identity, ty.identity)

    def test_path_alias_uses_external_creation(self):
        source = (DATA + "create Data[Integer] as d create Data[Text] as e "
                  "world App {alias d.Rows as rr alias e.Rows as other "
                  "alias d.Rows as again}" + ROOT)
        for world in self.views(source):
            first, second, again = [world.find((name,)).alias_target
                                    for name in ("rr", "other", "again")]
            self.assertNotEqual(first.identity, second.identity)
            self.assertEqual(first.identity, again.identity)
            self.assertEqual([first.path, second.path], [("d", "Rows"), ("e", "Rows")])

    def test_checked_resource_writes(self):
        path = Path(__file__).parent / "backend_fixtures/atomic-writes.garns"
        source = path.read_text()
        docs = snapshots({"a": parse_document(source, "a")})
        self.assertTrue(docs.check()["complete"])
        report = docs.analyze("a")
        self.assertTrue(report["complete"], report["diagnostics"])
        edges = report["reference_edges"]
        self.assertEqual([e["target"]["name"] for e in edges], ["LeftRows", "RightRows"])
        for line, edge in enumerate(edges, 7):
            self.assertEqual(set(edge), {"origin", "target", "bindings", "signature", "location"})
            self.assertIsNone(edge["signature"])
            self.assertEqual(edge["bindings"], [])
            self.assertEqual(edge["location"], dict(file="a", line=line, column=17,
                                                    end_line=None, end_column=None))
            self.assertEqual(edge["origin"]["declaration"], "a:178:operation:writeBoth")
            self.assertEqual(edge["target"]["instance"],
                             ["a:367:instance:application", "a:345:instance:data"])
        for item in report["reference_inventory"]:
            self.assertEqual(item["accessed_targets"], ["mainBuild", "mainDeployment"])
        live = docs.resolve("a")
        for graph in live, from_graph_json(live.to_json()):
            world = graph.world("Application")
            op = world.find(("data", "writeBoth"))
            targets = [e.target.identity for e in walk(op.body)
                       if isinstance(e, NameExpression) and e.syntax_kind == "path"]
            self.assertEqual(targets, [world.find(("data", name)).identity
                                       for name in ("LeftRows", "RightRows")])
        for invalid in ('unknown="left"', 'id=1', 'id="left", id="again"'):
            text = source.replace('id="left"', invalid)
            docs = snapshots({"a": parse_document(text, "a")})
            for result in docs.check(), docs.analyze("a"):
                self.assertFalse(result["complete"], invalid)
                self.assertTrue(result["diagnostics"])

    def test_review_query(self):
        document = snapshots({"a": parse_document(QUERY, "a")})
        self.assertEqual(document.analyze("a")["exit_code"], 0)
        expected = resolve_application_sources({"a": QUERY}, "a").to_json()
        self.assertEqual(document.resolve("a").to_json(), expected)
        self.assertEqual(document.checked_graph("a").to_json(), expected)
        for world in self.views(QUERY):
            query = world.find(("q",))
            self.assertIsInstance(query, Callable)
            row, = targets(query.body)
            self.assertEqual(row.identity, world.resources()[0].identity)
            self.assertEqual(row.constraints()[0]["node"], "unique_clause")

    def test_dependency_and_view(self):
        for world in self.views(QUERY.replace("select", "depends {Rows} select")):
            self.assertEqual([r.identity for r in targets(world.find(("q",)).body)],
                             [world.find(("Rows",)).identity] * 2)
        source = ("world App {" + ROWS + "view V of R {key(id) select {from Rows show id=row.id}} "
                  "query q(){select {V}}}" + ROOT)
        for world in self.views(source):
            view, = targets(world.find(("q",)).body)
            self.assertEqual(view.identity, world.find(("V",)).identity)
            self.assertEqual(view.row_type.identity, world.find(("R",)).identity)
            self.assertEqual(view.keys[0]["node"], "collection_key")
            self.assertEqual(targets(view.body)[0].identity, world.resources()[0].identity)
        with self.assertRaisesRegex(ValueError, "E_NAME"):
            list(self.views(QUERY.replace("select {Rows}", "select {Missing}")))

    def test_captured_bases_and_provider_selection(self):
        source = (DATA + "module Sub inherits Data[Text] as stored {} world App {create Sub as one "
                  "create Sub as two query q() {select {one.Rows}}}" + ROOT)
        for world in self.views(source):
            one, two = world.resources()
            target, = targets(world.find(("q",)).body)
            self.assertEqual(one.identity, target.identity)
            self.assertNotEqual(one.identity, two.identity)
            self.assertEqual(one.bindings[0][1].name, "Text")
            self.assertEqual(one.fields()[0].declared_type.name, "Text")
        source = DATA + "create Data[Text] as d world App {query q() {select {d.Rows}}}" + ROOT
        for world in self.views(source):
            external, = targets(world.find(("q",)).body)
            self.assertEqual(external.path, ("d", "Rows"))
            self.assertEqual(external.row_type.fields()[0].declared_type.name, "Text")

    def test_variadic_bindings_and_naming(self):
        source = ('module Tag[value N:Text] {} module Data[...Ts] {record R {id:Text}\n'
                  'public resource Rows of R target_name Tag["row"] {identity(id) supplied}}\n'
                  'world App {create Data[Text,Integer] as d target_scope Tag["scope"]}' + ROOT)
        for world in self.views(source):
            rows, = world.resources()
            self.assertEqual(rows.origin["start"], source.index("resource Rows"))
            self.assertEqual([v.name for v in rows.bindings[0][1]], ["Text", "Integer"])
            self.assertEqual(rows.target_scopes[0].module.arguments[0].value, "scope")
            self.assertEqual(rows.target_name.module.arguments[0].value, "row")

    def test_native_postgresql_expression(self):
        from garns.backends.postgresql.probe.expressions import lower_expression
        source = ("world App {predicate IsLong(text:Text)=length(text)>3 "
                  "intent Label:Text requires IsLong($)}" + ROOT)
        for world in self.views(source):
            label = world.find(("Label",))
            self.assertEqual(label.base_type.name, "Text")
            sql = lower_expression(label.requires[0], validation_input="label")
            self.assertEqual(sql, '((char_length("label") > 3::numeric))')

    def test_reject_corrupt_graph(self):
        graph = resolve_application_sources({"a": QUERY}, "a")
        for field in ("target", "category", "syntax", "children", "type", "body"):
            with self.subTest(field=field):
                data = json.loads(graph.to_json())
                nodes = data["nodes"]
                expr = next(n for n in nodes.values() if n.get("view") == "name")
                query = next(n for n in nodes.values() if n.get("kind") == "query")
                if field == "target":
                    expr["name_details"]["referenced_declaration"] = expr["syntax"]
                elif field == "category":
                    record = next(key for key, n in nodes.items() if n.get("kind") == "record")
                    expr["name_details"]["referenced_declaration"] = {"ref": record}
                elif field == "syntax":
                    expr["syntax_kind"] = "number"
                elif field == "children":
                    expr["children"] = query["arguments"]
                elif field == "type":
                    expr["result_type"] = expr["name_details"]["referenced_declaration"]
                else:
                    query["details"]["body"] = expr["syntax"]
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(data))

    def test_external_view_provider(self):
        data = DATA.replace("supplied}}", "supplied} public view V of Row "
                            "{key(id) select {from Rows show id=row.id}}}")
        source = (data + "create Data[Text] as d world App {query q() {select {d.V}} "
                  "query other() {select {d.Rows}}}" + ROOT)
        for world in self.views(source):
            view, = targets(world.find(("q",)).body)
            rows, = targets(world.find(("other",)).body)
            self.assertEqual(view.path, ("d", "V"))
            self.assertEqual(rows.path, ("d", "Rows"))
            self.assertEqual(targets(view.body)[0].identity, rows.identity)
            self.assertEqual(view.row_type.identity, rows.row_type.identity)
            self.assertEqual(view.row_type.fields()[0].declared_type.name, "Text")
            self.assertEqual(world.resources(), ())

    def test_redirected_input(self):
        source = ("world App {predicate IsLong(text:Text)=length(text)>3 "
                  "intent Label:Text requires IsLong($) intent Other:Text requires IsLong($)}" + ROOT)
        for world in self.views(source):
            for name in ("Label", "Other"):
                intent = world.find((name,))
                owner, = [v.validation_owner for v in walk(intent.requires[0])
                          if hasattr(v, "validation_owner")]
                self.assertEqual(intent.identity, owner.identity)
        data = json.loads(resolve_application_sources({"a": source}, "a").to_json())
        first, second = [n["validation_input"] for n in data["nodes"].values()
                         if n.get("view") == "validation_input"]
        first["validation_owner"] = second["validation_owner"]
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(data))

    def test_runtime_parameter_contract(self):
        for template in ("default %s", "{default %s}"):
            for value in ('"valid"', 'missing', '1'):
                with self.subTest(template=template, value=value):
                    source = ("world App {predicate IsLong(text:Text " + template % value +
                              ")=length(text)>3 intent Label:Text requires IsLong(text=$)}" + ROOT)
                    doc = snapshots({"a": parse_document(source, "a")})
                    report = doc.analyze("a")
                    if value == '"valid"':
                        self.assertEqual(report["exit_code"], 0)
                        for world in self.views(source):
                            self.assertEqual(world.find(("IsLong",)).parameters[0].name, "text")
                    else:
                        self.assertFalse(report["passed"])
                        with self.assertRaises(ValueError):
                            doc.resolve("a")
        for expr in ("1", "IsLong(y=$)", "IsLong(text=1)"):
            source = ("world App {predicate IsLong(text:Text)=length(text)>3 "
                      "intent Label:Text requires " + expr + "}" + ROOT)
            with self.assertRaises(ValueError):
                resolve_application_sources({"a": source}, "a")

    def test_callable_local_edges(self):
        from garns.backends.postgresql.probe.expressions import lower_expression
        source = ("world App {predicate IsLong(text:Text)=length(text)>3 "
                  "predicate IsShort(text:Text)=length(text)<4 "
                  "intent Label:Text requires IsLong($) intent Other:Text requires IsShort($)}" + ROOT)
        for world in self.views(source):
            for name, predicate, operation in [("Label", "IsLong", "> 3"), ("Other", "IsShort", "< 4")]:
                function = world.find((predicate,))
                param, = targets(function.body)
                self.assertEqual(function.parameters[0].identity, param.identity)
                expression, = world.find((name,)).requires
                self.assertEqual(lower_expression(expression, validation_input="label"),
                                 '((char_length("label") ' + operation + '::numeric))')
        encoded = resolve_application_sources({"a": source}, "a").to_json()
        for damage in ("foreign", "remove input", "remove reference", "redirect call",
                       "orphan", "erase literal", "erase untyped literal"):
            with self.subTest(damage=damage):
                data = json.loads(encoded)
                nodes = data["nodes"].values()
                refs = [n for n in nodes if n.get("view") == "name"]
                if damage == "foreign":
                    refs[0]["name_details"] = refs[1]["name_details"]
                elif damage == "orphan":
                    fn = next(n for n in nodes if n.get("name") == "IsShort")
                    fn["details"]["parameters"] = fn["arguments"]
                elif damage.startswith("erase"):
                    literal = next(n for n in nodes if n.get("view") == "literal")
                    del literal["literal"]
                    literal["view"] = "structural"
                    if damage == "erase untyped literal":
                        literal["result_type"] = None
                elif damage == "redirect call":
                    calls = [n["call"] for n in nodes if n.get("view") == "call"]
                    fn = [c for c in calls if data["nodes"][c["callee"]["ref"]]["kind"] == "predicate"]
                    fn[0]["callee"] = fn[1]["callee"]
                else:
                    part = (next(n for n in nodes if n.get("view") == "validation_input")
                            if damage == "remove input" else refs[0])
                    del part["validation_input" if damage == "remove input" else "name_details"]
                    part["view"] = "structural"
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(data))

    def test_invalid_runtime_string_stops_before_publication(self):
        prefix = "world App {predicate IsLong(text:Text)=text=="
        for token in ('"a\tb"', '"a\x01b"', r'"\ud800"', r'"\udc00"'):
            source = prefix + token + " intent Label:Text requires IsLong($)}" + ROOT
            docs = snapshots({"a": parse_document(source, "a")})
            error, = docs.analyze("a")["diagnostics"]
            self.assertEqual((error["code"], error["line"], error["column"]),
                             ("E_CONSTANT_INVALID_VALUE", 1, len(prefix) + 1))
            with self.assertRaisesRegex(ValueError, "E_CONSTANT_INVALID_VALUE"):
                docs.resolve("a")

    def test_runtime_string_literals(self):
        from garns.backends.postgresql.probe.expressions import lower_expression

        def sql(graph):
            expression, = graph.world("App").find(("Label",)).requires
            return lower_expression(expression, validation_input="label")

        for token, text in [(r'"a\tb"', "a\tb"), (r'"a\u0009b"', "a\tb"),
                            ('"xyz"', "xyz"), ('""', ""), (r'"e\u0301"', "é"),
                            (r'"a\"b"', 'a"b')]:
            with self.subTest(token=token):
                source = ("world App {predicate IsLong(text:Text)=text==" + token +
                          " intent Label:Text requires IsLong($)}" + ROOT)
                live = resolve_application_sources({"a": source}, "a")
                expected = f"""(("label" = E'{text}'))"""
                self.assertEqual(sql(live), expected)
                encoded = live.to_json()
                self.assertEqual(sql(from_graph_json(encoded)), expected)
                data = json.loads(encoded)
                literal = next(n for n in data["nodes"].values()
                               if n.get("syntax_kind") == "string")
                literal["result_type"] = None
                self.assertEqual(sql(from_graph_json(json.dumps(data))), expected)
                del literal["literal"]
                literal["view"] = "structural"
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(data))

    def test_runtime_literal_edges(self):
        source = ('world App {predicate P(text:Text)=text=="ok" and length(text)>3 '
                  'and true or false intent Label:Text requires P($)}' + ROOT)
        encoded = resolve_application_sources({"a": source}, "a").to_json()
        for kind in ("string", "number", "true", "false"):
            for damage in ("erase", "erase untyped", "wrong value", "wrong value untyped",
                           "missing payload", "wrong type"):
                with self.subTest(kind=kind, damage=damage):
                    data = json.loads(encoded)
                    literals = {n["syntax_kind"]: n for n in data["nodes"].values()
                                if n.get("view") == "literal"}
                    part = literals[kind]
                    other = literals["number" if kind == "string" else "string"]
                    if damage.endswith("untyped"):
                        part["result_type"] = None
                    if damage.startswith("erase"):
                        del part["literal"]
                        part["view"] = "structural"
                    elif damage.startswith("wrong value"):
                        part["literal"] = other["literal"]
                    elif damage == "missing payload":
                        del part["literal"]
                    else:
                        part["result_type"] = other["result_type"]
                    with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                        from_graph_json(json.dumps(data))

    def test_relationship_fields_and_inverse_index(self):
        source = ('world App {record Child {parent:identity[Rows] inverse children deletion cascade '
                  'other:identity[Rows] identity backup:Rows {optional inverse history.items deletion policy.keep}} '
                  + ROWS + '}' + ROOT)
        checked = snapshots({"a": parse_document(source, "a")})
        analysis = checked.analyze("a")
        self.assertTrue(analysis["complete"])
        self.assertEqual(len(analysis["relationships"]), 3)
        expected = resolve_application_sources({"a": source}, "a").to_json()
        self.assertEqual(checked.resolve("a").to_json(), expected)
        for world in self.views(source):
            rows = world.find(("Rows",))
            parent, other, backup = world.find(("Child",)).fields()
            self.assertEqual((parent.inverse, parent.deletion), ("children", "cascade"))
            self.assertEqual((other.inverse, other.deletion), (None, None))
            self.assertEqual((backup.inverse, backup.deletion), ("history.items", "policy.keep"))
            self.assertTrue(backup.relationship_optional)
            self.assertFalse(parent.relationship_optional)
            for field in (parent, other, backup):
                self.assertEqual(field.declared_type.name, "identity")
                self.assertEqual(field.declared_type.identity, parent.declared_type.identity)
                target, = field.declared_type.arguments
                self.assertEqual(target.identity, rows.identity)
                self.assertEqual(field.relationship_target.identity, rows.identity)
                self.assertEqual(world.find(("Child", field.name)).identity, field.identity)
            self.assertEqual([f.identity for f in rows.inverse_fields()], [backup.identity, parent.identity])
            plain, = rows.fields()
            self.assertEqual((plain.relationship_target, plain.inverse, plain.deletion), (None, None, None))

    def test_relationship_instances_and_cycles(self):
        source = ('module Data {record R {id:Text parent:identity[Rows] inverse children deletion cascade} '
                  'resource Rows of R {identity(id) supplied}} '
                  'world App {create Data as one create Data as two}' + ROOT)
        for world in self.views(source):
            types = set()
            for component in ("one", "two"):
                rows = world.find((component, "Rows"))
                parent = rows.fields()[1]
                types.add(parent.declared_type.identity)
                self.assertEqual(parent.relationship_target.identity, rows.identity)
                self.assertEqual([f.identity for f in rows.inverse_fields()], [parent.identity])
            self.assertEqual(len(types), 2)
        source = ('world App {record A {id:Text b:identity[Bs] inverse related} '
                  'resource As of A {identity(id) supplied} record B {id:Text a:identity[As] inverse related} '
                  'resource Bs of B {identity(id) supplied}}' + ROOT)
        for world in self.views(source):
            a, b = world.resources()
            self.assertEqual(a.fields()[1].relationship_target.identity, b.identity)
            self.assertEqual(b.inverse_fields()[0].identity, a.fields()[1].identity)
            self.assertEqual(b.fields()[1].relationship_target.identity, a.identity)

    def test_reject_corrupt_relationship_imports(self):
        source = ('world App {' + ROWS + 'resource Others of R {identity(id) supplied} '
                  'record Child {parent:identity[Rows] inverse children deletion cascade}}' + ROOT)
        text = resolve_application_sources({"a": source}, "a").to_json()
        for damage in ("absent", "dangling", "wrong kind", "wrong resource", "wrong type",
                       "empty inverse", "invalid deletion", "optional", "missing property", "stripped"):
            with self.subTest(damage=damage):
                nodes = (data := json.loads(text))["nodes"]
                names = {n["name"]: {"ref": i} for i, n in nodes.items() if n["tag"] == "declaration"}
                field = nodes[names["parent"]["ref"]]
                edge = field["details"]
                if damage == "absent":
                    del edge["target"]
                elif damage == "dangling":
                    edge["target"] = {"ref": "n-0000000000000000"}
                elif damage == "wrong kind":
                    edge["target"] = names["R"]
                elif damage == "wrong resource":
                    edge["target"] = names["Others"]
                elif damage == "wrong type":
                    edge["declared_type"] = names["Text"]
                elif damage == "empty inverse":
                    edge["inverse"] = ""
                elif damage == "invalid deletion":
                    edge["deletion"] = "policy..cascade"
                elif damage == "optional":
                    edge["optional"] = 1
                elif damage == "missing property":
                    del edge["deletion"]
                else:
                    field["view"] = "field"
                    field["details"] = {"declared_type": edge["declared_type"]}
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(data))

    def test_relationship_alias_and_checked_modifiers(self):
        source = ('world App {' + ROWS + 'alias Parent=identity[Rows] '
                  'record Child {parent:Parent inverse children}}' + ROOT)
        for world in self.views(source):
            parent = world.find(("Child", "parent"))
            self.assertEqual(parent.declared_type.identity, world.find(("Parent",)).alias_target.identity)
            self.assertEqual(parent.relationship_target.identity, world.find(("Rows",)).identity)
        for world in self.views(source.replace("inverse children", "inverse children immutable")):
            parent = world.find(("Child", "parent"))
            self.assertEqual(parent.inverse, "children")
            self.assertEqual(parent.relationship_target.identity, world.find(("Rows",)).identity)

    def test_relationship_names_are_not_modifiers(self):
        for name in ("inverse", "deletion"):
            with self.subTest(name=name):
                source = "world App {" + ROWS + "record Child {" + name + ":identity[Rows]}}" + ROOT
                analysis = snapshots({"a": parse_document(source, "a")}).analyze("a")
                self.assertEqual(analysis["relationships"][0]["properties"], {})
                for world in self.views(source):
                    field = world.find(("Child", name))
                    self.assertEqual((field.inverse, field.deletion), (None, None))
                    self.assertEqual(field.relationship_target.inverse_fields(), ())

    def test_relationship_through_resource_alias(self):
        for declaration in ("parent:identity[Target] inverse kids", "identity parent:Target {inverse kids}"):
            with self.subTest(declaration=declaration):
                source = "world App {" + ROWS + "alias Target=Rows record Child {" + declaration + "}}" + ROOT
                for world in self.views(source):
                    field = world.find(("Child", "parent"))
                    target = world.find(("Rows",))
                    self.assertEqual(world.find(("Target",)).alias_target.identity, target.identity)
                    self.assertEqual(field.relationship_target.identity, target.identity)
                    self.assertEqual(field.inverse, "kids")
                    self.assertEqual([f.identity for f in target.inverse_fields()], [field.identity])

    def test_alias_cannot_hide_stripped_relationship(self):
        source = ("world App {" + ROWS + "alias Parent=identity[Rows] "
                  "record Child {parent:Parent inverse children}}" + ROOT)
        data = json.loads(resolve_application_sources({"a": source}, "a").to_json())
        nodes = data["nodes"]
        alias = next(i for i, n in nodes.items() if n.get("name") == "Parent")
        field = next(n for n in nodes.values() if n.get("name") == "parent")
        field["view"] = "field"
        field["details"] = {"declared_type": {"ref": alias}}
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(data))

    def test_import_rejects_split_identity_applications(self):
        source = ("world App {" + ROWS +
                  "record Child {parent:identity[Rows] inverse a other:identity[Rows] inverse b}}" + ROOT)
        live = resolve_application_sources({"a": source}, "a")
        for graph in (live, from_graph_json(live.to_json())):
            first, second = graph.world("App").find(("Child",)).fields()
            self.assertEqual(first.declared_type.identity, second.declared_type.identity)
        for name, fresh in (("parent", "n-000000000000001f"), ("other", "n-0000000000000000")):
            data = json.loads(live.to_json())
            nodes = data["nodes"]
            ref = next(n["details"]["declared_type"] for n in nodes.values() if n.get("name") == name)
            nodes[fresh] = nodes[ref["ref"]]
            ref["ref"] = fresh
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(data))

    def test_inverse_order_for_identical_field_paths_and_origins(self):
        sources = {
            "shared.garns": ("module D {public record R {id:Text} public resource Rows of R {identity(id) supplied}} "
                             "create D as d export world App {record Child {parent:identity[d.Rows] inverse kids}}"),
            "left12.garns": 'import "shared.garns" as Common export create Common.App as app',
            "right.garns": 'import "shared.garns" as Common export create Common.App as app',
            "main.garns": ('import "left12.garns" as L import "right.garns" as R '
                           'build mainBuild {world L.app} deployment mainDeployment {world R.app}'),
        }
        live = resolve_application_sources(sources, "main.garns")
        for graph in (live, from_graph_json(live.to_json())):
            parents = [w.find(("Child", "parent")) for w in graph.worlds()]
            self.assertEqual(len(parents), 2)
            self.assertEqual(parents[0].path, parents[1].path)
            self.assertNotEqual(parents[0].identity, parents[1].identity)
            inverse = parents[0].relationship_target.inverse_fields()
            self.assertEqual([f.identity for f in inverse], [f.identity for f in parents])

    def test_import_rejects_relationship_swaps_between_identically_named_worlds(self):
        sources = {
            "shared.garns": "export world App {" + ROWS + "record Child {parent:identity[Rows] inverse kids}}",
            "left.garns": 'import "shared.garns" as Common export create Common.App as app',
            "right.garns": 'import "shared.garns" as Common export create Common.App as app',
            "main.garns": ('import "left.garns" as L import "right.garns" as R '
                           'build mainBuild {world L.app} deployment mainDeployment {world R.app}'),
        }
        live = resolve_application_sources(sources, "main.garns")
        for graph in (live, from_graph_json(live.to_json())):
            first, second = graph.worlds()
            self.assertEqual(first.path, second.path)
            for world in (first, second):
                field = world.find(("Child", "parent"))
                self.assertEqual(field.relationship_target.identity, world.find(("Rows",)).identity)
        data = json.loads(live.to_json())
        a, b = [n for n in data["nodes"].values() if n.get("view") == "relationship"]
        a["details"], b["details"] = b["details"], a["details"]
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(data))

    def test_relationship_shared_and_external_providers(self):
        source = ('module P {public record R {id:Text} public resource Rows of R {identity(id) supplied}} '
                  'create P as p world App {shared inherit p record C {parent:identity[Rows] inverse kids}} '
                  'world Second {shared inherit p record D {parent:identity[Rows] inverse other}} '
                  'create App as a create Second as b build mainBuild {world a} deployment mainDeployment {world b}')
        for program in (source, source.replace('shared inherit p record D {parent:identity[Rows]',
                                               'record D {parent:identity[p.Rows]')):
            live = resolve_application_sources({"a": program}, "a")
            for graph in (live, from_graph_json(live.to_json())):
                first = graph.world("App").find(("C", "parent"))
                second = graph.world("Second").find(("D", "parent"))
                self.assertEqual(first.relationship_target.identity, second.relationship_target.identity)
                self.assertEqual([f.inverse for f in first.relationship_target.inverse_fields()], ["kids", "other"])


class DerivedPublication(unittest.TestCase):
    source = (Path(__file__).parent / "backend_fixtures/derived-scalar.garns").read_text()

    def test_derived_member_belongs_to_its_record_instance(self):
        src = self.source.replace("Data as data", "Data as data public create Data as other")
        session = snapshots({"a": parse_document(src, "a")})
        self.assertTrue(session.check()["passed"])
        self.assertTrue(session.analyze("a")["passed"])
        live = session.resolve("a")
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("Application")
            for instance in ("data", "other"):
                row = world.find((instance, "Row"))
                self.assertEqual([f.name for f in row.fields()], ["id", "value"])
                derived = world.find((instance, "Row", "doubled"))
                self.assertIsInstance(derived, Callable)
                self.assertEqual(derived.body.result_type.name, "Integer")
                self.assertEqual([n.target.identity for n in walk(derived.body)
                                  if isinstance(n, NameExpression)], [row.fields()[1].identity] * 2)

        for mutation in ("redirect", "body", "type", "view", "category", "bypass"):
            payload = json.loads(live.to_json())
            nodes = payload["nodes"]
            value, other = [next(k for k, n in nodes.items()
                                 if n.get("path") == ["application", instance, "Row", "value"])
                            for instance in ("data", "other")]
            read = next(n for n in nodes.values()
                        if n.get("name_details", {}).get("referenced_declaration") == {"ref": value})
            derived = next(n for n in nodes.values() if n.get("kind") == "derived")
            if mutation in ("category", "bypass"):
                next(n for n in nodes.values()
                     if n.get("path") == ["application", "data", "Row", "doubled"])["kind"] = "function"
                if mutation == "bypass":
                    for n in nodes.values():
                        if n.get("name_details", {}).get("referenced_declaration") == {"ref": value}:
                            n["name_details"]["referenced_declaration"]["ref"] = other
            elif mutation == "redirect":
                read["name_details"]["referenced_declaration"]["ref"] = other
            elif mutation == "body":
                derived["details"]["body"] = None
            elif mutation == "type":
                read["result_type"] = None
            else:
                derived["view"] = "plain"
            with self.subTest(mutation=mutation), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(payload))

    def test_invalid_derived_members(self):
        for old, new, code in (("value + value", "value + missing", "E_MEMBER"),
                               ("value + value", 'value + "x"', "E_TYPE"),
                               ("doubled: Integer", "doubled: Text", "E_TYPE")):
            src = self.source.replace(old, new)
            session = snapshots({"a": parse_document(src, "a")})
            for report in (session.check(), session.analyze("a")):
                self.assertFalse(report["passed"])
                self.assertEqual(report["diagnostics"][0]["code"], code)

    def test_derived_arithmetic_structure(self):
        for expr, kind in (("value + value", "sum"), ("value * value", "product"),
                           ("-(value - value) + value * value / value % value", None)):
            src = self.source.replace("value + value", expr)
            raw = resolve_application_sources({"a": src}, "a").to_json()
            from_graph_json(raw)
            if kind is None:
                continue
            for mutation in ("missing", "text", "token"):
                payload = json.loads(raw)
                nodes = payload["nodes"]
                syntax = next(n for n in nodes.values() if n.get("kind") == kind)
                seq = nodes[syntax["children"]["ref"]]
                items = seq["representation"]["items"]
                op = items[1]["ref"]
                if mutation == "missing":
                    del nodes[op], items[1]
                    seq["length"] = "2"
                elif mutation == "text":
                    nodes[op]["text"] = "and"
                else:
                    nodes[op]["kind"] = "DIV"
                with self.subTest(kind=kind, mutation=mutation), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(payload))
