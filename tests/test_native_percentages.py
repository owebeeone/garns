"""Typed integer constants and commit-pinned reads on both graph routes."""
import json
import unittest
from fractions import Fraction

from garns.resolved_graph import resolve_application_sources, from_graph_json
from garns.resolved_graph.records import loads_records, dumps_records


SOURCE = """
module Meter {
 public intent Amount: Integer requires $ >= 0
 public intent Rate: Integer requires $ >= 0 and $ <= 100
 public intent Product: Integer requires $ >= 0
 public const Full: Rate = 100
 public operator *(Amount,Rate): Product
 public operator +(Amount,Amount): Amount
 public record R { id: Text used: Amount cap: Amount rate: Rate }
 public resource Rows of R {identity(id) supplied}
 requires task notify(id: Text)
 public query due() {from Rows as r where r.used * Full >= r.cap * r.rate show id = r.id}
 public operation add(r: identity[Rows], n: Amount) {
 effects {set r {used = r.used + n}}
 after_commit {if r.used * Full >= r.cap * r.rate {enqueue notify {id = r.id}}}
 }
}
world W { public create Meter as meter }
create W as w build mainBuild {world w}
"""


class Threshold(unittest.TestCase):
    def test_live_and_imported(self):
        graph = resolve_application_sources({"a": SOURCE}, "a")
        text = graph.to_json()
        restored = dumps_records(loads_records(text))
        self.assertEqual(json.loads(text), json.loads(restored))
        for app in (graph, from_graph_json(restored)):
            world, = app.worlds()
            scale = world.find(("meter", "Full"))
            self.assertEqual(scale.constant_value.value, 100)
            self.assertEqual(scale.base_type.name, "Rate")
            effects, after = world.find(("meter", "add")).body.children
            self.assertFalse(hasattr(effects, "bind_reads"))
            self.assertEqual(after.read_state, "committed")
            steps = []
            work = [after, world.find(("meter", "due")).body]
            while work:
                expr = work.pop()
                steps.extend(getattr(expr, "arithmetic", ()))
                work.extend(expr.children)
            self.assertEqual([(s.token, s.result.name, s.check_result) for s in steps],
                             [("*", "Product", True)] * 4)
            # A second writer commits before the notification runs. The first
            # change from 70 to 80 must not count the 10 twice or see 81.
            images = {1: 70, 2: 80, 3: 81}
            calls = []

            def read_at(commit, resource, identity):
                calls.append((commit, resource, identity))
                return images[commit]

            self.assertIsNone(after.bind_reads("rolled_back", None, read_at))
            for status, token in [("unknown", 2), ("committed", None)]:
                with self.assertRaises(ValueError):
                    after.bind_reads(status, token, read_at)
            self.assertEqual(calls, [])
            read = after.bind_reads("committed", 2, read_at)
            self.assertFalse(read("Rows", "r") * scale.constant_value.value >= 101 * 80)
            self.assertEqual(calls, [(2, "Rows", "r")])
            for limit in (0, 1, 100, 101, 2**80):
                for rate in range(101):
                    threshold = Fraction(limit * rate, 100)
                    floor = int(threshold)
                    for amount in (max(0, floor - 1), floor, floor + 1):
                        self.assertEqual(amount * scale.constant_value.value >= limit * rate,
                                         amount >= threshold)

    def test_invalid_evidence(self):
        text = resolve_application_sources({"a": SOURCE}, "a").to_json()
        for mutation in ("range", "erase", "phase", "erase_phase", "redirect"):
            graph = json.loads(text)
            nodes = graph["nodes"]
            full = next(n for n in nodes.values() if n.get("name") == "Full")
            if mutation == "range":
                nodes[full["constant_value"]["ref"]]["value"] = "101"
            elif mutation == "erase":
                full["constant_value"] = None
            elif mutation == "erase_phase":
                for expr in nodes.values():
                    if expr.get("syntax_kind") == "operation_section":
                        syntax = nodes[expr["syntax"]["ref"]]
                        parts = nodes[syntax["children"]["ref"]]["representation"]["items"]
                        if nodes[parts[0]["ref"]]["kind"] == "KW_AFTER_COMMIT":
                            syntax["kind"] = expr["syntax_kind"] = "grouped"
            elif mutation == "phase":
                next(n for n in nodes.values() if n.get("kind") == "KW_AFTER_COMMIT")["text"] = "effects"
            else:
                full["details"]["base_type"] = next(
                    n["details"]["base_type"] for n in nodes.values() if n.get("name") == "Rate")
            with self.subTest(mutation=mutation), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))
