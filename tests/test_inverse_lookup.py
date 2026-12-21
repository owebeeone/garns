"""Lookup is scoped to a use. Enumerating inverse declarations chooses no winner."""
import json
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import NameExpression, from_graph_json
from garns.resolved_graph.records import dumps_records, loads_records
from test_graph_publication import ROOT, walk

ROWS = "public record R {id:Text} public resource Rows of R {identity(id) supplied} "
CHILD = ("public record C {id:Text parent:identity[Rows] inverse kids} "
         "public resource Children of C {identity(id) supplied} ")
D = "module D {" + ROWS + "} create D as d "
P = "module P {" + CHILD.replace("[Rows]", "[d.Rows]") + "} "
READ = "query q(){select {Rows.kids}} "
EXTERNAL = "world App {" + READ.replace("Rows.", "d.Rows.") + "}" + ROOT


class InverseLookup(unittest.TestCase):
    def check(self, text, expected=None, **others):
        docs = snapshots({k: parse_document(v, k) for k, v in
                          {"main.garns": text, **others}.items()})
        reports = [docs.check(), docs.analyze("main.garns")]
        for report in reports:
            self.assertEqual([d["code"] for d in report["diagnostics"]],
                             [expected] if expected else [], report["diagnostics"])
        if expected:
            with self.assertRaisesRegex(ValueError, expected):
                docs.resolve("main.garns")
            return reports[1]["diagnostics"][0]
        return docs

    def views(self, docs, dependency):
        edges = docs.analyze("main.garns")["reference_edges"]
        self.assertEqual([(e["origin"]["name"], e["target"]["name"]) for e in edges],
                         [("q", dependency)])
        live = docs.resolve("main.garns")
        self.assertEqual(dumps_records(loads_records(live.to_json())), live.to_json())
        for graph in live, from_graph_json(live.to_json()):
            query = graph.world("App").find(("q",))
            selection, = [e for e in walk(query.body)
                          if isinstance(e, NameExpression) and e.syntax_kind == "path"]
            self.assertEqual(selection.target.name, dependency)
            yield query, selection

    def test_lookup_cardinality_and_precedence(self):
        two = CHILD + CHILD.replace("Children", "Siblings").replace("C", "Other")
        for query in (READ, "query q(p:identity[Rows]){select {p.kids}} "):
            for before in (True, False):
                def app(children, rows=ROWS):
                    body = query + children if before else children + query
                    return "world App {" + rows + body + "}" + ROOT
                self.check(app(""), "E_MEMBER")
                for q, path in self.views(self.check(app(CHILD)), "Children"):
                    self.assertEqual(path.result_type.name, "list")
                    identity, = path.result_type.arguments
                    self.assertEqual(identity.name, "identity")
                    self.assertEqual(identity.arguments[0].identity, path.target.identity)
                    self.assertEqual(path.children[-1].target.identity, path.target.fields()[1].identity)
                    if q.parameters:
                        self.assertEqual(path.children[0].target.identity, q.parameters[0].identity)
                diag = self.check(app(two), "E_INVERSE_AMBIGUOUS")
                self.assertTrue({"Children.parent", "Siblings.parent"} <=
                                {note["declaration"] for note in diag["related"]})
                for _, path in self.views(self.check(app(two, ROWS.replace("id:Text", "id:Text kids:Text"))), "Rows"):
                    self.assertEqual(path.result_type.name, "Text")
                    self.assertEqual(path.children[-1].target.identity, path.target.fields()[1].identity)
        self.check("world App {" + ROWS + two + "}" + ROOT)

    def test_public_and_hidden_providers(self):
        for creation in ("create P as p alias p as again",
                         "module X {public create P as p} create X as x",
                         "module X inherits P as base {} create X as x"):
            with self.subTest(creation=creation):
                list(self.views(self.check(D + P + creation + " " + EXTERNAL), "Children"))
        for creation in ("", "module X {private create P as p} create X as x",
                         "world Other {public create P as p} create Other as x",
                         "create D as other create P as p"):
            target = EXTERNAL.replace("d.Rows", "other.Rows") if "as other" in creation else EXTERNAL
            self.check(D + P + creation + " " + target, "E_MEMBER")

    def test_same_definition_distinct_instances(self):
        text = ("module Pair {" + ROWS + CHILD + "} create Pair as left create Pair as right "
                "world App {" + READ.replace("Rows.", "right.Rows.") + "}" + ROOT)
        for _, path in self.views(self.check(text), "Children"):
            self.assertEqual(path.target.path, ("right", "Children"))
            self.assertEqual(path.children[-1].target.relationship_target.path, ("right", "Rows"))

    def test_imported_instances_and_reexports(self):
        files = {"shared.garns": D.replace("create D", "export create D") + "export " + P,
                 "left0.garns": 'import "shared.garns" as Common export create Common.P as p',
                 "right.garns": 'import "shared.garns" as Common export create Common.P as p'}
        imports = ('import "shared.garns" as S import "left0.garns" as L '
                   'import "right.garns" as R ')
        main = imports + EXTERNAL.replace("d.Rows", "S.d.Rows")
        diag = self.check(main, "E_INVERSE_AMBIGUOUS", **files)
        self.assertTrue({"left0.garns", "right.garns"} <= {n["file"] for n in diag["related"]})
        for alternative in ('import "left0.garns" as L select {export p as again}',
                            'import "shared.garns" as Common create Common.P as p'):
            files["right.garns"] = alternative
            list(self.views(self.check(main, **files), "Children"))

    def test_damaged_query_links(self):
        text = "world App {" + ROWS + CHILD + "query q(p:identity[Rows]){select {p.kids}}}" + ROOT
        encoded = self.check(text).resolve("main.garns").to_json()
        for part in ("resource", "receiver", "postfix_part", "name", "type", "direction", "missing"):
            data = json.loads(encoded)
            nodes = data["nodes"]
            expr = next(n for n in nodes.values() if n.get("view") == "projection")
            if part == "type":
                expr["result_type"] = None
            elif part == "missing":
                del expr["projection"]
            elif part == "direction":
                expr["projection"]["inverse"] = False
            elif part in ("receiver", "resource"):
                expr["projection"][part] = expr["projection"]["receiver" if part == "resource" else "resource"]
            else:
                child = next(n for n in nodes.values() if n.get("view") == "name" and n["syntax_kind"] == part)
                wrong = next(k for k, n in nodes.items() if n.get("name") == "Rows")
                child["name_details"]["referenced_declaration"] = {"ref": wrong}
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(data))

    def test_inverse_on_resource_without_row(self):
        two = CHILD + CHILD.replace("Children", "Siblings").replace("C", "Other")
        for query in (READ, "query q(p:identity[Rows]){select {p.kids}}"):
            for children, error in (("", "E_MEMBER"), (CHILD, None), (two, "E_INVERSE_AMBIGUOUS")):
                text = "world App {public resource Rows {identity Text} " + children + query + "}" + ROOT
                result = self.check(text, error)
                if error is None:
                    edges = result.analyze("main.garns")["reference_edges"]
                    self.assertEqual([e["target"]["name"] for e in edges], ["Children"])

    def test_stripped_projection_and_qualified_reads(self):
        base = "world App {" + ROWS + CHILD + READ + "}" + ROOT
        for text in (base, base.replace("Rows.kids", "Rows.id"), base.replace("kids", "Children"),
                     base.replace(READ, "alias Children as kids " + READ),
                     D + P + "create P as p alias d.Rows as xyz " + EXTERNAL.replace("d.Rows", "xyz")):
            data = json.loads(self.check(text).resolve("main.garns").to_json())
            for expr in data["nodes"].values():
                if expr.get("view") == "projection":
                    expr["result_type"] = None
                elif expr.get("view") == "name" and expr["syntax_kind"] == "postfix_part":
                    expr["view"] = "structural"
                    del expr["name_details"]
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(data))
        for provider, member in (("d", "Rows"), ("d", "id"), ("Rows", "id")):
            text = ("module D {" + ROWS + "public alias Rows as id} create D as " + provider + " "
                    "world App {query q(){select {" + provider + "." + member + "}}}" + ROOT)
            list(self.views(self.check(text), "Rows"))

    def test_imported_alias_is_a_read_even_when_it_looks_like_a_field(self):
        files = {"f.garns": "module D {" + ROWS + "} export create D as d",
                 "bridge.garns": 'import "f.garns" as F export alias F.d.Rows as id'}
        for qualifier in ("Rows", "F"):
            text = 'import "bridge.garns" as ' + qualifier + " " + EXTERNAL.replace("d.Rows.kids", qualifier + ".id")
            for _, path in self.views(self.check(text, **files), "Rows"):
                self.assertIsNone(path.result_type)

    def test_unnamed_shared_provider_visibility_and_identity(self):
        main = 'import "f.garns" as F ' + EXTERNAL.replace("d.Rows", "F.d.Rows")
        data = D.replace("create D", "export create D") + P + "create P as p "
        def lookup(clause, extra="", error=None):
            file = data + "module X {" + clause + "} export create X as x " + extra
            return self.check(main, error, **{"f.garns": file})

        for clause in ("public shared inherit p", "public shared inherit p as visible"):
            for _, path in self.views(lookup(clause), "Children"):
                self.assertEqual(path.target.path, ("p", "Children"))
            diag = lookup(clause, "export create P as second", "E_INVERSE_AMBIGUOUS")
            self.assertTrue({"p", "second"} <= {n["declaration"] for n in diag["related"]})
            list(self.views(lookup(clause, "export alias p as again"), "Children"))
        for visibility in ("", "private ", "protected "):
            clause = visibility + "shared inherit p"
            lookup(clause, error="E_MEMBER")
            for _, path in self.views(lookup(clause, "export create P as second"), "Children"):
                self.assertEqual(path.target.path, ("second", "Children"))

    def test_ordinary_shared_resource_requires_visible_edges_at_every_hop(self):
        data = D.replace("create D", "export create D") + P + "create P as p "
        for visibility in ("public ", "private ", "protected ", ""):
            file = (data + "module X {" + visibility + "shared inherit p} export create X as x "
                    "module Y {public shared inherit x} export create Y as y")
            for provider in ("x", "y"):
                name = "F." + provider + ".Children"
                main = 'import "f.garns" as F ' + EXTERNAL.replace("d.Rows.kids", name)
                if visibility == "public ":
                    docs = self.check(main, **{"f.garns": file})
                    for _, path in self.views(docs, "Children"):
                        self.assertEqual(path.target.path, ("p", "Children"))
                else:
                    self.check(main, "E_MEMBER", **{"f.garns": file})

    def test_shared_diamond_and_unrelated_sibling(self):
        data = (D + P + "create P as p create P as other "
                "module X {public shared inherit p} create X as x "
                "module Z {public record Other {n:Text}} create Z as z ")
        main = 'import "f.garns" as F ' + EXTERNAL.replace("d.Rows.kids", "F.y.Children")
        for provider in ("p", "other", "z"):
            for order in ((provider, "x"), ("x", provider)):
                shares = " ".join("public shared inherit " + item for item in order)
                file = data + "module Y {" + shares + "} export create Y as y"
                if provider == "other":
                    self.check(main, "E_MEMBER", **{"f.garns": file})
                else:
                    for _, path in self.views(self.check(main, **{"f.garns": file}), "Children"):
                        self.assertEqual(path.target.path, ("p", "Children"))

    def test_world_inventory_follows_only_connected_shared_markers(self):
        prefix = (D + "module X {public shared inherit d} create X as x "
                  "world App {public shared inherit x ")
        for body in ("alias Parent=identity[Rows]", "query q(){select {Rows}}"):
            docs = self.check(prefix + body + "}" + ROOT)
            live = docs.resolve("main.garns")
            for graph in live, from_graph_json(live.to_json()):
                world = graph.world("App")
                rows, = world.resources()
                self.assertEqual(rows.path, ("d", "Rows"))
                if body.startswith("alias"):
                    target, = world.find(("Parent",)).alias_target.arguments
                else:
                    target, = [e.target for e in walk(world.find(("q",)).body)
                               if isinstance(e, NameExpression) and e.syntax_kind == "path"]
                self.assertEqual(target.identity, rows.identity)
            for name in ("x", "d"):
                doc = json.loads(live.to_json())
                nodes = doc["nodes"]
                world = next(n for n in nodes.values() if n.get("kind") == "world")
                batch = nodes[world["details"]["declarations"]["ref"]]
                items = batch["representation"]["items"]
                items.remove(next(item for item in items if nodes[item["ref"]].get("name") == name))
                batch["length"] = str(len(items))
                with self.assertRaisesRegex(ValueError, "unlinked shared"):
                    from_graph_json(json.dumps(doc))
