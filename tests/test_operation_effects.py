"""Check operation effects against the same library and selected source."""
import json
import unittest

from garns import parse_document
from garns._reports import validate_report
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


ROWS = """record R {id:Integer title:Text stamp:optional Text}
resource Rows of R {identity(id) supplied}
"""
CLOCK = """signature Clock {function now():Text function mark(label:Text):null}
requires context clock:Clock
"""
TASK = "requires task notify(key:Integer) "


class OperationEffects(unittest.TestCase):
    def verify(self, section, *, extra="", code=None, targets=(), wire=True, prefix=ROWS):
        body = prefix + extra + "operation write(r:identity[Rows], title:Text) {" + section + "}"
        source = "world W {" + body + "} create W as w build mainBuild {world w}"
        for selected_first in (False, True):
            d = snapshots({"a": parse_document(source, "a")})
            checks = [d.check, lambda: d.analyze("a")]
            if selected_first:
                checks.reverse()
            for run in checks * 2:
                rep = run()
                with self.subTest(section=section, mode=rep["mode"], selected_first=selected_first):
                    if code:
                        self.assertEqual(rep["exit_code"], 1)
                        self.assertIn(code, [x["code"] for x in rep["diagnostics"]])
                    else:
                        self.assertEqual(rep["diagnostics"], [])
                        self.assertFalse(rep["dependent_obligations"])
                        if rep["mode"] == "analysis":
                            self.assertCountEqual(
                                [e["target"]["name"] for e in rep["reference_edges"]
                                 if e["origin"]["name"] == "write"], targets)
            if code:
                with self.assertRaisesRegex(ValueError, code):
                    d.checked_graph("a")
            elif not wire:
                # Signatures, tasks and enums are independently unsupported by publication.
                with self.assertRaisesRegex(ValueError, "E_GRAPH_UNSUPPORTED"):
                    d.checked_graph("a")
            else:
                raw = d.checked_graph("a").to_json()
                self.assertEqual(from_graph_json(raw).to_json(), raw)
                nodes = json.loads(raw)["nodes"].values()
                self.assertTrue(any(n.get("syntax_kind") == "operation_body" for n in nodes))

    def test_static_constructor_control(self):
        self.verify('effects {new Rows {id=1,title="ok"}}', targets=["Rows"])
        self.verify('effects {new Rows {id=1,title=missing}}', code="E_NAME")
        self.verify('effects {new Rows {id=1,title="a",title="b"}}', code="E_DUPLICATE")

    def test_local(self):
        self.verify("effects {new Rows {id=1,title=title}}", targets=["Rows"])
        self.verify('effects {new Rows {id=title,title="ok"}}', code="E_TYPE")
        self.verify("effects {new Rows {id=1,title=stamp}}", code="E_NAME")

    def test_relationship(self):
        links = ("record Link {id:Integer identity parent:optional identity[Rows] {inverse links}} "
                 "resource Links of Link {identity(id) generated} ")
        self.verify("effects {new Links {parent=r}}", extra=links, targets=["Links"])
        self.verify("effects {new Links {parent=title}}", extra=links, code="E_TYPE")

    def test_clock(self):
        body = "effects {new Rows {id=1,title=title,stamp=clock.now()}}"
        self.verify(body, extra=CLOCK, targets=["Rows", "now"], wire=False)
        self.verify(body.replace("now()", "absent()"), extra=CLOCK, code="E_MEMBER")
        self.verify(body.replace("now()", "now(1)"), extra=CLOCK, code="E_ARGUMENT_KIND")
        self.verify(body, extra=CLOCK.replace("now():Text","now():Integer"), code="E_TYPE")

    def test_host_call(self):
        self.verify("effects {clock.mark(title)}", extra=CLOCK, targets=["mark"], wire=False)
        for call, error in (("missing(title)", "E_MEMBER"), ("mark(r)", "E_ARGUMENT_KIND"),
                            ("mark()", "E_ARGUMENT_KIND"), ("mark(unknown)", "E_NAME")):
            self.verify("effects {clock." + call + "}", extra=CLOCK, code=error)

    def test_enqueue(self):
        for arg in ("1", "r.id"):
            self.verify("after_commit {enqueue notify {key=" + arg + "}}", extra=TASK,
                        targets=["notify"] if arg == "1" else ["Rows", "notify"], wire=False)
        for payload, error in (("key=r.absent", "E_MEMBER"), ("key=r.title", "E_ARGUMENT_KIND"),
                               ("key=title", "E_ARGUMENT_KIND"), ("missing=1", "E_NAME"),
                               ("key=unknown.id", "E_NAME"), ("", "E_ARGUMENT_KIND")):
            self.verify("after_commit {enqueue notify {" + payload + "}}", extra=TASK, code=error)

    def test_mutations(self):
        for action in ("remove r", "set r {title=title}", "set r.stamp=title"):
            self.verify("effects {" + action + "}", targets=["Rows"])
        for action, error in (("remove title", "E_TYPE"), ("remove r where false", "E_TYPE"),
                              ("set r {missing=title}", "E_MEMBER"), ("set r.id=title", "E_TYPE"),
                              ("set r {title=unknown}", "E_NAME"),
                              ("set r {title=title,title=title}", "E_DUPLICATE")):
            self.verify("effects {" + action + "}", code=error)

    def test_conditional(self):
        body = 'effects {if title=="yes" or title=="ok" {set r.stamp=title} else {remove r}}'
        self.verify(body, targets=["Rows"])
        self.verify(body.replace('title=="yes" or title=="ok"', "title"), code="E_TYPE")
        self.verify(body.replace("remove r", "remove title"), code="E_TYPE")
        self.verify(body.replace("r.stamp", "r.absent"), code="E_MEMBER")

    def test_enum_target(self):
        base = "enum State {ready,paused} " + ROWS.replace("stamp:optional Text", "stamp:optional State")
        self.verify("effects {set r.stamp=State.ready}", prefix=base, targets=["Rows"], wire=False)
        self.verify("effects {set r.stamp=title}", prefix=base, code="E_TYPE")

    def test_wrong_identity(self):
        extra = ("resource Peers of R {identity(id) supplied} "
                 "record Link {ref:identity[Peers]}")
        self.verify("effects {new Link {ref=r}}", extra=extra, code="E_TYPE")

    def test_operation_receiver(self):
        for effects in ("set r.title=title", "set r.title=r.title", "set r.title=r.title; set p.title=r.title"):
            source = ("world W {" + ROWS + "resource Peers of R {identity(id) supplied} "
                      "operation write(r:identity[Rows],p:identity[Peers],title:Text) {effects {"
                      + effects + "}}} create W as w build mainBuild {world w}")
            d = snapshots({"a": parse_document(source, "a")})
            wire = d.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
            graph = json.loads(wire)
            nodes = graph["nodes"]
            peer, = [key for key, n in nodes.items() if n.get("name") == "Peers"]
            paths = [n for n in nodes.values() if n.get("view") == "projection"]
            path = next(n for n in paths if n["projection"]["receiver"]["ref"] != peer)
            path["projection"]["receiver"]["ref"] = peer
            path["projection"]["resource"]["ref"] = peer
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))
            if "set p" in effects:
                def root(projection):
                    children = nodes[projection["children"]["ref"]]["representation"]["items"]
                    return nodes[children[0]["ref"]]
                other = next(n for n in paths if n is not path and n["projection"]["receiver"]["ref"] == peer)
                root(path)["result_type"] = root(other)["result_type"]
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(graph))

    def test_projection_import(self):
        source = ("world W {" + ROWS +
                  "operation write(r:identity[Rows], title:Text) {effects {set r.stamp=title}}}"
                  " create W as w build mainBuild {world w}")
        d = snapshots({"a": parse_document(source, "a")})
        graph = json.loads(d.checked_graph("a").to_json())
        path, = [n for n in graph["nodes"].values() if n.get("view") == "projection"]
        self.assertFalse(path["projection"]["inverse"])
        self.assertEqual(graph["nodes"][path["projection"]["receiver"]["ref"]]["name"], "Rows")
        path["projection"]["inverse"] = True
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(graph))
        path["projection"]["inverse"] = False
        path["result_type"] = None
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(graph))

    def test_filtered_and_multiple_targets(self):
        self.verify("effects {set r where false {title=title}}", code="E_NATIVE_REPORT_UNSUPPORTED")
        self.verify("effects {set r, r {title=title}}", code="E_TYPE")
        self.verify("after_commit {enqueue notify {key.foo=1}}", extra=TASK, code="E_MEMBER")

    def test_distinct_provider_instances(self):
        source = ("module M {" + ROWS + CLOCK +
                  "operation write(title:Text) {effects {new Rows {id=1,title=title,stamp=clock.now()}}}} "
                  "world W {create M as a create M as b} create W as w build mainBuild {world w}")
        d = snapshots({"a": parse_document(source, "a")})
        for _ in range(2):
            self.assertEqual(d.check()["diagnostics"], [])
            report = d.analyze("a")
            self.assertEqual(report["diagnostics"], [])
            validate_report(report, "analysis")
            self.assertCountEqual(
                [(e["origin"]["path"], e["target"]["path"]) for e in report["reference_edges"]],
                [(["w", instance, "write"], ["w", instance, name])
                 for instance in ("a", "b") for name in ("Rows", "now")])

    def test_read_only(self):
        self.verify('effects {new Audit {id=1}}', extra="source Audit of R {key(id)} ",
                    code="E_COLLECTION_READ_ONLY")


if __name__ == "__main__":
    unittest.main()
