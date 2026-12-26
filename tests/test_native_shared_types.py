"""Static module types keep their nominal identities across application graph import."""
import json
import unittest

from garns.resolved_graph import from_graph_json, resolve_application_sources


APP = """
world App {public create Use as part}
create App as app build mainBuild {world app}
"""
STAGE = "public enum Stage {Ready, Done}"
OTHER = f"module Other {{ {STAGE} }}\n"
FIELDS = "public record Event {id: Text stage: Shared.Stage backup: Other.Stage}"
CHANGE = """
public resource Events of Event {identity(id) supplied}
public operation change(event: identity[Events]) {
    effects {set event {stage = Shared.Stage.Ready}}
}
"""
CLOCK = """
public intent Instant: Integer requires $ >= 0
public intent Span: Integer requires $ >= 0
public operator +(Instant, Span): Instant
"""
DEFER = """
public record Event {id: Text start: Shared.Instant duration: Shared.Span}
public resource Events of Event {identity(id) supplied}
public operation defer(event: identity[Events], delay: Shared.Span) {
    effects {set event {start = event.start + delay}}
}
"""


def application(types, consumer, *, local=False):
    if local:
        return f"module Use {{ {types} {consumer.replace('Shared.', '')} }}" + APP
    return f"module Shared {{ {types} }} module Use {{ {consumer} }}" + APP


def expressions(body):
    yield body
    for child in body.children:
        yield from expressions(child)


class SharedTypeGraphs(unittest.TestCase):
    def round_trip(self, source):
        live = resolve_application_sources({"main": source}, "main")
        text = live.to_json()
        imported = from_graph_json(text)
        self.assertEqual(imported.to_json(), text)
        return live, imported

    def test_shared_enum_fields(self):
        source = OTHER + application(STAGE, FIELDS).replace(
            "create Use as part", "create Use as part public create Use as second"
        )
        for graph in self.round_trip(source):
            world, = graph.worlds()
            first = world.find(("part", "Event", "stage"))
            second = world.find(("second", "Event", "stage"))
            backup = world.find(("part", "Event", "backup")).declared_type
            stage = first.declared_type
            self.assertNotEqual(first.identity, second.identity)
            self.assertEqual(stage.identity, second.declared_type.identity)
            self.assertNotEqual(stage.identity, backup.identity)
            self.assertEqual([v.name for v in stage.variants()], ["Ready", "Done"])
            self.assertNotEqual(stage.variants()[0].identity, backup.variants()[0].identity)

    def test_qualified_variant(self):
        local_types = STAGE + " public enum Spare {Ready, Done}"
        local_fields = FIELDS.replace("Other.Stage", "Spare")
        sources = {
            "local": application(local_types, local_fields + CHANGE, local=True),
            "shared": OTHER + application(STAGE, FIELDS + CHANGE),
        }
        for case, source in sources.items():
            with self.subTest(case=case):
                live, imported = self.round_trip(source)
                for graph in (live, imported):
                    world, = graph.worlds()
                    stage = world.find(("part", "Event", "stage")).declared_type
                    body = world.find(("part", "change")).body
                    value, = (e for e in expressions(body)
                              if getattr(e, "referenced_declaration", None) is not None
                              and e.referenced_declaration.kind == "enum_variant")
                    self.assertEqual(value.result_type.identity, stage.identity)
                    self.assertEqual(value.referenced_declaration.identity, stage.variants()[0].identity)

                # Redirect both edges to the same spelling on the wrong enum.
                document = json.loads(live.to_json())
                nodes = document["nodes"]
                value, = (n for n in nodes.values() if "name_details" in n
                          and nodes[n["name_details"]["referenced_declaration"]["ref"]]["kind"]
                          == "enum_variant")
                backup = next(n for n in nodes.values() if n.get("name") == "backup")
                wrong = backup["details"]["declared_type"]
                variants = nodes[wrong["ref"]]["details"]["variants"]
                ready, _ = nodes[variants["ref"]]["representation"]["items"]
                value["name_details"]["referenced_declaration"] = ready
                value["result_type"] = wrong
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(document))

    def test_shared_operator(self):
        for local in (True, False):
            with self.subTest(local=local):
                live, imported = self.round_trip(application(CLOCK, DEFER, local=local))
                for graph in (live, imported):
                    world, = graph.worlds()
                    instant = world.find(("part", "Event", "start")).declared_type
                    span = world.find(("part", "Event", "duration")).declared_type
                    self.assertNotEqual(instant.identity, span.identity)
                    body = world.find(("part", "defer")).body
                    step, = (s for e in expressions(body) for s in getattr(e, "arithmetic", ()))
                    self.assertEqual((step.token, step.check_result), ("+", True))
                    self.assertEqual(step.left.identity, instant.identity)
                    self.assertEqual(step.right.identity, span.identity)
                    self.assertEqual(step.result.identity, instant.identity)
                document = json.loads(live.to_json())
                nodes = document["nodes"]
                step, = (s for n in nodes.values() for s in n.get("arithmetic", ()))
                rules = nodes[step["left"]["ref"]]["details"]["operators"]
                self.assertEqual(rules, [{"token": "+", "right": step["right"], "result": step["left"]}])
                rules[0]["right"] = step["left"]
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(document))

    def test_static_constant_carrier(self):
        source = application("public intent Count: Integer requires $ >= 0",
                             "public const Full: Shared.Count = 100")
        self.round_trip(source)

    def test_imported_vocabulary(self):
        source = OTHER + application(STAGE + CLOCK, FIELDS + CHANGE + DEFER.replace(
            "Event", "Timer").replace("event", "timer"))
        source = source.replace(f"module Shared {{ {STAGE + CLOCK} }}", "")
        files = {"main": 'import "common" as C select {Shared}\n' + source,
                 "common": "export module Shared {" + STAGE + CLOCK + "}"}
        text = resolve_application_sources(files, "main").to_json()
        self.assertEqual(from_graph_json(text).to_json(), text)

    def test_file_qualified_enum_replay(self):
        for selected, qualifier in [("", "A.Shared"), (" select {Shared as S}", "S")]:
            with self.subTest(qualifier=qualifier):
                imports = f'import "one" as A{selected}\nimport "two" as B\n'
                consumer = (FIELDS + CHANGE).replace("Shared.", qualifier + ".").replace(
                    "Other.Stage", "B.Shared.Stage")
                files = {"main": imports + "module Use {" + consumer + "}" + APP,
                         "one": "export module Shared {" + STAGE + "}",
                         "two": "export module Shared {" + STAGE + "}"}
                live = resolve_application_sources(files, "main")
                text = live.to_json()
                restored = from_graph_json(text)
                self.assertEqual(text, restored.to_json())
                world, = restored.worlds()
                a = world.find(("part", "Event", "stage")).declared_type
                b = world.find(("part", "Event", "backup")).declared_type
                self.assertNotEqual(a.identity, b.identity)
                for damage in ("destination", "variant"):
                    document = json.loads(text)
                    nodes = document["nodes"]
                    fields = {n["name"]: n["details"] for n in nodes.values()
                              if n.get("kind") == "field"}
                    wrong = fields["backup"]["declared_type"]
                    if damage == "destination":
                        fields["stage"]["declared_type"] = wrong
                    else:
                        variants = nodes[wrong["ref"]]["details"]["variants"]
                        value, = (n for n in nodes.values() if "name_details" in n
                                  and nodes[n["name_details"]["referenced_declaration"]["ref"]]["kind"]
                                  == "enum_variant")
                        value["name_details"]["referenced_declaration"] = nodes[
                            variants["ref"]]["representation"]["items"][0]
                        value["result_type"] = wrong
                    with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                        from_graph_json(json.dumps(document))

    def test_erased_shared_variant(self):
        for selected, qualifier in [(" select {Shared}", "Shared"), ("", "C.Shared"),
                                     (" select {Shared as S}", "S")]:
            with self.subTest(qualifier=qualifier):
                source = (FIELDS + CHANGE).replace("Shared.", qualifier + ".")
                files = {"common": "export module Shared {" + STAGE + "}",
                         "main": 'import "common" as C' + selected + '\n' + OTHER
                         + "module Use {" + source + "}" + APP}
                text = resolve_application_sources(files, "main").to_json()
                self.assertEqual(from_graph_json(text).to_json(), text)
                document = json.loads(text)
                nodes = document["nodes"]
                value, = (n for n in nodes.values() if "name_details" in n
                          and nodes[n["name_details"]["referenced_declaration"]["ref"]]["kind"]
                          == "enum_variant")
                head = nodes[value["children"]["ref"]]["representation"]["items"][0]
                for expression in (value, nodes[head["ref"]]):
                    del expression["name_details"]
                    expression.update(view="structural", result_type=None)
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(document))
