"""Arithmetic obligations survive both graph representations."""
import json
import unittest

from garns.resolved_graph import from_graph_json, resolve_application_sources
from garns.resolved_graph.records import dumps_records, loads_records


SOURCE = """
module Clock {
    public intent Instant: Integer requires $ >= 0
    public intent Span: Integer requires $ >= 0
    public operator +(Instant, Span): Instant
    public record Event {id: Text start: Instant}
    public resource Events of Event {identity(id) supplied}
    public operation defer(event: identity[Events], delay: Span) {
        effects {set event {start = event.start + delay + delay}}
    }
}
world W { public create Clock as clock }
create W as w build mainBuild { world w }
"""


class ArithmeticGraphs(unittest.TestCase):
    def test_checked_steps(self):
        live = resolve_application_sources({"a": SOURCE}, "a")
        text = live.to_json()
        restored = dumps_records(loads_records(text))
        self.assertEqual(json.loads(text), json.loads(restored))
        for graph in (live, from_graph_json(restored)):
            world, = graph.worlds()
            work = [world.find(("clock", "defer")).body]
            steps = []
            while work:
                expr = work.pop()
                steps.extend(getattr(expr, "arithmetic", ()))
                work.extend(expr.children)
            self.assertEqual([(s.token, s.left.name, s.right.name, s.result.name,
                               s.check_result) for s in steps],
                             [("+", "Instant", "Span", "Instant", True)] * 2)

    def test_checked_table_is_required(self):
        live = resolve_application_sources({"a": SOURCE}, "a")
        for mutation in ("missing", "reversed", "result", "check", "duplicate"):
            graph = json.loads(live.to_json())
            nodes = graph["nodes"].values()
            rules = next(n["details"]["operators"] for n in nodes
                         if "operators" in n.get("details", {}))
            expr = next(n for n in nodes if "arithmetic" in n)
            step = expr["arithmetic"][0]
            if mutation == "missing":
                del expr["arithmetic"]
                expr["result_type"] = None
            elif mutation == "reversed":
                step["left"], step["right"] = step["right"], step["left"]
            elif mutation == "result":
                rules[0]["result"] = step["right"]
            elif mutation == "check":
                step["check_result"] = False
            else:
                rules.append(rules[0])
            with self.subTest(mutation=mutation), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))

    def test_removed_signature_and_fold(self):
        source = SOURCE.replace("public record", "public operator -(Span, Span): Span public record")
        for lhs in ("event.start", "now"):
            src = source.replace("delay: Span", "delay: Span, now: Instant").replace("event.start", lhs)
            graph = json.loads(resolve_application_sources({"a": src}, "a").to_json())
            nodes = graph["nodes"].values()
            del next(n for n in nodes if n.get("name") == "Instant")["details"]["operators"]
            expr = next(n for n in nodes if "arithmetic" in n)
            del expr["arithmetic"]
            expr["result_type"] = None
            with self.subTest(lhs=lhs), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))

    def test_redirected_parameter_projection(self):
        src = (SOURCE.replace("public operation", "public resource Others of Event "
                              "{identity(id) supplied} public operation")
               .replace("delay: Span", "other: identity[Others], delay: Span")
               .replace("effects", "require { event.start + delay >= other.start + delay } effects"))
        text = resolve_application_sources({"a": src}, "a").to_json()
        self.assertEqual(text, from_graph_json(text).to_json())
        graph = json.loads(text)
        nodes = graph["nodes"]

        def root(expr):
            children = nodes[expr["children"]["ref"]]["representation"]["items"]
            return nodes[children[0]["ref"]]

        projections = {nodes[n["projection"]["receiver"]["ref"]]["name"]: n
                       for n in nodes.values() if "projection" in n}
        original, replacement = projections["Others"], projections["Events"]
        original["projection"] = replacement["projection"]
        root(original)["result_type"] = root(replacement)["result_type"]
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(graph))
