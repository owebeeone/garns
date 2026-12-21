"""Check condition blocks, set elements and scoped optional payloads."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class Conditions(unittest.TestCase):
    def verify(self, body, valid=True, publish=False):
        source = "world App {" + body + "} create App as app build mainBuild {world app}"
        docs = snapshots({"a": parse_document(source, "a")})
        for result in docs.check(), docs.analyze("a"), docs.check():
            with self.subTest(body=body, mode=result["mode"]):
                self.assertEqual(result["exit_code"] == 0, valid, result["diagnostics"])
                self.assertEqual(bool(result["diagnostics"]), not valid)
        if publish:
            wire = docs.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)

    def test_blocks(self):
        prefix = 'record R {x:optional Integer s:Text rule {s in {"open","closed"};'
        self.verify(prefix + "x==null or (x > 0 and x < 4);}}")
        for later in ("missing == 1", "x==null or x > 0; x > 0", "s", "s==null"):
            self.verify(prefix + later + "}}", False)

    def test_publication(self):
        for body in ('predicate ok(x:Text)=x in {"a","b"}',
                     'intent I:Text requires $ in {"a","b"}',
                     'predicate ok(x:optional Text)=x==null or length(x)<=5',
                     'predicate ok(x:optional Text)=x!=null'):
            self.verify(body, publish=True)

    def test_reject_invalid_sets(self):
        for rhs in ('{"a",2}', '{"a",missing}', '{"a"} == true', '{false}'):
            self.verify("predicate ok(x:Text)=x in " + rhs, False)

    def test_guard_scope(self):
        for expr in ("x==null and length(x)<=5", "x==null or length(y)<=5",
                     "x==null or 123", "x!=null or length(x)<=5",
                     "(x==null or length(x)<=5) and length(x)<=6"):
            self.verify("predicate ok(x:optional Text,y:optional Text)=" + expr, False)

    def test_grouped_guard(self):
        for expr in ("(x==null or x>0)", "((x==null or x>0))"):
            prefix = "record R {x:optional Integer rule {"
            self.verify(prefix + expr + "}}")
            self.verify(prefix + expr + "; x>0}}", False)
        self.verify("record R {x:optional Integer y:optional Integer "
                    "rule {((x==null or y>0))}}", False)

    def test_membership_identity(self):
        prefix = "intent A:Text intent B:Text record R {a:A b:B c:optional A d:A rule {"
        for expr in ("a in {a,b}", "(a) in {(b)}", "c==null or c in {b}",
                     '"x" in {a,b}'):
            self.verify(prefix + expr + "}}", False)
        for expr in ('a in {d,"ok"}', 'c==null or c in {(a),d}'):
            self.verify(prefix + expr + "}}")
